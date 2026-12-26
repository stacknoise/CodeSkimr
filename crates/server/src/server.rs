//! Starting the server: the address check of S-04, the router and the serve loop.

use std::convert::Infallible;
use std::future::Future;
use std::net::SocketAddr;
use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::extract::Request;
use axum::middleware::{from_fn, from_fn_with_state};
use axum::routing::{MethodRouter, any_service, get, post};
use codeskimr_application::error::CodedError;
use codeskimr_application::events::EventBus;
use codeskimr_application::level2::ConfirmationDesk;
use codeskimr_codes::ErrorCode;
use codeskimr_domain::Principal;
use tokio::net::TcpListener;
use tokio::sync::{Semaphore, watch};

use codeskimr_shared::LAUNCH_CODE_PATH;

use crate::assets::Assets;
use crate::commands::CommandApi;
use crate::consts::{
    COMMAND_PATH, COMMANDS_PATH, CONFIRM_WINDOW_PATH, EVENTS_PATH, EXCHANGE_PATH,
    MAX_EVENT_STREAMS, MCP_PATH, MCP_PROJECT_PATH, PAIR_PATH, UI_CONFIG_PATH,
};
use crate::editor_keys::EditorKeys;
use crate::guard::{Guard, require_token, screen};
use crate::launch::LaunchCodes;
use crate::listen;
use crate::pairing::PairingDesk;
use crate::settings::UiOptions;
use crate::state::AppState;
use crate::token::InstallationToken;
use crate::ui;
use crate::{confirm_window, events, pair_route, routes, session};

/// The local server before it listens.
pub struct Server {
    api: CommandApi,
    events: EventBus,
    principal: Principal,
    token: InstallationToken,
    ui: UiOptions,
    mcp: Option<MethodRouter<AppState>>,
    confirmation: Option<Arc<ConfirmationDesk>>,
    editors: Option<(Arc<EditorKeys>, Arc<PairingDesk>)>,
}

/// A server that listens and has not started to answer yet.
pub struct BoundServer {
    listener: TcpListener,
    router: Router,
    stop: watch::Sender<()>,
}

/// Lets `address` pass if it is a loopback address (blueprint S-04).
///
/// In single-user mode there is no other choice: a server on another address would give the
/// local owner's rights to anyone on the network. Remote access belongs to the team server's
/// server mode with TLS or a trusted proxy (ADR 0019) and does not exist yet.
///
/// # Errors
/// `API-102` for any other address, including `0.0.0.0` and `::`.
pub fn ensure_loopback(address: SocketAddr) -> Result<(), CodedError> {
    if address.ip().is_loopback() {
        Ok(())
    } else {
        Err(CodedError::new(ErrorCode::BindAddressNotLocal))
    }
}

/// The routes of the server with the layers every request passes. The MCP route, if there is
/// one, is checked for the token on top of that.
fn build_router(state: AppState, guard: Arc<Guard>, mcp: Option<MethodRouter<AppState>>) -> Router {
    let mut router = Router::new()
        .route(COMMANDS_PATH, get(routes::list))
        .route(COMMAND_PATH, post(routes::run))
        .route(EVENTS_PATH, get(events::stream))
        .route(UI_CONFIG_PATH, get(ui::config))
        .route(LAUNCH_CODE_PATH, post(session::issue).get(session::state))
        .route(EXCHANGE_PATH, post(session::exchange))
        .route(CONFIRM_WINDOW_PATH, post(confirm_window::open))
        .route(PAIR_PATH, post(pair_route::pair))
        .fallback(routes::not_found)
        .method_not_allowed_fallback(routes::wrong_method);
    if let Some(mcp) = mcp {
        // The last layer runs first: the token is checked before a byte of the body is read.
        let checked = |route: MethodRouter<AppState>| {
            route
                .layer(from_fn(routes::mcp_error_format))
                .layer(from_fn(routes::bound_body))
                .layer(from_fn_with_state(Arc::clone(&guard), require_token))
        };
        router = router.route(MCP_PATH, checked(mcp.clone())).route(
            MCP_PROJECT_PATH,
            checked(mcp.layer(from_fn(routes::mcp_project))),
        );
    }
    router
        .layer(from_fn_with_state(guard, screen))
        .layer(from_fn(routes::log_failed))
        .with_state(state)
}

impl Server {
    /// A server that offers `api`, streams the events of `events`, and runs every request as
    /// `principal`. Changes need `token`.
    #[must_use]
    pub fn new(
        api: CommandApi,
        events: EventBus,
        principal: Principal,
        token: InstallationToken,
        ui: UiOptions,
    ) -> Self {
        Self {
            api,
            events,
            principal,
            token,
            ui,
            mcp: None,
            confirmation: None,
            editors: None,
        }
    }

    /// Offers `POST /api/v1/level2/confirm-window`, which asks `desk` to open the console window
    /// of the level 2 confirmation (ADR 0071). Without a desk the route answers as an unknown one.
    #[must_use]
    pub fn with_confirmation(mut self, desk: Arc<ConfirmationDesk>) -> Self {
        self.confirmation = Some(desk);
        self
    }

    /// Offers the keys of paired editors: `keys` checks the key of a call of a command, and `desk`
    /// answers `POST /api/v1/editors/pair` (ADR 0261). Without this, an editor key is refused
    /// everywhere and the route answers as an unknown one.
    #[must_use]
    pub fn with_editors(mut self, keys: Arc<EditorKeys>, desk: Arc<PairingDesk>) -> Self {
        self.editors = Some((keys, desk));
        self
    }

    /// Offers MCP at `/mcp` through `service`, on the same listener, with the same `Host` and
    /// `Origin` checks as every route. Every request to it needs the installation token, also a
    /// read: MCP answers carry code structure, and no other program on this machine may read it
    /// through the open loopback port (blueprint S-04).
    #[must_use]
    pub fn with_mcp<S>(mut self, service: S) -> Self
    where
        S: tower_service::Service<Request<Body>, Error = Infallible>
            + Clone
            + Send
            + Sync
            + 'static,
        S::Response: axum::response::IntoResponse + 'static,
        S::Future: Send + 'static,
    {
        self.mcp = Some(any_service(service));
        self
    }

    /// Listens on `address`; with port 0 the system picks a free port, see
    /// [`BoundServer::address`].
    ///
    /// # Errors
    /// `API-102` if `address` is not a loopback address (checked first, nothing is opened then),
    /// `API-301` if the address cannot be bound.
    pub async fn bind(self, address: SocketAddr) -> Result<BoundServer, CodedError> {
        ensure_loopback(address)?;
        let bind_failed = |_| CodedError::new(ErrorCode::ServerBindFailed);
        let listener = TcpListener::bind(address).await.map_err(bind_failed)?;
        let bound = listener.local_addr().map_err(bind_failed)?;
        let guard = Arc::new(Guard::new(bound, self.token));
        let (stop, stopped) = watch::channel(());
        let (editor_keys, pairing) = self.editors.unzip();
        let state = AppState {
            stop: stopped,
            api: Arc::new(self.api),
            guard: Arc::clone(&guard),
            principal: self.principal,
            events: self.events,
            streams: Arc::new(Semaphore::new(MAX_EVENT_STREAMS)),
            launch: Arc::new(LaunchCodes::new(self.ui.launch_lifetime)),
            ui: Arc::new(self.ui.settings),
            assets: assets_of(self.ui.dir, self.ui.embedded),
            confirmation: self.confirmation,
            editor_keys,
            pairing,
        };
        let router = build_router(state, guard, self.mcp);
        Ok(BoundServer {
            listener,
            router,
            stop,
        })
    }
}

impl BoundServer {
    /// The address the server listens on, with the real port.
    ///
    /// # Errors
    /// `API-301` if the system cannot tell.
    pub fn address(&self) -> Result<SocketAddr, CodedError> {
        self.listener
            .local_addr()
            .map_err(|_| CodedError::new(ErrorCode::ServerBindFailed))
    }

    /// Answers requests until `shutdown` completes, then lets running requests finish.
    ///
    /// # Errors
    /// None today; the result stays so that a failing serve loop can be reported.
    pub async fn serve(
        self,
        shutdown: impl Future<Output = ()> + Send + 'static,
    ) -> Result<(), CodedError> {
        listen::run(self.listener, self.router, self.stop, shutdown).await;
        Ok(())
    }
}

impl BoundServer {
    /// [`BoundServer::serve`], but every request carries `peer` as the address of the connected
    /// program, whatever the connection says. It exists for tests of the routes that refuse a peer
    /// that is not on this machine, because a test cannot connect from such an address (issue
    /// #531). The program never calls it: a test (`tests/peer_seam.rs`) scans every source file of
    /// the repository for a caller.
    ///
    /// # Errors
    /// As [`BoundServer::serve`].
    #[doc(hidden)]
    pub async fn serve_as_peer(
        self,
        peer: SocketAddr,
        shutdown: impl Future<Output = ()> + Send + 'static,
    ) -> Result<(), CodedError> {
        let router = self.router.layer(from_fn(
            move |mut request: Request, next: axum::middleware::Next| async move {
                request.extensions_mut().insert(crate::peer::PeerAddr(peer));
                next.run(request).await
            },
        ));
        listen::run(self.listener, router, self.stop, shutdown).await;
        Ok(())
    }
}

/// The UI files: the folder if there is one, else the files in the program, else none.
fn assets_of(
    dir: Option<std::path::PathBuf>,
    embedded: &'static [crate::assets::EmbeddedFile],
) -> Option<Arc<Assets>> {
    match dir {
        Some(dir) => Some(Arc::new(Assets::new(dir))),
        None if embedded.is_empty() => None,
        None => Some(Arc::new(Assets::embedded(embedded))),
    }
}
