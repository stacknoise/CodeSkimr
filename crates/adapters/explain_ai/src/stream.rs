//! Reads the answer of a provider, in parts if the provider sends it in parts.
//!
//! The provider is asked to send the answer as server-sent events. A server that does not (it
//! answers with plain JSON) is read the old way: the whole answer is waited for. In both ways the
//! time that counts is the time without data, not the time of the whole answer, and three limits
//! hold: no answer is read beyond `MAX_STREAM_BYTES`, none takes longer than `STREAM_TOTAL_SECONDS`,
//! and a request that is given up is closed at once (its future is dropped). Nothing that was
//! read is ever put into an error.

use codeskimr_shared::MEDIA_JSON;
use std::time::Duration;

use codeskimr_application::error::CodedError;
use codeskimr_codes::ErrorCode;
use reqwest::header::{CONTENT_TYPE, HeaderName, HeaderValue};
use reqwest::redirect::Policy;
use reqwest::{Client, Response, StatusCode, Url};
use tokio::time::timeout;

use crate::consts::{
    CONTENT_TYPE_EVENTS, DATA_PREFIX, LINE_END, LINE_RETURN, MAX_RESPONSE_BYTES, MAX_STREAM_BYTES,
    STREAM_TOTAL_SECONDS,
};

/// The answer of a provider that arrives in parts. The provider specific reading of one event is
/// written in the module of the provider.
pub trait Parts {
    /// Reads the data of one event.
    ///
    /// # Errors
    /// `XPL-601` or `XPL-602` if the event says the provider failed or is no event.
    fn data(&mut self, payload: &str) -> Result<(), CodedError>;

    /// The text that is to be shown now, from the start.
    fn shown(&self) -> String;

    /// Whether the provider said that the answer is complete.
    fn complete(&self) -> bool;
}

/// Where the parts go: what reads them, and what is told the text shown so far.
pub type Sink<'a> = (&'a mut dyn Parts, OnText<'a>);

/// What is told the text shown so far.
pub type OnText<'a> = &'a mut dyn FnMut(&str);

/// What was read.
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The parts were read into the `Parts`; `cut_short` is true if a limit stopped the reading
    /// before the provider said it was complete.
    Streamed { cut_short: bool },
    /// The server did not send events; this is the whole body, to be read as JSON.
    Whole(String),
}

/// The request.
pub struct Post {
    /// Where it goes.
    pub url: Url,
    /// Extra headers, the key among them; they are marked sensitive.
    pub headers: Vec<(HeaderName, HeaderValue)>,
    /// The JSON body.
    pub body: String,
}

/// How long the program waits for data, and whether the traffic may use a proxy.
#[derive(Debug, Clone, Copy)]
pub struct Wait {
    /// Seconds without any data after which the request is given up.
    pub idle_seconds: u32,
    /// Whether a proxy of the system may be used (not for a local model).
    pub use_proxy: bool,
}

/// Builds the client: no redirect (it would carry the code to another host) and, for a local
/// endpoint, no proxy, so that the code never takes a detour.
fn client(wait: Wait) -> Result<Client, CodedError> {
    let builder = Client::builder()
        .connect_timeout(Duration::from_secs(u64::from(wait.idle_seconds)))
        .redirect(Policy::none());
    let builder = if wait.use_proxy {
        builder
    } else {
        builder.no_proxy()
    };
    builder.build().map_err(|_| unreachable())
}

fn unreachable() -> CodedError {
    CodedError::new(ErrorCode::AiProviderUnreachable)
}

/// Posts the request and reads the answer on a small runtime of its own, so it must run on a
/// thread that may block (the commands of the app do), never inside an async task. `on_text` is
/// called with the text shown so far whenever a part came.
///
/// # Errors
/// `XPL-601` if no data comes in time, the connection breaks or ends before the answer is
/// complete, or the server is overloaded or broken; `XPL-602` for any other refusal.
pub fn read(request: Post, wait: Wait, (parts, on_text): Sink<'_>) -> Result<Outcome, CodedError> {
    let client = client(wait)?;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|_| unreachable())?;
    runtime.block_on(async {
        let total = Duration::from_secs(STREAM_TOTAL_SECONDS);
        let idle = Duration::from_secs(u64::from(wait.idle_seconds));
        let work = run(&client, request, idle, (&mut *parts, &mut *on_text));
        match timeout(total, work).await {
            Ok(outcome) => outcome,
            Err(_) if parts.shown().trim().is_empty() => Err(unreachable()),
            Err(_) => Ok(Outcome::Streamed { cut_short: true }),
        }
    })
}

/// Sends, then reads the events or the whole body.
async fn run(
    client: &Client,
    request: Post,
    idle: Duration,
    (parts, on_text): Sink<'_>,
) -> Result<Outcome, CodedError> {
    let mut builder = client
        .post(request.url)
        .header(CONTENT_TYPE, MEDIA_JSON)
        .body(request.body);
    for (name, mut value) in request.headers {
        value.set_sensitive(true);
        builder = builder.header(name, value);
    }
    let response = within(idle, builder.send()).await?;
    let status = response.status();
    if !status.is_success() {
        return Err(CodedError::new(refusal(status)));
    }
    if is_events(&response) {
        events(response, idle, (parts, on_text)).await
    } else {
        whole(response, idle).await
    }
}

/// Waits for `future` for at most `idle`.
async fn within<T>(
    idle: Duration,
    future: impl Future<Output = Result<T, reqwest::Error>>,
) -> Result<T, CodedError> {
    timeout(idle, future)
        .await
        .map_err(|_| unreachable())?
        .map_err(|_| unreachable())
}

/// Whether the server sends events.
fn is_events(response: &Response) -> bool {
    response
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.starts_with(CONTENT_TYPE_EVENTS))
}

/// Reads the events until the provider says the answer is complete.
async fn events(
    mut response: Response,
    idle: Duration,
    (parts, on_text): Sink<'_>,
) -> Result<Outcome, CodedError> {
    let mut lines = Lines::default();
    let mut read = usize::default();
    let mut last = String::new();
    while !parts.complete() {
        let Some(chunk) = within(idle, response.chunk()).await? else {
            return Err(unreachable());
        };
        read += chunk.len();
        for payload in lines.push(&chunk) {
            parts.data(&payload)?;
        }
        // Once per chunk, not per event: copying the whole text for each event grows with the square.
        let shown = parts.shown();
        if shown != last {
            on_text(&shown);
            last = shown;
        }
        if read > MAX_STREAM_BYTES && !parts.complete() {
            return Ok(Outcome::Streamed { cut_short: true });
        }
    }
    Ok(Outcome::Streamed { cut_short: false })
}

/// Reads a body that is no stream, up to the limit.
async fn whole(mut response: Response, idle: Duration) -> Result<Outcome, CodedError> {
    let limit = usize::try_from(MAX_RESPONSE_BYTES).unwrap_or(usize::MAX);
    let mut body = Vec::new();
    while let Some(chunk) = within(idle, response.chunk()).await? {
        body.extend_from_slice(&chunk);
        if body.len() >= limit {
            body.truncate(limit);
            break;
        }
    }
    Ok(Outcome::Whole(String::from_utf8_lossy(&body).into_owned()))
}

/// Whether a status means "try again later" or "the provider said no".
fn refusal(status: StatusCode) -> ErrorCode {
    if status == StatusCode::TOO_MANY_REQUESTS || status.is_server_error() {
        ErrorCode::AiProviderUnreachable
    } else {
        ErrorCode::AiProviderRefused
    }
}

/// The lines of the events, cut out of the bytes as they come.
#[derive(Default)]
struct Lines {
    pending: Vec<u8>,
}

impl Lines {
    /// Takes the next bytes and returns the data of each line that is complete now.
    fn push(&mut self, chunk: &[u8]) -> Vec<String> {
        self.pending.extend_from_slice(chunk);
        let mut payloads = Vec::new();
        while let Some(end) = self.pending.iter().position(|byte| *byte == LINE_END) {
            let mut line: Vec<u8> = self.pending.drain(..=end).collect();
            line.pop();
            if line.last() == Some(&LINE_RETURN) {
                line.pop();
            }
            let line = String::from_utf8_lossy(&line);
            if let Some(payload) = line.strip_prefix(DATA_PREFIX) {
                payloads.push(payload.trim_start().to_owned());
            }
        }
        payloads
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_data_of_a_line_is_cut_out_however_the_bytes_are_split() {
        let mut lines = Lines::default();
        assert_eq!(lines.push(b"event: x\r\nda").len(), 0);
        assert_eq!(
            lines.push(b"ta: {\"a\":1}\r\n\r\ndata:two\n"),
            vec!["{\"a\":1}", "two"]
        );
        assert_eq!(lines.push(b": comment\n").len(), 0);
    }
}
