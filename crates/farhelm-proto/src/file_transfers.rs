//! The JSON bodies of the helm's file-transfer routes: the hover check (`POST /api/sessions/{id}/files/stat`), the
//! native save into Downloads (`POST /api/sessions/{id}/files/download` with `save_to_downloads`), and the answer to an
//! attachment upload (`POST /api/sessions/{id}/attachments`).
//!
//! The helm encodes the answers and decodes the request with these types, and the GPUI app's helm client does the
//! opposite with the same ones. Until 2026-11-15 the helm kept them private and the client restated them, with only a
//! stub server pinning the answers; the migration's orchestrator asked that day for one definition both sides use, as
//! [`crate::session_requests`] is for launches.
//!
//! NOTE: The helm and the desktop app that share these types are always one build (R-43VDK), so the format may
//! change on both sides at once. The tests below pin the literal JSON so that a change is deliberate.
//!
//! Not here: the upload's own request. Its bytes are the raw body and its proposed name is the `filename` query
//! parameter, which the client builds through [`crate::ui_channel::ApiPath`]'s percent-encoding rather than a serde
//! type, so there is no shared struct to hold it. The download's octet body is not JSON either.

use serde::{Deserialize, Serialize};

use crate::DownloadFileInfo;

/// The body of both `files/stat` and `files/download`: the path as the session printed it, which the session's host
/// resolves against the session's working directory and home.
///
/// `save_to_downloads` asks the desktop helm to save into Downloads and stream [`DownloadProgressEvent`]s
/// in place of the bytes. `open` additionally asks it to open the saved file. The helm refuses a request
/// for a capability it lacks. Stat ignores both flags. Omitted flags decode as false.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileRequest {
    pub path: String,
    #[serde(default)]
    pub save_to_downloads: bool,
    #[serde(default)]
    pub open: bool,
}

/// The helm's answer to a hover check: fresh evidence from the session's host, never cached.
///
/// `info` is the host's own report (resolved absolute path, size, and a typed refusal such as a folder or a file over
/// [`crate::DOWNLOAD_LIMIT_BYTES`]), flattened beside `host`, so a refusal is data in a successful answer rather than an
/// HTTP error.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileStat {
    /// The host's display name, for the disclosure.
    pub host: String,
    /// Whether a modifier-click may open the saved file. Left out (`None`) by a helm with no native opener (a server
    /// helm), where opening is never offered; `Some(false)` when the file is not ready or its type is not on the list.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub can_open: Option<bool>,
    #[serde(flatten)]
    pub info: DownloadFileInfo,
}

/// One line of a native save's NDJSON response (R-ESSR9). HTTP 200 says only that the host opened the file.
/// A stream that ends without either `Saved` or `Error` has lost its outcome.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum DownloadProgressEvent {
    /// The file can grow or shrink during the read. The opening size never decides completion.
    Progress {
        received: u64,
        total: Option<u64>,
    },
    /// The host reached EOF. The client can no longer cancel publication.
    Publishing,
    Saved(DownloadReply),
    /// The status and text the helm would send if it could still set the HTTP status.
    Error {
        status: u16,
        message: String,
    },
}

/// The saved file's local path, and what came of opening it when the request
/// asked to. `opened` is present only when the request asked to open, and `open_error` only when that open was refused
/// or failed; the save itself succeeded either way.
///
/// NOTE: The field order is the wire order, on purpose. Before the type was shared, the helm built this answer as a
/// `serde_json` object, adding `path`, then `opened`, then `open_error`. Only the desktop app's helm saves natively, and
/// in that binary the vendored GPUI crates turn on serde_json's `preserve_order`, so its objects kept that insertion
/// order. A struct serializes in field order whatever serde_json's features are, so this order now holds in every
/// build.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DownloadReply {
    /// The saved file's path, under a no-clobber name (`report (1).pdf`) when the plain one was taken.
    pub path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub opened: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open_error: Option<String>,
}

/// The helm's answer to a published attachment upload: the attachment's absolute path on the session's host, as the
/// supervisor published it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UploadReply {
    pub path: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DownloadFileStatus;

    /// Decode `json` as `T`, check it is `expected`, and check `expected` encodes back to exactly `json`.
    fn pinned<T>(json: &str, expected: T)
    where
        T: Serialize + serde::de::DeserializeOwned + PartialEq + std::fmt::Debug,
    {
        assert_eq!(serde_json::from_str::<T>(json).unwrap(), expected, "{json}");
        assert_eq!(serde_json::to_string(&expected).unwrap(), json);
    }

    /// Both sides use the same types, so a round trip alone would miss accidental changes to the JSON.
    /// Pin every body and save event in both directions, including absent opening fields and null sizes.
    #[farhelm_testtrace::test]
    fn every_body_decodes_from_and_encodes_to_its_literal_json() {
        let request = |save_to_downloads, open| FileRequest {
            path: "out/a.md".into(),
            save_to_downloads,
            open,
        };
        pinned(
            r#"{"path":"out/a.md","save_to_downloads":true,"open":true}"#,
            request(true, true),
        );
        let stat = |can_open, size, status| FileStat {
            host: "build-box".into(),
            can_open,
            info: DownloadFileInfo {
                path: "/home/u/a.md".into(),
                size,
                status,
            },
        };
        pinned(
            r#"{"host":"build-box","path":"/home/u/a.md","size":null,"status":"not_readable"}"#,
            stat(None, None, DownloadFileStatus::NotReadable),
        );
        pinned(
            r#"{"host":"build-box","can_open":false,"path":"/home/u/a.md","size":100000001,"status":"too_large"}"#,
            stat(Some(false), Some(100_000_001), DownloadFileStatus::TooLarge),
        );
        let saved = |opened, open_error: Option<&str>| DownloadReply {
            path: "/dl/a (1).md".into(),
            opened,
            open_error: open_error.map(Into::into),
        };
        use DownloadProgressEvent::*;
        pinned(
            r#"{"event":"progress","received":0,"total":null}"#,
            Progress {
                received: 0,
                total: None,
            },
        );
        pinned(
            r#"{"event":"progress","received":11,"total":3}"#,
            Progress {
                received: 11,
                total: Some(3),
            },
        );
        pinned(r#"{"event":"publishing"}"#, Publishing);
        pinned(
            r#"{"event":"error","status":500,"message":"read failed"}"#,
            Error {
                status: 500,
                message: "read failed".into(),
            },
        );
        pinned(
            r#"{"event":"saved","path":"/dl/a (1).md"}"#,
            Saved(saved(None, None)),
        );
        pinned(
            r#"{"event":"saved","path":"/dl/a (1).md","opened":true}"#,
            Saved(saved(Some(true), None)),
        );
        pinned(
            r#"{"event":"saved","path":"/dl/a (1).md","opened":false,"open_error":"opening downloaded files is turned off in settings"}"#,
            Saved(saved(
                Some(false),
                Some("opening downloaded files is turned off in settings"),
            )),
        );
        pinned(
            r#"{"path":"/att/s1/shot.png"}"#,
            UploadReply {
                path: "/att/s1/shot.png".into(),
            },
        );
    }

    /// Omission must never request a native side effect. Pin the defaults independently of the client,
    /// which always supplies both flags.
    #[farhelm_testtrace::test]
    fn optional_fields_may_be_left_out() {
        let request: FileRequest = serde_json::from_str(r#"{"path":"a.md"}"#).unwrap();
        assert_eq!((request.save_to_downloads, request.open), (false, false));
        let request: FileRequest =
            serde_json::from_str(r#"{"path":"a.md","save_to_downloads":true}"#).unwrap();
        assert_eq!((request.save_to_downloads, request.open), (true, false));
    }
}
