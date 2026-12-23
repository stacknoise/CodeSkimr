//! The checks every request passes before a route sees it (blueprint S-04): the `Host` and
//! `Origin` headers against DNS rebinding and cross-site requests, and the token for changes.

use codeskimr_shared::LOCALHOST_NAME;
use std::net::SocketAddr;
use std::sync::Arc;

use axum::extract::{Request, State};
use axum::http::header::{AUTHORIZATION, CACHE_CONTROL, HOST, ORIGIN};
use axum::http::{HeaderMap, HeaderName, HeaderValue, Method};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use codeskimr_application::error::CodedError;
use codeskimr_application::registry::UiProven;
use codeskimr_codes::ErrorCode;

use crate::consts::{
    BEARER_SCHEME, CACHE_CONTROL_VALUE, COMMAND_RUN_PREFIX, CSP_CONNECT, CSP_FIXED, CSP_HEADER,
    CSP_SEPARATOR, FETCH_SITE_HEADER, FETCH_SITE_NONE, FETCH_SITE_OWN, FETCH_SITE_SAME_ORIGIN,
    HOST_PORT_SEPARATOR, NO_SNIFF_HEADER, NO_SNIFF_VALUE, OPENER_HEADER, OPENER_VALUE,
    ORIGIN_SCHEME, PERMISSIONS_HEADER, PERMISSIONS_VALUE, REFERRER_HEADER, REFERRER_VALUE,
    SEGMENT_SEPARATOR, WEBSOCKET_SCHEME,
};
use crate::editor_keys::editor_key_of;
use crate::error::Failure;
use crate::peer::PeerAddr;
use crate::token::InstallationToken;

/// The names under which this server may be reached, and the token that allows changes.
#[derive(Debug)]
pub struct Guard {
    hosts: Vec<String>,
    token: InstallationToken,
    policy: HeaderValue,
}

impl Guard {
    /// A guard for a server that listens on `bound`. It answers to the address itself and, on a
    /// loopback address, to `localhost` with the same port.
    #[must_use]
    pub fn new(bound: SocketAddr, token: InstallationToken) -> Self {
        let mut hosts = vec![bound.to_string()];
        if bound.ip().is_loopback() {
            let mut name = String::from(LOCALHOST_NAME);
            name.push(HOST_PORT_SEPARATOR);
            name.push_str(&bound.port().to_string());
            hosts.push(name);
        }
        let policy = content_security_policy(&hosts);
        Self {
            hosts,
            token,
            policy,
        }
    }

    fn knows(&self, host: &str) -> bool {
        self.hosts.iter().any(|own| own.eq_ignore_ascii_case(host))
    }

    /// Lets a request pass whose `Host` is one of ours and whose `Origin`, if it has one, is
    /// ours too. A browser always sends `Origin` on a cross-site request and on a WebSocket
    /// upgrade; clients without a browser send none.
    ///
    /// # Errors
    /// `API-402` if the `Host` is missing or foreign, or the `Origin` is foreign (including
    /// `null`).
    pub fn check_origin(&self, headers: &HeaderMap) -> Result<(), CodedError> {
        let host_ok = text(headers, &HOST).is_some_and(|host| self.knows(host));
        let origin_ok = headers.get(ORIGIN).is_none_or(|value| {
            value
                .to_str()
                .ok()
                .and_then(|origin| origin.strip_prefix(ORIGIN_SCHEME))
                .is_some_and(|host| self.knows(host))
        });
        if host_ok && origin_ok {
            Ok(())
        } else {
            Err(CodedError::new(ErrorCode::HostOrOriginRejected))
        }
    }

    /// Lets a request pass that does not say it comes from another site. A browser adds
    /// `Sec-Fetch-Site` to every request; clients without a browser send none, and `same-origin`
    /// (the page of this server) and `none` (typed or bookmarked) are the only own values. The
    /// route that opens a window checks this on top of `Host`, `Origin` and the token (ADR 0071).
    ///
    /// # Errors
    /// `API-402` if the header is present with any other value.
    pub fn check_fetch_site(headers: &HeaderMap) -> Result<(), CodedError> {
        let own = headers
            .get(HeaderName::from_static(FETCH_SITE_HEADER))
            .is_none_or(|value| {
                value
                    .to_str()
                    .is_ok_and(|site| FETCH_SITE_OWN.contains(&site))
            });
        if own {
            Ok(())
        } else {
            Err(CodedError::new(ErrorCode::HostOrOriginRejected))
        }
    }

    /// Lets a request pass that has no `Sec-Fetch-Site` or says `none`. An editor sends no such
    /// header; a page of any site, also of this server, sends one with another value. The pairing
    /// route checks this (ADR 0261).
    ///
    /// # Errors
    /// `API-402` if the header is present with any other value.
    pub fn check_fetch_site_absent_or_none(headers: &HeaderMap) -> Result<(), CodedError> {
        let fine = headers
            .get(HeaderName::from_static(FETCH_SITE_HEADER))
            .is_none_or(|value| value.to_str().is_ok_and(|site| site == FETCH_SITE_NONE));
        if fine {
            Ok(())
        } else {
            Err(CodedError::new(ErrorCode::HostOrOriginRejected))
        }
    }

    /// The proof that a request comes from the UI of the app (ADR 0153): `Host` is ours, `Origin`
    /// is present and ours, `Sec-Fetch-Site` is `same-origin`, the token is right and the peer is
    /// on this machine, checked in this order, like the route of `level2/confirm-window` but
    /// stricter: a browser always sends both headers on a request of the page, a program that
    /// sends neither is not the page. It stops a browser page of another site and an agent that
    /// only follows its tool list; a hostile program on this machine that holds the token can
    /// forge the headers (ADR 0153, "residual risk").
    ///
    /// # Errors
    /// `API-402` if a header or the peer does not fit, `API-401` if the token is wrong.
    pub fn check_ui_proof(
        &self,
        headers: &HeaderMap,
        peer: Option<PeerAddr>,
    ) -> Result<UiProven, CodedError> {
        self.check_origin(headers)?;
        let page = headers.get(ORIGIN).is_some()
            && text(headers, &HeaderName::from_static(FETCH_SITE_HEADER))
                == Some(FETCH_SITE_SAME_ORIGIN);
        if !page {
            return Err(CodedError::new(ErrorCode::HostOrOriginRejected));
        }
        self.check_token(headers)?;
        if peer.is_some_and(PeerAddr::is_local) {
            Ok(UiProven::attested())
        } else {
            Err(CodedError::new(ErrorCode::HostOrOriginRejected))
        }
    }

    /// Lets a request pass that carries the installation token as `Authorization: Bearer …`.
    ///
    /// # Errors
    /// `API-401` if the header is missing, malformed or holds another token. The answer is the
    /// same in each case.
    pub fn check_token(&self, headers: &HeaderMap) -> Result<(), CodedError> {
        self.bearer(headers).map(|_| ())
    }

    /// The installation token a request carries, after it was found to be the right one. The
    /// launch code store keeps it for the browser (ADR 0030).
    ///
    /// # Errors
    /// `API-401`, as for [`Guard::check_token`].
    pub fn bearer<'a>(&self, headers: &'a HeaderMap) -> Result<&'a str, CodedError> {
        text(headers, &AUTHORIZATION)
            .and_then(|value| value.strip_prefix(BEARER_SCHEME))
            .filter(|token| self.token.accepts(token))
            .ok_or_else(|| CodedError::new(ErrorCode::TokenMissingOrInvalid))
    }
}

/// The policy of every answer (ADR 0028): scripts and styles from this origin only, no inline
/// code, no framing. The WebSocket addresses are named because not every browser lets `'self'`
/// cover them.
fn content_security_policy(hosts: &[String]) -> HeaderValue {
    let mut policy = String::from(CSP_FIXED);
    policy.push_str(CSP_CONNECT);
    for host in hosts {
        policy.push(CSP_SEPARATOR);
        policy.push_str(WEBSOCKET_SCHEME);
        policy.push_str(host);
    }
    HeaderValue::from_str(&policy).unwrap_or_else(|_| HeaderValue::from_static(CSP_FIXED))
}

/// The value of a header that is present and plain text.
fn text<'a>(headers: &'a HeaderMap, name: &HeaderName) -> Option<&'a str> {
    headers.get(name).and_then(|value| value.to_str().ok())
}

/// The layer around every route: refuses a foreign `Host` or `Origin`, and marks every answer as
/// not to be cached or sniffed, with the content security policy.
pub async fn screen(State(guard): State<Arc<Guard>>, request: Request, next: Next) -> Response {
    let checked = guard
        .check_origin(request.headers())
        .and_then(|()| check_editor_key_place(&request));
    let mut response = match checked {
        Ok(()) => next.run(request).await,
        Err(error) => Failure(error).into_response(),
    };
    harden(response.headers_mut(), &guard.policy);
    response
}

/// Refuses a request that carries an editor key anywhere but on the call of a command (ADR 0261,
/// decision 3): the key is no credential for the WebSocket, the list of commands, `/mcp`, the
/// session routes or any other route, so none of them even looks at it. The route of a command
/// then decides whether the key is right and whether the command takes it.
fn check_editor_key_place(request: &Request) -> Result<(), CodedError> {
    if editor_key_of(request.headers()).is_none() || is_command_call(request) {
        Ok(())
    } else {
        Err(CodedError::new(ErrorCode::TokenMissingOrInvalid))
    }
}

/// Whether the request is `POST /api/v1/commands/{id}` with one segment as the id.
fn is_command_call(request: &Request) -> bool {
    request.method() == Method::POST
        && request
            .uri()
            .path()
            .strip_prefix(COMMAND_RUN_PREFIX)
            .is_some_and(|id| !id.is_empty() && !id.contains(SEGMENT_SEPARATOR))
}

/// The layer of a route that is never open: refuses a request without the installation token
/// before the route sees it.
pub async fn require_token(
    State(guard): State<Arc<Guard>>,
    request: Request,
    next: Next,
) -> Response {
    match guard.check_token(request.headers()) {
        Ok(()) => next.run(request).await,
        Err(error) => Failure(error).into_response(),
    }
}

/// Sets the headers that every answer carries.
fn harden(headers: &mut HeaderMap, policy: &HeaderValue) {
    let fixed = [
        (CACHE_CONTROL.as_str(), CACHE_CONTROL_VALUE),
        (NO_SNIFF_HEADER, NO_SNIFF_VALUE),
        (REFERRER_HEADER, REFERRER_VALUE),
        (OPENER_HEADER, OPENER_VALUE),
        (PERMISSIONS_HEADER, PERMISSIONS_VALUE),
    ];
    for (name, value) in fixed {
        headers.insert(
            HeaderName::from_static(name),
            HeaderValue::from_static(value),
        );
    }
    headers.insert(HeaderName::from_static(CSP_HEADER), policy.clone());
}
