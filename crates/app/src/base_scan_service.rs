//! The scans of a base that the browser starts (ADR 0305, package 4): the adapter behind
//! `snapshots.scan_base` and `snapshots.delete_base`.
//!
//! A base scan takes a place in the queue of the scans like any other scan, so its progress, its
//! row in the list of jobs and the stop button work as for a scan of the project. A request for a
//! state that is being scanned already joins that scan and gets its result, so the same commit is
//! never read twice at once.

use std::collections::HashMap;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::compare::BaseRequest;
use codeskimr_application::error::CodedError;
use codeskimr_application::registry::Registry;
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{Principal, ProjectId};
use codeskimr_screens::base_scan::register_base_scan;
use codeskimr_screens::ports::{BaseScanned, BaseScans};
use codeskimr_storage::SqliteStore;

use crate::scan::reopen;
use codeskimr_application::events::EventBus;
use codeskimr_application::ports::ProjectToolCheck;
use codeskimr_cli::GlobalOptions;

use crate::locations::Locations;
use crate::running::RunningScans;
use crate::wiring::Secrets;

/// What a base scan needs of the program around it. The commands of the UI implement it for their
/// context (`ui_scan_env.rs`), so that this module does not depend on them.
pub(crate) trait ScanEnv: Send + Sync {
    /// The command line options.
    fn global(&self) -> &GlobalOptions;
    /// The folders of the program.
    fn locations(&self) -> &Locations;
    /// The bus of the events of the UI.
    fn events(&self) -> &EventBus;
    /// The secrets of the program.
    fn secrets(&self) -> &Arc<Secrets>;
    /// The check of the tools of a project.
    fn tools(&self) -> &Arc<dyn ProjectToolCheck>;
    /// The scans that run now.
    fn running(&self) -> &RunningScans;
}

/// Implements [`ScanEnv`] for a type that holds the parts as fields of the same names.
macro_rules! scan_env_from_fields {
    ($type:ty) => {
        impl $crate::base_scan_service::ScanEnv for $type {
            fn global(&self) -> &codeskimr_cli::GlobalOptions {
                &self.global
            }
            fn locations(&self) -> &$crate::locations::Locations {
                &self.locations
            }
            fn events(&self) -> &codeskimr_application::events::EventBus {
                &self.events
            }
            fn secrets(&self) -> &std::sync::Arc<$crate::wiring::Secrets> {
                &self.secrets
            }
            fn tools(&self) -> &std::sync::Arc<dyn codeskimr_application::ports::ProjectToolCheck> {
                &self.tools
            }
            fn running(&self) -> &$crate::running::RunningScans {
                &self.running
            }
        }
    };
}
pub(crate) use scan_env_from_fields;

/// A base that is scanned: the project, what the name names and the name.
type Key = (u64, String, String);

/// The result of one scan that other requests may wait for.
#[derive(Default)]
struct Flight {
    result: Mutex<Option<Result<BaseScanned, ErrorCode>>>,
    done: Condvar,
}

impl Flight {
    fn slot(&self) -> MutexGuard<'_, Option<Result<BaseScanned, ErrorCode>>> {
        self.result.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn finish(&self, result: Result<BaseScanned, ErrorCode>) {
        let mut slot = self.slot();
        if slot.is_none() {
            *slot = Some(result);
        }
        self.done.notify_all();
    }

    fn wait(&self) -> Result<BaseScanned, CodedError> {
        let mut slot = self.slot();
        loop {
            if let Some(result) = slot.as_ref() {
                return result.clone().map_err(CodedError::new);
            }
            slot = self.done.wait(slot).unwrap_or_else(PoisonError::into_inner);
        }
    }
}

/// The scans that run now, by base.
#[derive(Default)]
struct Flights(Mutex<HashMap<Key, Arc<Flight>>>);

impl Flights {
    fn map(&self) -> MutexGuard<'_, HashMap<Key, Arc<Flight>>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The flight of `key` and whether the caller starts it (`Some(leader)`) or joins it.
    fn join(&self, key: Key) -> Result<Leader<'_>, Arc<Flight>> {
        let mut flights = self.map();
        if let Some(running) = flights.get(&key) {
            return Err(Arc::clone(running));
        }
        let flight = Arc::new(Flight::default());
        flights.insert(key.clone(), Arc::clone(&flight));
        Ok(Leader {
            flights: self,
            key,
            flight,
        })
    }
}

/// Ends the flight when the scan ends, also when it panics, and takes it off the list.
struct Leader<'a> {
    flights: &'a Flights,
    key: Key,
    flight: Arc<Flight>,
}

impl Drop for Leader<'_> {
    fn drop(&mut self) {
        // A scan that ended without telling (a panic) is a failure for those who wait.
        self.flight.finish(Err(ErrorCode::BaseWorkFailed));
        self.flights.map().remove(&self.key);
    }
}

/// Scans bases for the browser and deletes the base scans of a project.
pub(crate) struct BaseScanService {
    context: Arc<dyn ScanEnv>,
    store: Arc<SqliteStore>,
    flights: Flights,
    /// Whether the scans are scans of work states (ADR 0315): they have their own budget and hide
    /// no base of the user.
    for_work: bool,
}

impl BaseScanService {
    fn run(
        &self,
        principal: Principal,
        project: ProjectId,
        request: &BaseRequest,
        stop: &CancelToken,
    ) -> Result<BaseScanned, CodedError> {
        let context = &self.context;
        let session = reopen(
            principal,
            project,
            context.global(),
            context.locations(),
            (context.events().clone(), context.secrets()),
        )?
        .with_tools(Arc::clone(context.tools()));
        let session = if self.for_work {
            session.for_work_states()
        } else {
            session
        };
        let _guard = context.running().start_scan(project)?;
        let running = context.running().clone();
        let attach = |token| running.attach(project, token);
        let summary =
            session.scan_base_in_browser(context.locations(), request, (&attach, stop))?;
        Ok(BaseScanned {
            project: project.get(),
            snapshot: summary.snapshot,
            files: summary.files,
            symbols: summary.symbols,
            seconds: summary.seconds,
        })
    }
}

impl BaseScans for BaseScanService {
    fn scan(
        &self,
        principal: Principal,
        project: ProjectId,
        request: &BaseRequest,
        stop: &CancelToken,
    ) -> Result<BaseScanned, CodedError> {
        let kind = serde_json::to_string(&request.kind()).unwrap_or_default();
        let key = (project.get(), kind, request.name().to_owned());
        let leader = match self.flights.join(key) {
            Ok(leader) => leader,
            Err(running) => return running.wait(),
        };
        let result = self.run(principal, project, request, stop);
        leader
            .flight
            .finish(result.as_ref().map(Clone::clone).map_err(Coded::code));
        result
    }

    fn delete(&self, project: ProjectId) -> Result<u32, CodedError> {
        // A project that is being scanned keeps its scans until the scan has ended.
        let _guard = self.context.running().start(project)?;
        self.store.delete_base_scans(project)
    }
}

/// The scans of bases over `context`, for a caller that is not a command of the UI (ADR 0315).
pub(crate) fn service(context: Arc<dyn ScanEnv>, store: &Arc<SqliteStore>) -> Arc<dyn BaseScans> {
    Arc::new(BaseScanService {
        context,
        store: Arc::clone(store),
        flights: Flights::default(),
        for_work: true,
    })
}

/// Registers the commands of the base scans of the browser.
///
/// # Errors
/// A coded error if the registry refuses a command.
pub(crate) fn register<C: ScanEnv + 'static>(
    registry: &mut Registry,
    store: &Arc<SqliteStore>,
    context: &Arc<C>,
) -> Result<(), CodedError> {
    let env: Arc<dyn ScanEnv> = context.clone();
    let service: Arc<dyn BaseScans> = Arc::new(BaseScanService {
        context: env,
        store: Arc::clone(store),
        flights: Flights::default(),
        for_work: false,
    });
    register_base_scan(registry, &service)
}

#[cfg(test)]
#[path = "base_scan_service_tests.rs"]
mod tests;
