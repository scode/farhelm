//! The production [`TensorlakeApi`]: Tensorlake's REST API over reqwest.
//!
//! One client per helm, bearer-key authentication, JSON both ways. No
//! redirects and no retries: a redirect is not permission to send the key
//! somewhere else, and a lifecycle call (create, terminate) retried behind
//! the caller's back could double an action the caller is about to reconcile
//! by reading the sandbox's state. Every body read is bounded, error bodies
//! more tightly than replies, since an error body is only ever shown.

use super::api::{
    ApiKey, CreateSandbox, CreatedSandbox, CreatedSnapshot, SandboxInfo, SandboxPage, SnapshotInfo,
    SnapshotList, SnapshotType, TensorlakeApi, TensorlakeError,
};
use async_trait::async_trait;
use reqwest::{Method, Url};
use serde::de::DeserializeOwned;
use std::time::Duration;

/// Where Tensorlake's API lives.
pub(crate) const PRODUCTION_BASE: &str = "https://api.tensorlake.ai";

/// The bound on an ordinary call. Listing, suspending or deleting answers in
/// well under a second (measured 2026-11-03); this only stops a hung
/// connection from holding a request forever.
const CALL_TIMEOUT: Duration = Duration::from_secs(30);

/// The bound on a create. A create waits until the sandbox runs by default,
/// and Tensorlake's docs warn that can take minutes when its fleet has to
/// add capacity first.
const CREATE_TIMEOUT: Duration = Duration::from_secs(600);

/// The most of a success body Farhelm reads. A full page of sandboxes is
/// tens of kilobytes; this is generous headroom, not an expected size.
const MAX_REPLY_BYTES: usize = 8 * 1024 * 1024;

/// The most of an error body kept for display, in bytes, and then in
/// characters after cleaning. Error bodies are short plain text in practice
/// ("Sandbox not found").
const MAX_ERROR_BYTES: usize = 4096;
const MAX_ERROR_CHARS: usize = 1024;

/// The HTTP client and the API's base URL, which tests point at a stub.
pub(crate) struct HttpTensorlake {
    client: reqwest::Client,
    base: Url,
}

impl HttpTensorlake {
    /// The production client against [`PRODUCTION_BASE`].
    pub(crate) fn production() -> anyhow::Result<Self> {
        Ok(Self::new(
            client_builder().build()?,
            Url::parse(PRODUCTION_BASE).expect("the production base URL parses"),
        ))
    }

    /// Any client against any base: the seam the stub-server tests use.
    pub(crate) fn new(client: reqwest::Client, base: Url) -> Self {
        Self { client, base }
    }

    /// `base` plus the given path segments, each percent-encoded as one
    /// segment, so a sandbox name containing `/` or `?` cannot address
    /// another route.
    fn url(&self, segments: &[&str]) -> Url {
        let mut url = self.base.clone();
        url.path_segments_mut()
            .expect("an http(s) base URL has path segments")
            .pop_if_empty()
            .extend(segments);
        url
    }

    /// Send one request and classify its outcome. `Ok` carries a success
    /// response whose body the caller still has to read.
    async fn send(
        &self,
        method: Method,
        url: Url,
        key: &ApiKey,
        body: Option<serde_json::Value>,
        timeout: Duration,
    ) -> Result<reqwest::Response, TensorlakeError> {
        let mut request = self
            .client
            .request(method, url)
            .bearer_auth(key.expose())
            .header(reqwest::header::ACCEPT, "application/json")
            .timeout(timeout);
        if let Some(body) = body {
            request = request.json(&body);
        }
        let response = request
            .send()
            .await
            .map_err(|error| transport(error, key))?;
        let status = response.status();
        if status.is_success() {
            return Ok(response);
        }
        let message = error_message(response, key).await;
        Err(TensorlakeError::from_status(status.as_u16(), message))
    }

    /// A call whose success body is JSON of type `T`.
    async fn json<T: DeserializeOwned>(
        &self,
        method: Method,
        url: Url,
        key: &ApiKey,
        body: Option<serde_json::Value>,
        timeout: Duration,
    ) -> Result<T, TensorlakeError> {
        let response = self.send(method, url, key, body, timeout).await?;
        let bytes = read_bounded(response, MAX_REPLY_BYTES, key).await?;
        serde_json::from_slice(&bytes).map_err(|_| TensorlakeError::Decode)
    }

    /// A call whose success body Farhelm does not need (suspend, resume,
    /// delete answer an empty body or a status line).
    async fn empty(&self, method: Method, url: Url, key: &ApiKey) -> Result<(), TensorlakeError> {
        self.send(method, url, key, None, CALL_TIMEOUT).await?;
        Ok(())
    }
}

/// The production client's policy. Shared with tests so a stub-server test
/// exercises the same redirect and retry rules production has.
pub(crate) fn client_builder() -> reqwest::ClientBuilder {
    reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(10))
        .retry(reqwest::retry::never())
        .redirect(reqwest::redirect::Policy::none())
        .user_agent(concat!("farhelm/", env!("CARGO_PKG_VERSION")))
}

/// Only the source chain distinguishes e.g. a TLS failure from a refused
/// connection. Strip the request URL before formatting it (R-XYM7C).
fn transport(error: reqwest::Error, key: &ApiKey) -> TensorlakeError {
    let summary = if error.is_timeout() {
        "Tensorlake did not answer in time"
    } else if error.is_connect() {
        "Farhelm could not connect to Tensorlake"
    } else {
        "The connection to Tensorlake failed"
    };
    let detail = transport_cause(error, key);
    TensorlakeError::Transport(format!("{summary}: {detail}"))
}

/// A body read can time out after the server has answered. Keep the cause
/// separate from the summary for requests that never got a status.
fn transport_cause(error: reqwest::Error, key: &ApiKey) -> String {
    let cause = anyhow::Error::new(error.without_url());
    clean_message(&format!("{cause:#}"), key)
}

/// Read at most `limit` bytes of a body; more than that is an error rather
/// than a truncated read, since a truncated JSON reply cannot be trusted.
async fn read_bounded(
    mut response: reqwest::Response,
    limit: usize,
    key: &ApiKey,
) -> Result<Vec<u8>, TensorlakeError> {
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|error| {
        TensorlakeError::Transport(format!(
            "Farhelm could not read Tensorlake's reply: {}",
            transport_cause(error, key)
        ))
    })? {
        if bytes.len() + chunk.len() > limit {
            return Err(TensorlakeError::Decode);
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

/// The server's error text, made safe to show: bounded, invalid UTF-8
/// replaced, characters that must never be shown as themselves dropped,
/// whitespace collapsed, and the key redacted should the server echo it.
/// A failed read leaves the status in charge of classification and replaces
/// the partial body (possibly a prefix of the key) with the cause.
async fn error_message(mut response: reqwest::Response, key: &ApiKey) -> String {
    let mut bytes = Vec::new();
    while bytes.len() < MAX_ERROR_BYTES {
        match response.chunk().await {
            Ok(Some(chunk)) => {
                bytes.extend_from_slice(&chunk[..chunk.len().min(MAX_ERROR_BYTES - bytes.len())])
            }
            Ok(None) => break,
            Err(error) => return transport_cause(error, key),
        }
    }
    clean_excerpt(
        &String::from_utf8_lossy(&bytes),
        key,
        bytes.len() == MAX_ERROR_BYTES,
    )
}

/// Bound the displayed text without allocating a copy of a successful status
/// body. Replace the API key before truncation so a key across the display
/// boundary is still redacted.
pub(crate) fn clean_message(raw: &str, key: &ApiKey) -> String {
    clean_excerpt(raw, key, false)
}

/// A saved key is visible ASCII without spaces. Cleaning leaves an intact
/// key alone and can also bring its pieces back together. Match after
/// cleaning, with a key's worth of lookahead past the display limit.
fn clean_excerpt(raw: &str, key: &ApiKey, at_byte_limit: bool) -> String {
    let secret = key.expose();
    let mut saw_word = false;
    let mut separator = false;
    let cleaned: String = raw
        .chars()
        .flat_map(|c| {
            if c.is_whitespace() {
                separator = saw_word;
                [None, None]
            } else {
                saw_word = true;
                [std::mem::take(&mut separator).then_some(' '), Some(c)]
            }
        })
        .flatten()
        .filter(|c| !farhelm_proto::text::is_presentation_unsafe(*c))
        .take(MAX_ERROR_CHARS + secret.len())
        .collect();
    if secret.is_empty() {
        return cleaned;
    }
    // With enough leading whitespace the byte cap can split the key
    // before even the first displayed character. Hide a matching suffix
    // too, including one overlapping a complete key.
    let mut shown = String::new();
    let mut hidden_until = 0;
    for (at, ch) in cleaned.char_indices().take(MAX_ERROR_CHARS) {
        let rest = &cleaned[at..];
        if rest.starts_with(secret) || (at_byte_limit && secret.starts_with(rest)) {
            if at >= hidden_until {
                shown.push_str("[API key]");
            }
            hidden_until = at + secret.len();
        } else if at >= hidden_until {
            shown.push(ch);
        }
    }
    shown.chars().take(MAX_ERROR_CHARS).collect()
}

#[async_trait]
impl TensorlakeApi for HttpTensorlake {
    async fn list_sandboxes(
        &self,
        key: &ApiKey,
        cursor: Option<&str>,
    ) -> Result<SandboxPage, TensorlakeError> {
        let mut url = self.url(&["sandboxes"]);
        if let Some(cursor) = cursor {
            url.query_pairs_mut().append_pair("cursor", cursor);
        }
        self.json(Method::GET, url, key, None, CALL_TIMEOUT).await
    }

    async fn get_sandbox(
        &self,
        key: &ApiKey,
        sandbox: &str,
    ) -> Result<SandboxInfo, TensorlakeError> {
        let url = self.url(&["sandboxes", sandbox]);
        let mut info: SandboxInfo = self.json(Method::GET, url, key, None, CALL_TIMEOUT).await?;
        // Tensorlake can send user-facing diagnostics in successful status replies too.
        for message in [
            &mut info.error_details,
            &mut info.termination_reason,
            &mut info.pending_reason,
        ]
        .into_iter()
        .flatten()
        {
            *message = clean_message(message, key);
        }
        Ok(info)
    }

    async fn create_sandbox(
        &self,
        key: &ApiKey,
        request: &CreateSandbox,
    ) -> Result<CreatedSandbox, TensorlakeError> {
        let body = serde_json::to_value(request).expect("a create request serializes");
        let url = self.url(&["sandboxes"]);
        self.json(Method::POST, url, key, Some(body), CREATE_TIMEOUT)
            .await
    }

    async fn suspend_sandbox(&self, key: &ApiKey, sandbox: &str) -> Result<(), TensorlakeError> {
        let url = self.url(&["sandboxes", sandbox, "suspend"]);
        self.empty(Method::POST, url, key).await
    }

    async fn resume_sandbox(&self, key: &ApiKey, sandbox: &str) -> Result<(), TensorlakeError> {
        let url = self.url(&["sandboxes", sandbox, "resume"]);
        self.empty(Method::POST, url, key).await
    }

    async fn terminate_sandbox(&self, key: &ApiKey, sandbox: &str) -> Result<(), TensorlakeError> {
        let url = self.url(&["sandboxes", sandbox]);
        self.empty(Method::DELETE, url, key).await
    }

    async fn create_snapshot(
        &self,
        key: &ApiKey,
        sandbox: &str,
        snapshot_type: SnapshotType,
    ) -> Result<CreatedSnapshot, TensorlakeError> {
        let url = self.url(&["sandboxes", sandbox, "snapshot"]);
        let body = serde_json::json!({ "snapshot_type": snapshot_type });
        self.json(Method::POST, url, key, Some(body), CALL_TIMEOUT)
            .await
    }

    async fn get_snapshot(
        &self,
        key: &ApiKey,
        snapshot: &str,
    ) -> Result<SnapshotInfo, TensorlakeError> {
        let url = self.url(&["snapshots", snapshot]);
        self.json(Method::GET, url, key, None, CALL_TIMEOUT).await
    }

    async fn list_snapshots(&self, key: &ApiKey) -> Result<SnapshotList, TensorlakeError> {
        let url = self.url(&["snapshots"]);
        self.json(Method::GET, url, key, None, CALL_TIMEOUT).await
    }

    async fn delete_snapshot(&self, key: &ApiKey, snapshot: &str) -> Result<(), TensorlakeError> {
        let url = self.url(&["snapshots", snapshot]);
        self.empty(Method::DELETE, url, key).await
    }
}

/// A timeout after headers is a read failure even for a successful status.
/// Neither path may show a partial key echo or describe an unanswered request.
#[cfg(test)]
#[farhelm_testtrace::test]
async fn interrupted_bodies_report_the_read_failure() {
    let key = ApiKey::new("example-secret".into());
    let interrupted = |status: u16| {
        let stream = futures_util::stream::iter([
            Ok("partial example-sec"),
            Err(std::io::Error::new(
                std::io::ErrorKind::TimedOut,
                "read stalled example-secret",
            )),
        ]);
        reqwest::Response::from(
            axum::http::Response::builder()
                .status(status)
                .body(reqwest::Body::wrap_stream(stream))
                .unwrap(),
        )
    };
    let error = read_bounded(interrupted(200), MAX_REPLY_BYTES, &key)
        .await
        .unwrap_err();
    let TensorlakeError::Transport(reason) = error else {
        panic!("{error}")
    };
    let detail = error_message(interrupted(503), &key).await;
    assert_eq!(
        reason,
        format!("Farhelm could not read Tensorlake's reply: {detail}")
    );
    assert!(detail.contains("read stalled [API key]"), "{detail}");
    for unexpected in ["partial", "example-sec", "Tensorlake"] {
        assert!(!detail.contains(unexpected), "{detail}");
    }
}
