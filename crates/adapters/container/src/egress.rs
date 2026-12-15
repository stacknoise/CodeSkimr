//! The internal network of a run and the egress proxy that is its only way out (ADR 0138,
//! amendment of 2026-12-04).
//!
//! The indexer container is attached to a network that the engine makes with `--internal`, so it
//! has no route to the internet and none to the host. The proxy container is in the same network
//! and in the normal network of the engine; it lets `CONNECT host:443` through for the hosts of
//! the language pack and nothing else (rules 10 to 13 of the amendment). Both carry the run label,
//! so the clean-up of the run removes them with the network.

use std::net::Ipv4Addr;
use std::time::Duration;

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::ports::{ContainerEngine, EngineFailure};

use codeskimr_egress::READY_LINE;

use crate::args::{ContainerSpec, Network, create_args};
use crate::consts::{
    EGRESS_ALLOW_OPTION, EGRESS_HOST_SEPARATOR, EGRESS_LISTEN_OPTION, EGRESS_PORT,
    EGRESS_PROXY_IMAGE, HOST_PORT_SEPARATOR, LOG_CODE, LOG_REFUSED_TARGETS, LOG_RUN, NAME_JOIN,
    NETWORK_NAME_PREFIX, NETWORK_SUFFIX, NO_SUBNET_TEXT, PROXY_CPUS, PROXY_DOWN_TEXT,
    PROXY_HOST_NUMBER, PROXY_MEMORY_MB, PROXY_PIDS, PROXY_POLL_MILLIS, PROXY_POLL_TRIES,
    PROXY_SUFFIX, PROXY_USER, PROXY_WORKDIR, REFUSED_CODE, REFUSED_LINE_START, SUBNET_FIRST_OCTET,
    SUBNET_PREFIX, SUBNET_RANDOM_BYTES, SUBNET_SECOND_OCTET_MIN, SUBNET_SEPARATOR, SUBNET_TRIES,
    TEMP_DIR,
};
use crate::error::{ContainerRunError, Failure};
use crate::image::ImageRef;
use crate::verify::confirm;

/// What a run knows about its network and proxy once both exist.
pub(crate) struct Egress {
    /// The name of the internal network.
    pub(crate) network: String,
    /// The address of the proxy in that network.
    pub(crate) proxy: Ipv4Addr,
    /// The id of the proxy container that `create` printed; every later call names it by this.
    proxy_id: String,
}

impl Egress {
    /// The address of the proxy as `host:port`.
    #[must_use]
    pub(crate) fn address(&self) -> String {
        format!("{}{HOST_PORT_SEPARATOR}{EGRESS_PORT}", self.proxy)
    }
}

/// The address range of a network from two random bytes: `10.<128..255>.<0..255>.0/28`.
fn range_from(random: [u8; SUBNET_RANDOM_BYTES]) -> (Ipv4Addr, String) {
    let span = u16::from(u8::MAX) + 1 - u16::from(SUBNET_SECOND_OCTET_MIN);
    let second = SUBNET_SECOND_OCTET_MIN + u8::try_from(u16::from(random[0]) % span).unwrap_or(0);
    let base = Ipv4Addr::new(SUBNET_FIRST_OCTET, second, random[1], 0);
    let proxy = Ipv4Addr::new(SUBNET_FIRST_OCTET, second, random[1], PROXY_HOST_NUMBER);
    (proxy, format!("{base}{SUBNET_SEPARATOR}{SUBNET_PREFIX}"))
}

fn failed(failure: &EngineFailure) -> ContainerRunError {
    let text = match failure {
        EngineFailure::Unavailable(text) | EngineFailure::Failed(text) => text.clone(),
        _ => String::new(),
    };
    ContainerRunError::Failed(Failure::Engine(text))
}

/// Makes the network, creates and starts the proxy and checks that it runs. Whatever is created
/// carries the run label, so the caller's clean-up removes it, also after an error here.
///
/// # Errors
/// [`ContainerRunError`] if no network can be made, the proxy cannot be created or started, or it
/// is not running shortly after its start.
pub(crate) fn start(
    engine: &dyn ContainerEngine,
    run_id: &str,
    prefix: &str,
    hosts: &[String],
    cancel: &CancelToken,
) -> Result<Egress, ContainerRunError> {
    let network = format!("{NETWORK_NAME_PREFIX}{run_id}{NAME_JOIN}{NETWORK_SUFFIX}");
    let proxy = make_network(engine, run_id, &network)?;
    if cancel.is_cancelled() {
        return Err(ContainerRunError::Cancelled);
    }
    let proxy_name = format!("{prefix}{PROXY_SUFFIX}");
    let spec = proxy_spec(run_id, &network, &proxy_name, proxy, hosts)?;
    let args =
        create_args(&spec).map_err(|error| ContainerRunError::Failed(Failure::Spec(error)))?;
    let proxy_id = engine.create(&args).map_err(|f| failed(&f))?;
    confirm(engine, &spec, &proxy_id)?;
    engine.attach_outside(&proxy_id).map_err(|f| failed(&f))?;
    engine.start_background(&proxy_id).map_err(|f| failed(&f))?;
    wait_until_listening(engine, &proxy_id, cancel)?;
    Ok(Egress {
        network,
        proxy,
        proxy_id,
    })
}

/// Waits until the proxy says that it listens. A proxy that stops, or says nothing in about ten
/// seconds, is an error; the wait ends at once on cancel.
fn wait_until_listening(
    engine: &dyn ContainerEngine,
    name: &str,
    cancel: &CancelToken,
) -> Result<(), ContainerRunError> {
    for _ in 0..PROXY_POLL_TRIES {
        if cancel.is_cancelled() {
            return Err(ContainerRunError::Cancelled);
        }
        if !engine.is_running(name).map_err(|f| failed(&f))? {
            break;
        }
        let log = engine.logs(name).map_err(|f| failed(&f))?;
        if log.lines().any(|line| line.trim() == READY_LINE) {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(PROXY_POLL_MILLIS));
    }
    Err(ContainerRunError::Failed(Failure::Engine(
        PROXY_DOWN_TEXT.to_owned(),
    )))
}

/// Creates the internal network in a random address range; a range that is taken is tried again
/// a few times. Returns the address of the proxy in it.
fn make_network(
    engine: &dyn ContainerEngine,
    run_id: &str,
    network: &str,
) -> Result<Ipv4Addr, ContainerRunError> {
    let mut last = None;
    for _ in 0..SUBNET_TRIES {
        let mut random = [u8::default(); SUBNET_RANDOM_BYTES];
        getrandom::fill(&mut random)
            .map_err(|error| ContainerRunError::Failed(Failure::Io(error.to_string())))?;
        let (proxy, range) = range_from(random);
        match engine.create_network(network, run_id, &range) {
            Ok(()) => return Ok(proxy),
            Err(failure) => last = Some(failure),
        }
    }
    Err(last.map_or_else(
        || ContainerRunError::Failed(Failure::Engine(NO_SUBNET_TEXT.to_owned())),
        |failure| failed(&failure),
    ))
}

fn proxy_spec(
    run_id: &str,
    network: &str,
    name: &str,
    address: Ipv4Addr,
    hosts: &[String],
) -> Result<ContainerSpec, ContainerRunError> {
    let image = ImageRef::parse(EGRESS_PROXY_IMAGE)
        .map_err(|_| ContainerRunError::Unavailable(Vec::new()))?;
    Ok(ContainerSpec {
        run_id: run_id.to_owned(),
        name: name.to_owned(),
        image,
        network: Network::Internal(network.to_owned()),
        memory_mb: PROXY_MEMORY_MB,
        cpus: PROXY_CPUS,
        pids: PROXY_PIDS,
        ip: Some(address),
        dns: None,
        user: PROXY_USER.to_owned(),
        workdir: PROXY_WORKDIR.to_owned(),
        env: Vec::new(),
        tmpfs: vec![TEMP_DIR.to_owned()],
        volume: None,
        // The entrypoint of the image is the proxy program, the command holds only its options.
        command: vec![
            EGRESS_LISTEN_OPTION.to_owned(),
            format!("{address}{HOST_PORT_SEPARATOR}{EGRESS_PORT}"),
            EGRESS_ALLOW_OPTION.to_owned(),
            hosts.join(EGRESS_HOST_SEPARATOR),
        ],
    })
}

/// The targets the proxy refused, one per line of its log.
fn refused_targets(log: &str) -> Vec<&str> {
    log.lines()
        .filter_map(|line| line.trim().strip_prefix(REFUSED_LINE_START))
        .collect()
}

/// Writes the targets the proxy refused to the log, so the user sees which host a build wanted
/// that is not on the list. Best effort: a proxy that cannot be read says nothing.
pub(crate) fn report_refused(engine: &dyn ContainerEngine, run_id: &str, egress: &Egress) {
    let Ok(log) = engine.logs(&egress.proxy_id) else {
        return;
    };
    let targets = refused_targets(&log);
    if !targets.is_empty() {
        tracing::warn!(
            { LOG_RUN } = %run_id,
            { LOG_CODE } = REFUSED_CODE,
            { LOG_REFUSED_TARGETS } = %targets.join(EGRESS_HOST_SEPARATOR),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_range_is_in_the_chosen_part_of_the_private_space() {
        for first in 0..=u8::MAX {
            let (proxy, range) = range_from([first, 7]);
            let octets = proxy.octets();
            assert_eq!(octets[0], SUBNET_FIRST_OCTET);
            assert!(octets[1] >= SUBNET_SECOND_OCTET_MIN);
            assert_eq!(octets[3], PROXY_HOST_NUMBER);
            assert!(range.ends_with("/28"), "{range}");
        }
        assert_eq!(range_from([0, 9]).1, "10.128.9.0/28");
        assert_eq!(range_from([255, 9]).0, Ipv4Addr::new(10, 255, 9, 2));
    }

    #[test]
    fn only_the_refused_lines_of_the_log_count() {
        let log = "listening\nrefused evil.example:443\nrefused 127.0.0.1:80\nother\n";
        assert_eq!(refused_targets(log), ["evil.example:443", "127.0.0.1:80"]);
    }
}
