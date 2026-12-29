//! The transfer client against a scripted HTTP server standing in for the helm's transfer routes.
//!
//! A real helm cannot answer a stat, a download or an upload here (each needs a supervisor and a running session), so
//! this server reads one request the way a helm would, hands it to the test whole (method, target, headers and the body
//! as framed by `Content-Length`), and answers with a scripted status and body, or drops the connection. The real
//! routes' paths, credential check and request decoding are pinned against a real helm in `tests/real_helm.rs`, and so
//! is a configuration's way out and back in, which needs neither. Every test is bounded, so a regression fails instead
//! of hanging.

use super::*;
use farhelm_proto::{DownloadFileInfo, DownloadFileStatus};
use std::net::SocketAddr;
use std::time::Duration;
use tokio::io::AsyncWriteExt;
use tokio::net::{TcpListener, TcpSocket, TcpStream};

const SECRET: &str = "device-secret";

/// One request as the server read it.
struct Received {
    head: String,
    body: Vec<u8>,
}

impl Received {
    /// A header's value, by case-insensitive name.
    fn header(&self, name: &str) -> Option<&str> {
        self.head.lines().skip(1).find_map(|line| {
            let (key, value) = line.split_once(':')?;
            key.eq_ignore_ascii_case(name).then(|| value.trim())
        })
    }
}

/// How the server answers the one request it serves.
enum Script {
    Answer(u16, &'static str),
    /// Like `Answer`, with one more header line.
    Marked(u16, &'static str, &'static str),
    /// A 302 whose `Location` is the root of the server at this address. Without a target, an HTTP client hands a
    /// redirect back whether or not it follows redirects, so only one with a target shows which it does.
    Redirect(SocketAddr),
    /// Any bytes as the body, framed by `Content-Length`.
    Bytes(u16, Vec<u8>),
    /// A 200 with a chunked body, as the helm streams a relayed file (it promises no length, since the file may change
    /// while it is read).
    Chunked(Vec<u8>),
    /// A chunked 200 that closes after these bytes without the terminating chunk: a host read that failed after the
    /// helm sent its headers, which the helm can only signal by ending the body early.
    CutShort(Vec<u8>),
    /// A valid stat answer padded with whitespace past the client's cap, so only the cap can refuse it.
    Oversized,
    /// Read the request whole, then close without a byte of answer: the helm process dying mid-transfer.
    Drop,
}

/// A server for one connection, scripted by [`Script`].
struct Stub {
    addr: SocketAddr,
    received: oneshot::Receiver<Received>,
    task: tokio::task::JoinHandle<()>,
}

impl Stub {
    async fn start(script: Script) -> Stub {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let (tx, received) = oneshot::channel();
        let task = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            let request = read_request(&mut socket).await;
            let _ = tx.send(request);
            match script {
                Script::Answer(status, body) => {
                    socket
                        .write_all(&answer(status, body.as_bytes()))
                        .await
                        .unwrap();
                }
                Script::Marked(status, header, body) => {
                    socket
                        .write_all(&answer_with(status, header, body.as_bytes()))
                        .await
                        .unwrap();
                }
                Script::Redirect(target) => {
                    let location = format!("Location: http://{target}/");
                    socket
                        .write_all(&answer_with(302, &location, b"moved"))
                        .await
                        .unwrap();
                }
                Script::Bytes(status, body) => {
                    // A client that stops at its cap closes mid-body, so this write may fail.
                    let _ = socket.write_all(&answer(status, &body)).await;
                }
                Script::Chunked(body) => {
                    socket.write_all(&chunked(&body, true)).await.unwrap();
                }
                Script::CutShort(body) => {
                    socket.write_all(&chunked(&body, false)).await.unwrap();
                }
                Script::Oversized => {
                    let mut body =
                        br#"{"host":"h","path":"/a","size":1,"status":"ready"}"#.to_vec();
                    body.resize(ANSWER_MAX_BYTES + 1, b' ');
                    // The client stops reading at the cap and closes, so this write may fail.
                    let _ = socket.write_all(&answer(200, &body)).await;
                }
                Script::Drop => {}
            }
        });
        Stub {
            addr,
            received,
            task,
        }
    }

    /// The request the server read. Joins the server first, so an assertion that failed inside it fails the test with
    /// its own message rather than as a missing request.
    async fn request(self) -> Received {
        self.task.await.unwrap();
        self.received.await.unwrap()
    }
}

/// An HTTP answer with `status` and `body`, closing the connection after it.
fn answer(status: u16, body: &[u8]) -> Vec<u8> {
    let mut answer = format!(
        "HTTP/1.1 {status} X\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    )
    .into_bytes();
    answer.extend_from_slice(body);
    answer
}

/// Like [`answer`], with one more header line right after the status line.
fn answer_with(status: u16, header: &str, body: &[u8]) -> Vec<u8> {
    let plain = answer(status, body);
    let status_line = format!("HTTP/1.1 {status} X\r\n").len();
    [
        &plain[..status_line],
        header.as_bytes(),
        b"\r\n",
        &plain[status_line..],
    ]
    .concat()
}

/// A 200 answer carrying `body` chunked, in 16 KiB chunks, closing the connection after it; with `whole` false, it
/// stops before the terminating chunk, so the body never ends properly.
fn chunked(body: &[u8], whole: bool) -> Vec<u8> {
    let mut answer =
        b"HTTP/1.1 200 X\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n".to_vec();
    for chunk in body.chunks(16 * 1024) {
        answer.extend_from_slice(format!("{:x}\r\n", chunk.len()).as_bytes());
        answer.extend_from_slice(chunk);
        answer.extend_from_slice(b"\r\n");
    }
    if whole {
        answer.extend_from_slice(b"0\r\n\r\n");
    }
    answer
}

/// Read a request head, up to and including its blank line.
async fn read_head(socket: &mut TcpStream) -> String {
    let mut bytes = Vec::new();
    let mut byte = [0u8; 1];
    while !bytes.ends_with(b"\r\n\r\n") {
        assert_eq!(
            socket.read(&mut byte).await.unwrap(),
            1,
            "the request head ended early"
        );
        bytes.push(byte[0]);
    }
    String::from_utf8(bytes).unwrap()
}

async fn read_request(socket: &mut TcpStream) -> Received {
    let mut received = Received {
        head: read_head(socket).await,
        body: Vec::new(),
    };
    assert_eq!(
        received.header("transfer-encoding"),
        None,
        "the helm frames bodies by Content-Length"
    );
    let length: usize = received
        .header("content-length")
        .map_or(0, |value| value.parse().unwrap());
    received.body = vec![0; length];
    socket.read_exact(&mut received.body).await.unwrap();
    received
}

fn endpoint(addr: SocketAddr) -> HelmEndpoint {
    HelmEndpoint::new(addr, SECRET)
}

/// Check that a failure's words tell the user the cause (`cause`, in part, since the rest is the libraries' wording)
/// and nothing of the request's internal address, which is what `reqwest::Error` prints on its own.
fn assert_says(error: &TransferError, cause: &str, addr: SocketAddr) {
    let text = error.to_string();
    assert!(text.contains(cause), "{text}");
    for internal in ["http://", &addr.ip().to_string(), &addr.port().to_string()] {
        assert!(!text.contains(internal), "{internal} in {text}");
    }
}

async fn bounded<T>(work: impl Future<Output = T>) -> T {
    tokio::time::timeout(Duration::from_secs(60), work)
        .await
        .expect("the step finished in time")
}

/// The hover check is the helm's stat route: a POST to the session's `files/stat` with the device credential and the
/// path in a JSON body that asks for no save, answered by the host's evidence. Pinned because the old crate docs
/// called it a GET on the channel, and because the answer's flattened shape (the host's display name and the open
/// hint beside the protocol's path, size and status) is what the disclosure reads. The request's bytes are pinned
/// exactly so changing the format shared with the embedded helm is deliberate (R-43VDK).
#[tokio::test]
async fn stat_posts_the_path_and_decodes_the_hosts_evidence() {
    bounded(async {
        let stub = Stub::start(Script::Answer(
            200,
            r#"{"host":"build-box","can_open":true,"path":"/home/u/a.md","size":12,"status":"ready"}"#,
        ))
        .await;
        let stat = spawn(endpoint(stub.addr)).stat("s1", "a.md").await.unwrap();
        assert_eq!(
            stat,
            FileStat {
                host: "build-box".into(),
                can_open: Some(true),
                info: DownloadFileInfo {
                    path: "/home/u/a.md".into(),
                    size: Some(12),
                    status: DownloadFileStatus::Ready,
                },
            }
        );
        let request = stub.request().await;
        assert!(request.head.starts_with("POST /api/sessions/s1/files/stat HTTP/1.1\r\n"));
        assert_eq!(request.header("authorization"), Some("Bearer device-secret"));
        assert_eq!(
            String::from_utf8(request.body).unwrap(),
            r#"{"path":"a.md","save_to_downloads":false,"open":false}"#
        );
    })
    .await;
}

/// A server helm has no native opener and leaves `can_open` out, and a host with no readable metadata sends a null
/// size; the GUI must read both as absent rather than fail the hover, and must read each typed refusal by its
/// snake_case spelling. Specified: that answer, written as such a helm writes it, decodes to no open hint, no size and
/// the named refusal.
#[tokio::test]
async fn a_stat_answer_without_an_open_hint_or_size_decodes_as_absent() {
    bounded(async {
        let stub = Stub::start(Script::Answer(
            200,
            r#"{"host":"build-box","path":"/home/u/a.md","size":null,"status":"not_readable"}"#,
        ))
        .await;
        let stat = spawn(endpoint(stub.addr)).stat("s1", "a.md").await.unwrap();
        assert_eq!((stat.can_open, stat.info.size), (None, None));
        assert_eq!(stat.info.status, DownloadFileStatus::NotReadable);
    })
    .await;
}

/// A click always asks the helm for its native save (the desktop app never takes the bytes itself), with `open` only
/// for the modifier-click, and the saved path comes back with what came of opening. An open that failed is still a
/// successful save: R-NQW57 says opening can never turn a save into a failed download.
#[tokio::test]
async fn download_asks_for_the_native_save_and_reports_the_open_outcome() {
    bounded(async {
        for (open, answer, expected) in [
            (false, r#"{"event":"saved","path":"/dl/a.md"}"#, OpenOutcome::NotAsked),
            (true, r#"{"event":"saved","path":"/dl/a.md","opened":true}"#, OpenOutcome::Opened),
            (
                true,
                r#"{"event":"saved","path":"/dl/a.md","opened":false,"open_error":"opening downloaded files is turned off in settings"}"#,
                OpenOutcome::NotOpened("opening downloaded files is turned off in settings".into()),
            ),
        ] {
            let stream = format!(
                "{}\n{}\n{}\n{answer}\n",
                r#"{"event":"progress","received":0,"total":1}"#,
                r#"{"event":"progress","received":2,"total":1}"#,
                r#"{"event":"publishing"}"#,
            );
            let stub = Stub::start(Script::Chunked(stream.into_bytes())).await;
            let (save, updates) = spawn(endpoint(stub.addr)).download("s1", "a.md", open);
            let saved = save.await.unwrap();
            assert_eq!(updates.latest(), DownloadProgress {
                received: 2, total: Some(1), publishing: true,
            });
            assert_eq!(
                saved,
                SavedDownload {
                    path: "/dl/a.md".into(),
                    open: expected
                }
            );
            let request = stub.request().await;
            assert!(request.head.starts_with("POST /api/sessions/s1/files/download HTTP/1.1\r\n"));
            assert_eq!(
                String::from_utf8(request.body).unwrap(),
                format!(r#"{{"path":"a.md","save_to_downloads":true,"open":{open}}}"#)
            );
        }
    })
    .await;
}

/// A host can fail after the helm has started the response. Keep the same refusal and words the GUI would
/// get before streaming, even if it already discarded its progress reader.
#[tokio::test]
async fn a_download_error_after_progress_is_a_refusal() {
    bounded(async {
        let stub = Stub::start(Script::Answer(
            200,
            concat!(
                "{\"event\":\"progress\",\"received\":0,\"total\":null}\n",
                "{\"event\":\"error\",\"status\":502,\"message\":\"read failed\"}\n",
            ),
        ))
        .await;
        let (save, _) = spawn(endpoint(stub.addr)).download("s1", "a.md", false);
        assert_eq!(
            save.await,
            Err(TransferError::Refused {
                status: 502,
                message: "read failed".into(),
            })
        );
        stub.request().await;
    })
    .await;
}

/// Progress, publication and a partial final line all leave the outcome unknown. Read this as a lost answer
/// even with a clean HTTP EOF. A complete but unreadable line instead tells us the peer sent a bad reply.
#[tokio::test]
async fn a_download_needs_a_complete_outcome_line() {
    bounded(async {
        for script in [
            Script::Answer(200, ""),
            Script::Answer(200, "{\"event\":\"publishing\"}\n"),
            Script::Answer(200, "{\"event\":\"saved\",\"path\":\"/dl/a.md\"}"),
            Script::CutShort(b"{\"event\":\"progress\",\"received\":0,\"total\":null}\n".to_vec()),
        ] {
            let stub = Stub::start(script).await;
            let (save, _) = spawn(endpoint(stub.addr)).download("s1", "a.md", false);
            assert!(matches!(save.await, Err(TransferError::Lost(_))));
            stub.request().await;
        }
        let stub = Stub::start(Script::Answer(200, "{\"path\":\"/dl/a.md\"}\n")).await;
        let (save, _) = spawn(endpoint(stub.addr)).download("s1", "a.md", false);
        assert!(matches!(save.await, Err(TransferError::BadReply(_))));
        stub.request().await;
    })
    .await;
}

/// A stalled host can keep a save running indefinitely. Bound each line across HTTP chunks, allowing a
/// response longer than the cap when every individual line fits. Padding leaves the JSON valid in both cases.
#[tokio::test]
async fn a_download_caps_each_event_separately() {
    bounded(async {
        for size in [ANSWER_MAX_BYTES, ANSWER_MAX_BYTES + 1] {
            let mut body = br#"{"event":"progress","received":0,"total":0}"#.to_vec();
            body.resize(size, b' ');
            body.extend_from_slice(
                b"\n{\"event\":\"publishing\"}\n{\"event\":\"saved\",\"path\":\"/dl/a.md\"}\n",
            );
            let stub = Stub::start(Script::Bytes(200, body)).await;
            let (save, _) = spawn(endpoint(stub.addr)).download("s1", "a.md", false);
            if size == ANSWER_MAX_BYTES {
                assert_eq!(save.await.unwrap().path, "/dl/a.md");
            } else {
                assert!(matches!(save.await, Err(TransferError::BadReply(_))));
            }
            stub.request().await;
        }
    })
    .await;
}

/// A save must be cancellable while waiting for more bytes, even when the count has reached the total.
/// Wait for the client to see progress, then keep the reader alive to prove only the transfer owns the request.
#[tokio::test]
async fn dropping_a_download_during_progress_closes_the_stream() {
    use futures_util::FutureExt;

    bounded(async {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let (mut save, mut updates) =
            spawn(endpoint(listener.local_addr().unwrap())).download("s1", "a.md", false);
        let (mut socket, _) = listener.accept().await.unwrap();
        read_request(&mut socket).await;
        let progress = b"{\"event\":\"progress\",\"received\":2,\"total\":2}\n";
        socket.write_all(&chunked(progress, false)).await.unwrap();
        updates.0.changed().await.unwrap();
        assert_eq!(
            updates.latest(),
            DownloadProgress {
                received: 2,
                total: Some(2),
                publishing: false,
            }
        );
        assert!((&mut save).now_or_never().is_none());
        drop(save);
        assert_eq!(socket.read(&mut [0]).await.unwrap(), 0);
        assert_eq!(updates.latest().received, 2);
    })
    .await;
}

/// Copying a file into the clipboard reads its contents without touching Downloads, so a download of bytes must ask
/// the download route for neither a save nor an open (which is what makes the helm relay the file as the body), with
/// the device credential, and must hand back the body exactly, across many chunks. The helm streams that body chunked
/// with no length, which is the framing that matters; a `Content-Length` body reads the same. The request's bytes are
/// pinned exactly, like stat's, so a change is deliberate (R-43VDK). An empty file gives an empty answer.
#[tokio::test]
async fn download_bytes_asks_for_a_relay_and_answers_the_body_exactly() {
    bounded(async {
        let full: Vec<u8> = (0..300_000).map(|i| (i % 251) as u8).collect();
        for (contents, chunked) in [
            (full.clone(), true),
            (Vec::new(), true),
            (full, false),
            (Vec::new(), false),
        ] {
            let script = if chunked {
                Script::Chunked(contents.clone())
            } else {
                Script::Bytes(200, contents.clone())
            };
            let stub = Stub::start(script).await;
            let read = spawn(endpoint(stub.addr))
                .download_bytes("s1", "a.md", 10_000_000)
                .await
                .unwrap();
            assert!(read == contents, "the body arrived changed");
            let request = stub.request().await;
            assert!(
                request
                    .head
                    .starts_with("POST /api/sessions/s1/files/download HTTP/1.1\r\n")
            );
            assert_eq!(
                request.header("authorization"),
                Some("Bearer device-secret")
            );
            assert_eq!(
                String::from_utf8(request.body).unwrap(),
                r#"{"path":"a.md","save_to_downloads":false,"open":false}"#
            );
        }
    })
    .await;
}

/// The cap is the caller's promise to the user ("up to 10 MB"), so it must hold exactly: a file of exactly the cap is
/// read whole, and one byte more is refused as `TooLarge` naming the cap, never as a broken answer
/// (`TransferError::BadReply`), which would tell the user something went wrong rather than that the file is too big.
#[tokio::test]
async fn download_bytes_reads_exactly_the_cap_and_refuses_one_byte_more() {
    bounded(async {
        const CAP: usize = 70_000;
        let stub = Stub::start(Script::Bytes(200, vec![b'x'; CAP])).await;
        let read = spawn(endpoint(stub.addr))
            .download_bytes("s1", "a.txt", CAP)
            .await
            .unwrap();
        assert_eq!(read.len(), CAP);
        stub.request().await;

        let stub = Stub::start(Script::Bytes(200, vec![b'x'; CAP + 1])).await;
        let error = spawn(endpoint(stub.addr))
            .download_bytes("s1", "a.txt", CAP)
            .await
            .unwrap_err();
        assert_eq!(error, TransferError::TooLarge { max_bytes: CAP });
        assert!(error.to_string().contains(&CAP.to_string()), "{error}");
        stub.request().await;
    })
    .await;
}

/// A file far over the cap must not be read to its end before the refusal: the client stops at the cap and drops the
/// connection, so the helm (and the host behind it) stops sending. Specified: the server's write of a 32 MiB body
/// fails because the client closed mid-body, which a client that read everything and then refused would not cause.
///
/// NOTE: That oracle assumes default loopback socket buffers, far smaller than 32 MiB, as the mid-body upload drop test
/// does. On a host that buffers it all, the write succeeds and this test fails; it cannot pass falsely.
#[tokio::test]
async fn download_bytes_stops_reading_at_the_cap() {
    const SIZE: usize = 32 * 1024 * 1024;
    bounded(async {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            read_request(&mut socket).await;
            socket.write_all(&answer(200, &vec![b'x'; SIZE])).await
        });
        let error = spawn(endpoint(addr))
            .download_bytes("s1", "big.bin", 1024)
            .await
            .unwrap_err();
        assert_eq!(error, TransferError::TooLarge { max_bytes: 1024 });
        assert!(
            server.await.unwrap().is_err(),
            "the client read the whole body before refusing it"
        );
    })
    .await;
}

/// The helm refuses a download of bytes the way it refuses every file route, and the GUI's copy status shows those
/// words: a plain-text refusal arrives as its status and trimmed words, one with no words as an empty message (for
/// the GUI's own fallback), and a refused credential as the fixed sentence rather than the 401's JSON. A chunked body
/// whose connection closes before its terminating chunk, which is how the helm reports a host read failing after its
/// headers, is a cut-short file. Only a connection lost before the answer blames the helm. Keep the underlying
/// cause for the log, without the internal address it came from.
#[tokio::test]
async fn download_bytes_reports_refusals_and_a_cut_short_body() {
    bounded(async {
        for (status, body, message) in [
            (
                404,
                "no such session on this host entry\n",
                "no such session on this host entry",
            ),
            (404, "", ""),
            (401, r#"{"error":"unauthorized"}"#, CREDENTIAL_REFUSED),
        ] {
            let stub = Stub::start(Script::Answer(status, body)).await;
            let error = spawn(endpoint(stub.addr))
                .download_bytes("s1", "a.txt", 1024)
                .await
                .unwrap_err();
            assert_eq!(
                error,
                TransferError::Refused {
                    status,
                    message: message.into()
                }
            );
            stub.request().await;
        }

        let stub = Stub::start(Script::CutShort(b"partial".to_vec())).await;
        let error = spawn(endpoint(stub.addr))
            .download_bytes("s1", "a.txt", 1024)
            .await
            .unwrap_err();
        assert!(matches!(error, TransferError::BodyCutShort(_)), "{error:?}");
        assert_says(&error, "unexpected EOF", stub.addr);
        stub.request().await;

        let stub = Stub::start(Script::Drop).await;
        let error = spawn(endpoint(stub.addr))
            .download_bytes("s1", "a.txt", 1024)
            .await
            .unwrap_err();
        assert!(matches!(error, TransferError::Lost(_)), "{error:?}");
        stub.request().await;
    })
    .await;
}

/// An upload streams the file from disk with the size the helm declares to the supervisor: `Content-Length` matches
/// the file and the body arrives whole and unchanged across several read chunks, with the proposed name in the query.
/// The helm refuses an upload without `Content-Length`, and a chunked body would never carry one. An empty file goes
/// out as an empty body with `Content-Length: 0`, the one case the streamed body is not used for.
#[tokio::test]
async fn upload_streams_the_whole_file_with_its_content_length() {
    bounded(async {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("shot.png");
        let full: Vec<u8> = (0..UPLOAD_READ_BYTES * 3 + 17)
            .map(|i| (i % 251) as u8)
            .collect();
        for bytes in [full, Vec::new()] {
            std::fs::write(&file, &bytes).unwrap();
            let stub = Stub::start(Script::Answer(200, r#"{"path":"/att/s1/shot.png"}"#)).await;

            let path = spawn(endpoint(stub.addr))
                .upload("s1", file.clone(), "my shot.png")
                .await
                .unwrap();
            assert_eq!(path, "/att/s1/shot.png");
            let request = stub.request().await;
            assert!(
                request.head.starts_with(
                    "POST /api/sessions/s1/attachments?filename=my%20shot.png HTTP/1.1\r\n"
                ),
                "{}",
                request.head
            );
            assert_eq!(
                request.header("authorization"),
                Some("Bearer device-secret")
            );
            assert_eq!(
                request.header("content-length"),
                Some(bytes.len().to_string().as_str())
            );
            assert!(request.body == bytes, "the body arrived changed");
        }
    })
    .await;
}

/// The helm's refusal reaches the GUI as its status and its own words, trimmed, because those words are what make
/// the failure line actionable. For an upload, a 4xx means nothing was published, while a 5xx cannot promise that:
/// the helm also answers 5xx when its supervisor connection dies during the commit.
#[tokio::test]
async fn a_refusal_carries_the_helms_status_and_words() {
    bounded(async {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a.txt");
        std::fs::write(&file, b"hello").unwrap();
        for (status, outcome) in [
            (404, UploadOutcome::NotPublished),
            (500, UploadOutcome::Unknown),
        ] {
            let stub = Stub::start(Script::Answer(
                status,
                "no such session on this host entry\n",
            ))
            .await;
            let error = spawn(endpoint(stub.addr))
                .upload("s1", file.clone(), "a.txt")
                .await
                .unwrap_err();
            assert_eq!(
                error,
                TransferError::Refused {
                    status,
                    message: "no such session on this host entry".into()
                }
            );
            assert_eq!(error.upload_outcome(), outcome);
            stub.request().await;
        }
    })
    .await;
}

/// Why: a redirect can only lead away from the helm, which is always loopback and never sends one. A client that
/// followed it would contact whatever server it names and take that server's answer for the helm's, here a finished
/// upload.
/// Specified: a 302 is a refusal like any other status, with an unknown upload outcome because the helm promises
/// nothing by it, and the server it names never gets a connection. That server would answer a followed redirect with a
/// valid upload at once, so a client that follows fails here without a wait.
#[tokio::test]
async fn a_redirect_is_refused_and_never_followed() {
    bounded(async {
        let elsewhere = Stub::start(Script::Answer(200, r#"{"path":"/att/s1/a.txt"}"#)).await;
        let stub = Stub::start(Script::Redirect(elsewhere.addr)).await;
        let error = spawn(endpoint(stub.addr))
            .upload_bytes("s1", b"hello".to_vec(), "a.txt")
            .await
            .unwrap_err();
        assert_eq!(
            error,
            TransferError::Refused {
                status: 302,
                message: "moved".into()
            }
        );
        assert_eq!(error.upload_outcome(), UploadOutcome::Unknown);
        stub.request().await;

        // A stub serves its first connection only, so if this one is served, no other came before it.
        let mut own = TcpStream::connect(elsewhere.addr).await.unwrap();
        own.write_all(b"GET /from-the-test HTTP/1.1\r\n\r\n")
            .await
            .unwrap();
        let first = elsewhere.request().await.head;
        assert!(first.starts_with("GET /from-the-test "), "{first}");
    })
    .await;
}

/// The helm's mark is what lets the app say that a full disk stored nothing, instead of that it can't tell: a 500
/// alone also means "the connection died during the commit" (R-632BV). Specified: a 500 whose upload-outcome header has
/// its one value reads as not published, with the helm's status and words kept; a header with another value, which no
/// helm sends, reads as unknown like none at all (`a_refusal_carries_the_helms_status_and_words`). The header's bytes
/// are spelled out, because they are the contract with the helm.
#[tokio::test]
async fn a_marked_server_error_reads_as_not_published() {
    bounded(async {
        for (header, outcome) in [
            (
                "x-farhelm-upload-outcome: definitely-unpublished",
                UploadOutcome::NotPublished,
            ),
            ("x-farhelm-upload-outcome: probably", UploadOutcome::Unknown),
        ] {
            let stub = Stub::start(Script::Marked(
                500,
                header,
                "no space left; nothing was stored",
            ))
            .await;
            let error = spawn(endpoint(stub.addr))
                .upload_bytes("s1", b"hello".to_vec(), "a.txt")
                .await
                .unwrap_err();
            assert_eq!(error.upload_outcome(), outcome, "{header}");
            assert_eq!(
                error.to_string(),
                "the helm refused with HTTP 500: no space left; nothing was stored"
            );
            stub.request().await;
        }
    })
    .await;
}

/// A connection that dies fails visibly instead of hanging, and an upload's failure says how far it got: one the
/// helm took whole and never answered may have been published, while one that could not connect at all, or whose
/// local file could not be opened, definitely was not. A refused connection says so, and names no internal address
/// (R-0GZCQ).
#[tokio::test]
async fn a_dead_connection_fails_visibly_and_says_whether_an_upload_may_have_landed() {
    bounded(async {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a.txt");
        std::fs::write(&file, b"hello").unwrap();

        let stub = Stub::start(Script::Drop).await;
        let addr = stub.addr;
        let error = spawn(endpoint(addr))
            .upload("s1", file.clone(), "a.txt")
            .await
            .unwrap_err();
        assert_eq!(
            stub.request().await.body,
            b"hello",
            "the premise: the helm got the whole body"
        );
        assert!(matches!(error, TransferError::Lost(_)), "{error:?}");
        assert_says(&error, "connection closed", addr);
        assert_eq!(error.upload_outcome(), UploadOutcome::Unknown);

        let stub = Stub::start(Script::Drop).await;
        let error = spawn(endpoint(stub.addr))
            .stat("s1", "a.txt")
            .await
            .unwrap_err();
        assert!(matches!(error, TransferError::Lost(_)), "{error:?}");
        stub.request().await;

        // Hold the port without listening until the connection is refused.
        let reserved = TcpSocket::new_v4().unwrap();
        reserved.bind("127.0.0.1:0".parse().unwrap()).unwrap();
        let closed = reserved.local_addr().unwrap();
        let error = spawn(endpoint(closed))
            .upload("s1", file, "a.txt")
            .await
            .unwrap_err();
        assert!(matches!(error, TransferError::NotSent(_)), "{error:?}");
        assert_says(&error, "refused", closed);
        assert_eq!(error.upload_outcome(), UploadOutcome::NotPublished);

        let error = spawn(endpoint(closed))
            .upload("s1", dir.path().join("missing"), "missing")
            .await
            .unwrap_err();
        assert!(matches!(error, TransferError::File(_)), "{error:?}");
        assert_eq!(error.upload_outcome(), UploadOutcome::NotPublished);
    })
    .await;
}

/// `TransferError::File` promises nothing was published, which holds only if a file that changed size never completes
/// the declared body: the helm publishes once the declared length has arrived. A shrunk file fails before its bytes
/// run out, and a grown one fails in place of its last chunk, so the stream never yields the declared length either
/// way. (An empty file's check is in `FileBody::open`, which a test cannot race; its body is never streamed.)
#[tokio::test]
async fn a_file_that_changes_size_never_completes_its_declared_body() {
    use futures_util::StreamExt;
    bounded(async {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("growing.log");
        for (declared, actual) in [(UPLOAD_READ_BYTES + 10, UPLOAD_READ_BYTES + 5), (10, 11)] {
            std::fs::write(&file, vec![b'x'; declared]).unwrap();
            let (body, size) = FileBody::open(&file, Arc::default()).await.unwrap();
            assert_eq!(
                size, declared as u64,
                "the premise: the size is measured at open"
            );
            std::fs::write(&file, vec![b'x'; actual]).unwrap();

            let mut yielded = 0;
            let mut stream = std::pin::pin!(body.into_stream());
            let mut failed = false;
            while let Some(chunk) = stream.next().await {
                match chunk {
                    Ok(chunk) => yielded += chunk.len(),
                    Err(_) => failed = true,
                }
            }
            assert!(failed, "{declared} -> {actual}: the change went unnoticed");
            assert!(
                yielded < declared,
                "{declared} -> {actual}: the stream handed over the whole declared body"
            );
        }
    })
    .await;
}

/// A file cut short while its upload is on the wire must fail as `TransferError::File`, which promises nothing was
/// published, and not as a lost connection, which would leave the GUI saying the outcome is unknown. This guards the
/// mapping from reqwest's opaque body error back to the reading failure. The file is far larger than the loopback
/// socket buffers, and the server stops reading after the request head, so the client is still reading the file when
/// the test truncates it.
#[tokio::test]
async fn a_file_cut_short_mid_upload_fails_as_unpublished() {
    const SIZE: usize = 32 * 1024 * 1024;
    bounded(async {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("big.bin");
        std::fs::write(&file, vec![b'x'; SIZE]).unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let (head_tx, head) = oneshot::channel();
        let (go, go_rx) = oneshot::channel::<()>();
        let server = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            read_head(&mut socket).await;
            head_tx.send(()).unwrap();
            go_rx.await.unwrap();
            // Drain until the client gives up; a reset is as good an ending as a close.
            let mut body = Vec::new();
            let _ = socket.read_to_end(&mut body).await;
            body.len()
        });

        let upload = spawn(endpoint(addr)).upload("s1", file.clone(), "big.bin");
        head.await.unwrap();
        std::fs::OpenOptions::new()
            .write(true)
            .open(&file)
            .unwrap()
            .set_len(0)
            .unwrap();
        go.send(()).unwrap();

        let error = upload.await.unwrap_err();
        assert!(matches!(error, TransferError::File(_)), "{error:?}");
        assert_eq!(error.upload_outcome(), UploadOutcome::NotPublished);
        assert!(
            server.await.unwrap() < SIZE,
            "the premise: the body was cut short"
        );
    })
    .await;
}

/// Dropping a transfer's future (the pointer left the link, the terminal closed) must abandon the request, not leave
/// it running unseen: the connection closes, which is what makes the helm stop the work on its side. This is a stat
/// whose request went out whole; the next test drops an upload mid-body.
#[tokio::test]
async fn dropping_a_transfer_closes_its_connection() {
    bounded(async {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let transfers = spawn(endpoint(listener.local_addr().unwrap()));
        let mut stat = transfers.stat("s1", "a.txt");
        let (mut socket, _) = tokio::select! {
            accepted = listener.accept() => accepted.unwrap(),
            _ = &mut stat => panic!("the stat answered without a helm"),
        };
        read_request(&mut socket).await;
        drop(stat);
        let mut rest = Vec::new();
        assert_eq!(
            socket.read_to_end(&mut rest).await.unwrap(),
            0,
            "the client closed the connection"
        );
    })
    .await;
}

/// An upload dropped mid-body must never finish its body, because the helm publishes once the declared length has
/// arrived: an abandoned attachment would land anyway. hyper's connection task owns the body once the request goes
/// out, so this pins that dropping the caller's future stops it there, for a file and for bytes from memory (a whole
/// in-memory body is one hyper finishes writing after the drop, which is why bytes are streamed too). The server reads
/// only the request head, so the client is blocked mid-body when the test drops it.
///
/// NOTE: That premise assumes default loopback socket buffers, far smaller than 32 MiB. On a host tuned to buffer
/// that much, the whole body fits before the drop and this test fails; it cannot pass falsely.
#[tokio::test]
async fn dropping_an_upload_mid_body_never_completes_its_body() {
    const SIZE: usize = 32 * 1024 * 1024;
    bounded(async {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("big.bin");
        std::fs::write(&file, vec![b'x'; SIZE]).unwrap();
        for source in ["file", "bytes"] {
            let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
            let transfers = spawn(endpoint(listener.local_addr().unwrap()));
            let upload = match source {
                "file" => transfers.upload("s1", file.clone(), "big.bin"),
                _ => transfers.upload_bytes("s1", vec![b'x'; SIZE], "big.bin"),
            };
            let (mut socket, _) = listener.accept().await.unwrap();
            let head = read_head(&mut socket).await;
            assert!(
                head.to_ascii_lowercase()
                    .contains(&format!("content-length: {SIZE}\r\n")),
                "the premise ({source}): the request declared the whole body: {head}"
            );

            drop(upload);
            let mut body = Vec::new();
            // A reset is as good an ending as a close; either way the body stopped short.
            let _ = socket.read_to_end(&mut body).await;
            assert!(
                body.len() < SIZE,
                "the abandoned {source} upload sent its whole body"
            );
        }
    })
    .await;
}

/// A pasted image arrives as bytes the GUI cannot write to a file of its own, so it is uploaded from memory: the same
/// route, query and credential as a file, with `Content-Length` and the body exactly the bytes.
#[tokio::test]
async fn an_upload_from_memory_sends_exactly_its_bytes() {
    bounded(async {
        let bytes: Vec<u8> = (0..UPLOAD_READ_BYTES * 2 + 3)
            .map(|i| (i % 7) as u8)
            .collect();
        let stub = Stub::start(Script::Answer(200, r#"{"path":"/att/s1/pasted-1.png"}"#)).await;
        let path = spawn(endpoint(stub.addr))
            .upload_bytes("s1", bytes.clone(), "pasted-1.png")
            .await
            .unwrap();
        assert_eq!(path, "/att/s1/pasted-1.png");
        let request = stub.request().await;
        assert!(
            request.head.starts_with(
                "POST /api/sessions/s1/attachments?filename=pasted-1.png HTTP/1.1\r\n"
            )
        );
        assert_eq!(
            request.header("authorization"),
            Some("Bearer device-secret")
        );
        assert_eq!(
            request.header("content-length"),
            Some(bytes.len().to_string().as_str())
        );
        assert!(request.body == bytes, "the body arrived changed");
    })
    .await;
}

/// A success answer bigger than any the routes send is a broken peer, and the client stops reading it at its cap
/// instead of holding it all in memory, as the UI channel caps its messages. The answer is valid JSON padded with
/// whitespace, which would decode without the cap, and the error names the cap, so a decode failure cannot pass for
/// it.
#[tokio::test]
async fn an_oversized_answer_is_refused_at_the_cap() {
    bounded(async {
        let stub = Stub::start(Script::Oversized).await;
        let error = spawn(endpoint(stub.addr))
            .stat("s1", "a.txt")
            .await
            .unwrap_err();
        let TransferError::BadReply(reason) = &error else {
            panic!("expected the cap's refusal, got {error:?}");
        };
        assert!(
            reason.contains(&ANSWER_MAX_BYTES.to_string()),
            "the refusal does not name the cap: {reason}"
        );
        stub.request().await;
    })
    .await;
}

/// A host's refusal can race the client's writes. Both at admission and partway, the client must get the exact
/// refusal and stop reading the file. Keep draining even after answering, like the helm (R-Y217D). Closing from
/// the server side could both lose the answer and stop the body even if the client never asked it to stop.
#[tokio::test]
async fn a_refused_large_upload_keeps_the_reason_and_stops_sending() {
    const SIZE: u64 = 2 * 1024 * 1024 * 1024;
    bounded(async {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("big.bin");
        // Sparse file, far larger than loopback buffers. FileBody reads one chunk at a time as hyper asks for it.
        std::fs::File::create(&file).unwrap().set_len(SIZE).unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let transfers = spawn(endpoint(listener.local_addr().unwrap()));
        for _ in 0..20 {
            for (prefix, status, message) in [
                (0, 404, "no such session on this host entry"),
                (1024 * 1024, 500, "disk full"),
            ] {
                let upload = transfers.upload("s1", file.clone(), "big.bin");
                let (mut socket, _) = listener.accept().await.unwrap();
                let head = read_head(&mut socket).await;
                assert!(
                    head.to_ascii_lowercase()
                        .contains(&format!("content-length: {SIZE}\r\n"))
                );
                socket.read_exact(&mut vec![0; prefix]).await.unwrap();
                // HTTP/1.1 keep-alive. Connection: close would let the HTTP library end the send on its own.
                let answer = format!(
                    "HTTP/1.1 {status} X\r\n\
                     Content-Length: {}\r\n\
                     x-farhelm-upload-outcome: definitely-unpublished\r\n\r\n\
                     {message}",
                    message.len(),
                );
                socket.write_all(answer.as_bytes()).await.unwrap();
                let mut rest = socket.take(SIZE / 2);
                let drain = async {
                    if let Err(error) = tokio::io::copy(&mut rest, &mut tokio::io::sink()).await {
                        assert_eq!(error.kind(), std::io::ErrorKind::ConnectionReset);
                    }
                    assert!(rest.limit() > 0, "client kept uploading after {message}");
                };
                let (answer, ()) = tokio::join!(upload, drain);
                let error = answer.unwrap_err();
                assert_eq!(error.upload_outcome(), UploadOutcome::NotPublished);
                assert_eq!(
                    error,
                    TransferError::UnpublishedUpload {
                        status,
                        message: message.into()
                    }
                );
            }
        }
    })
    .await;
}

// ---------------------------------------------------------------------------
// Configuration bundles
// ---------------------------------------------------------------------------

/// The names in `dir`, sorted, to show that a write left no temporary file behind.
fn entries(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

/// The permission bits of `path`.
fn mode(path: &Path) -> u32 {
    use std::os::unix::fs::PermissionsExt as _;
    std::fs::metadata(path).unwrap().permissions().mode() & 0o777
}

/// Give the tunnel and host counts distinct nonzero values so the inspection round trip catches a lost count.
fn inspection() -> ConfigBundleInspection {
    ConfigBundleInspection {
        bundle_sha256: "ab12".into(),
        exported_version: "1.2.3".into(),
        current_version: "1.2.4".into(),
        schema_version: 7,
        includes_credentials: true,
        counts: farhelm_proto::gui_api::config_bundle::ConfigBundleCounts {
            ssh_hosts: 2,
            ssh_host_tunnels: 3,
            ssh_hosts_with_tunnels: 1,
            launch_templates: 3,
            recipes: 1,
            custom_agents: 0,
            credentials: 4,
        },
        blockers: vec![
            farhelm_proto::gui_api::config_bundle::ConfigImportBlocker::Busy {
                what: "work on recipe web".into(),
            },
        ],
    }
}

/// Why: an export may hold credentials in the clear (R-GTD84), so the file must never be readable by anyone else, even
/// when it replaces a file that was, and must appear whole or not at all (R-BX66A).
/// The export posts both independent choices to `/api/config/export` with the device credential and
/// writes the answer's exact bytes to the destination with mode 0600, replacing an existing world-readable file and
/// leaving no temporary file in the directory.
#[tokio::test]
async fn an_export_is_written_whole_and_private() {
    bounded(async {
        use std::os::unix::fs::PermissionsExt as _;
        let dir = tempfile::tempdir().unwrap();
        let destination = dir.path().join("farhelm.tar.gz");
        std::fs::write(&destination, b"older export").unwrap();
        std::fs::set_permissions(&destination, std::fs::Permissions::from_mode(0o644)).unwrap();
        let bundle: Vec<u8> = (0..200_000).map(|i| (i % 253) as u8).collect();
        let stub = Stub::start(Script::Bytes(200, bundle.clone())).await;

        spawn(endpoint(stub.addr))
            .export_config(true, false, destination.clone())
            .await
            .unwrap();

        let request = stub.request().await;
        assert!(
            request
                .head
                .starts_with("POST /api/config/export HTTP/1.1\r\n"),
            "{}",
            request.head
        );
        assert_eq!(
            request.header("authorization"),
            Some("Bearer device-secret")
        );
        assert_eq!(
            request.body,
            br#"{"include_credentials":true,"include_ssh_host_tunnels":false}"#
        );
        assert!(
            std::fs::read(&destination).unwrap() == bundle,
            "the file arrived changed"
        );
        assert_eq!(mode(&destination), 0o600);
        assert_eq!(entries(dir.path()), ["farhelm.tar.gz"]);
    })
    .await;
}

/// Why: a partial bundle written to the user's chosen path would look like a configuration file and fail only at
/// import, or worse, replace a good export (R-BX66A).
/// Opting into tunnels alone must leave credentials out of the request. A refusal, short answer or dropped
/// connection must leave the destination's earlier contents intact and no temporary file behind. Unlike a file
/// copy relayed from the host, the export comes straight from the helm, so a short body still means Lost.
#[tokio::test]
async fn a_failed_export_leaves_the_destination_alone() {
    bounded(async {
        let dir = tempfile::tempdir().unwrap();
        let destination = dir.path().join("farhelm.tar.gz");
        std::fs::write(&destination, b"older export").unwrap();
        for script in [
            Script::Answer(500, "the configuration could not be exported"),
            Script::CutShort(vec![7; 40_000]),
            Script::Drop,
        ] {
            let refused = matches!(script, Script::Answer(..));
            let stub = Stub::start(script).await;
            let error = spawn(endpoint(stub.addr))
                .export_config(false, true, destination.clone())
                .await
                .unwrap_err();
            if refused {
                assert!(matches!(error, TransferError::Refused { .. }), "{error:?}");
            } else {
                assert!(matches!(error, TransferError::Lost(_)), "{error:?}");
            }
            assert_eq!(
                stub.request().await.body,
                br#"{"include_credentials":false,"include_ssh_host_tunnels":true}"#
            );
            assert_eq!(std::fs::read(&destination).unwrap(), b"older export");
            assert_eq!(entries(dir.path()), ["farhelm.tar.gz"]);
        }
    })
    .await;
}

/// Why: a bundle may hold credentials in the clear, so a partial file left beside the chosen name would keep them there
/// unencrypted, and the user would never know to delete it (R-BX66A). The failures in
/// `a_failed_export_leaves_the_destination_alone` all come before that file exists; here it is on disk, complete, when
/// the last step fails.
/// Specified: when a valid bundle cannot be renamed over its destination, here a folder with a file in it, the export
/// says that the file could not be saved, the folder keeps what it held, and nothing else is left beside it.
#[tokio::test]
async fn an_export_that_cannot_be_put_in_place_leaves_nothing_behind() {
    bounded(async {
        let dir = tempfile::tempdir().unwrap();
        let destination = dir.path().join("farhelm.tar.gz");
        std::fs::create_dir(&destination).unwrap();
        std::fs::write(destination.join("notes.txt"), b"mine").unwrap();

        let stub = Stub::start(Script::Bytes(200, b"a bundle".to_vec())).await;
        let error = spawn(endpoint(stub.addr))
            .export_config(false, false, destination.clone())
            .await
            .unwrap_err();
        // The words are the rename's own. A partial file that could not even be created fails as `NotSaved` too, and
        // would leave the cleanup untested.
        assert!(
            matches!(&error, TransferError::NotSaved(reason) if reason.contains("Is a directory")),
            "{error:?}"
        );
        stub.request().await;

        assert_eq!(entries(dir.path()), ["farhelm.tar.gz"]);
        assert_eq!(entries(&destination), ["notes.txt"]);
        assert_eq!(
            std::fs::read(destination.join("notes.txt")).unwrap(),
            b"mine"
        );
    })
    .await;
}

/// Both a write failure and a failed rename used to leave cleartext in a moved folder.
/// Empty the open file in both cases without changing the user's earlier export.
#[test]
fn moving_the_export_folder_leaves_only_an_empty_partial() {
    use std::io::ErrorKind;
    use std::io::Write as _;
    for (replacement, expected) in [
        ("missing", ErrorKind::NotFound),
        ("other export", ErrorKind::NotFound),
        ("link", ErrorKind::NotFound),
        ("file", ErrorKind::NotADirectory),
        ("failed write", ErrorKind::Other),
    ] {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("original");
        let moved = root.path().join("moved");
        std::fs::create_dir(&dir).unwrap();
        let destination = dir.join("bundle");
        std::fs::write(&destination, b"older").unwrap();
        let error = write_private_atomically(&destination, &ExportStaging::new(), |file| {
            file.write_all(b"first")?;
            std::fs::rename(&dir, &moved).unwrap();
            // An unrelated export at the old path must neither prevent cleanup
            // of the moved file nor be mistaken for that file.
            if replacement == "other export" {
                std::fs::create_dir(&dir).unwrap();
                std::fs::write(&destination, b"unrelated").unwrap();
            } else if replacement == "link" {
                std::fs::create_dir(&dir).unwrap();
                std::os::unix::fs::symlink(&destination, &destination).unwrap();
            } else if replacement == "file" {
                std::fs::write(&dir, b"regular file").unwrap();
            }
            file.write_all(b"second")?;
            assert_eq!(file.metadata()?.len(), 11);
            if replacement == "failed write" {
                return Err(std::io::Error::other("injected write failure"));
            }
            Ok(())
        })
        .unwrap_err();
        assert_eq!(error.kind(), expected, "{replacement}");
        let names = entries(&moved);
        assert_eq!(names.len(), 2);
        assert!(names[0].starts_with(".bundle.") && names[0].ends_with(".partial"));
        assert_eq!(
            std::fs::metadata(moved.join(&names[0])).unwrap().len(),
            0,
            "{replacement}"
        );
        assert_eq!(std::fs::read(moved.join("bundle")).unwrap(), b"older");
        if replacement == "other export" {
            assert_eq!(std::fs::read(&destination).unwrap(), b"unrelated");
        }
    }
}

/// Losing a rename reply must not turn cleanup into data loss. Model the server having
/// published the file before the client's rename reports a missing source.
#[test]
fn a_reported_rename_failure_preserves_the_published_export() {
    use std::io::Write as _;
    let dir = tempfile::tempdir().unwrap();
    let destination = dir.path().join("bundle");
    let error = write_private_atomically(&destination, &ExportStaging::new(), |file| {
        file.write_all(b"complete")?;
        let names = entries(dir.path());
        assert_eq!(names.len(), 1);
        std::fs::rename(dir.path().join(&names[0]), &destination).unwrap();
        Ok(())
    })
    .unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::NotFound);
    assert_eq!(std::fs::read(destination).unwrap(), b"complete");
}

/// When the destination cannot be inspected after rename, keep the bytes in case they
/// are the finished export. A symlink loop fails lookup even on privileged test workers.
#[test]
fn an_unknown_export_destination_prevents_truncation() {
    use std::io::Write as _;
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("original");
    let moved = root.path().join("moved");
    std::fs::create_dir(&dir).unwrap();
    let destination = dir.join("bundle");
    write_private_atomically(&destination, &ExportStaging::new(), |file| {
        file.write_all(b"complete")?;
        std::fs::rename(&dir, &moved).unwrap();
        std::os::unix::fs::symlink(&dir, &dir).unwrap();
        assert_ne!(
            std::fs::metadata(&destination).unwrap_err().kind(),
            std::io::ErrorKind::NotFound
        );
        Ok(())
    })
    .unwrap_err();
    let names = entries(&moved);
    assert_eq!(names.len(), 1);
    assert_eq!(std::fs::read(moved.join(&names[0])).unwrap(), b"complete");
}

/// Why: quitting runs no destructors, so without this a quit in the middle of an export could leave a hidden file with
/// credentials in the clear in the folder the user chose (R-BX66A).
/// Specifies: a quit cleanup that comes in the middle of an export's write removes the partial file and leaves a
/// finished export and another registry's partial file alone. The rest of the write goes nowhere: the export fails at
/// its rename, with its destination's older contents intact. A later export is refused and creates nothing.
#[test]
fn quitting_removes_a_partial_export_and_refuses_new_ones() {
    use std::io::Write as _;
    let dir = tempfile::tempdir().unwrap();
    let path = |name: &str| dir.path().join(name);
    let (registry, other) = (ExportStaging::new(), ExportStaging::new());
    let whole = |file: &mut std::fs::File| file.write_all(b"whole");
    write_private_atomically(&path("finished"), &registry, whole).unwrap();
    std::fs::write(path("interrupted"), b"older export").unwrap();
    other.create(&path("foreign")).unwrap();

    let error = write_private_atomically(&path("interrupted"), &registry, |file| {
        file.write_all(b"sec")?;
        assert_eq!(
            entries(dir.path()).len(),
            4,
            "premise: the partial file is on disk beside the other three"
        );
        registry.cleanup();
        assert_eq!(entries(dir.path()), ["finished", "foreign", "interrupted"]);
        file.write_all(b"ret")
    })
    .unwrap_err();

    assert_eq!(error.kind(), std::io::ErrorKind::NotFound, "{error}");
    assert_eq!(std::fs::read(path("interrupted")).unwrap(), b"older export");
    write_private_atomically(&path("late"), &registry, whole).unwrap_err();
    assert_eq!(entries(dir.path()), ["finished", "foreign", "interrupted"]);
}

/// Why: a full disk or a read-only folder used to read as "the file could not be read", which sent the user looking at
/// the wrong thing.
/// Specifies: an export that arrives whole but cannot be written there fails as not saved, in those words. The
/// destination's directory does not exist, which fails the same way for every user, root included.
#[tokio::test]
async fn an_export_that_cannot_be_written_says_it_was_not_saved() {
    bounded(async {
        let dir = tempfile::tempdir().unwrap();
        let stub = Stub::start(Script::Bytes(200, b"bundle".to_vec())).await;
        let error = spawn(endpoint(stub.addr))
            .export_config(false, false, dir.path().join("gone/farhelm.tar.gz"))
            .await
            .unwrap_err();
        stub.request().await;
        assert!(matches!(error, TransferError::NotSaved(_)), "{error:?}");
        assert!(
            error
                .to_string()
                .starts_with("the file could not be saved: "),
            "{error}"
        );
    })
    .await;
}

/// Why: R-039HR forbids acting on a path that is not valid UTF-8, and an export into a mangled name or an upload of a
/// file reached through one would do exactly that.
/// Specifies: export, inspection and import each refuse such a path as not sent, naming it, before any request. The
/// endpoint has no listener, and an attempted request would fail as not sent too, so it is the words that show which
/// of the two happened.
#[tokio::test]
async fn paths_that_are_not_utf8_are_refused_before_any_request() {
    bounded(async {
        use std::os::unix::ffi::OsStrExt as _;
        let dir = tempfile::tempdir().unwrap();
        let path = dir
            .path()
            .join(std::ffi::OsStr::from_bytes(b"farhelm-\xff.tar.gz"));
        // A port nothing listens on: bind, note the address, and close.
        let addr = TcpListener::bind("127.0.0.1:0")
            .await
            .unwrap()
            .local_addr()
            .unwrap();
        let transfers = spawn(endpoint(addr));
        let errors = [
            transfers
                .export_config(false, false, path.clone())
                .await
                .unwrap_err(),
            transfers
                .inspect_config_import(path.clone())
                .await
                .unwrap_err(),
            transfers
                .import_config(path.clone(), "ab12", false)
                .await
                .unwrap_err(),
        ];
        for error in errors {
            let TransferError::NotSent(message) = &error else {
                panic!("expected a refused path, got {error:?}");
            };
            assert!(message.contains("not valid UTF-8"), "{message}");
            assert!(message.contains("farhelm-\u{fffd}.tar.gz"), "{message}");
        }
        assert_eq!(entries(dir.path()), Vec::<String>::new());
    })
    .await;
}

/// Why: the helm caps bundle bodies at the shared limit; a bigger file would be sent whole only to be refused, and the
/// cap is what lets the GUI say the file is too big in those words.
/// Specifies: inspecting a file one byte over `MAX_BUNDLE_BYTES` fails as too large without connecting.
#[tokio::test]
async fn a_bundle_over_the_cap_is_refused_before_sending() {
    bounded(async {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("huge.tar.gz");
        // Sparse: no real 64 MiB is written.
        std::fs::File::create(&file)
            .unwrap()
            .set_len(MAX_BUNDLE_BYTES as u64 + 1)
            .unwrap();
        let addr = TcpListener::bind("127.0.0.1:0")
            .await
            .unwrap()
            .local_addr()
            .unwrap();
        let error = spawn(endpoint(addr))
            .inspect_config_import(file)
            .await
            .unwrap_err();
        assert_eq!(
            error,
            TransferError::TooLarge {
                max_bytes: MAX_BUNDLE_BYTES
            }
        );
    })
    .await;
}

/// Why: the import must apply only the file the user saw summarized (R-D49ES); the digest and the version consent
/// travel in the query, and the file itself as a body the helm can cap before reading.
/// Specifies: inspection posts the file's exact bytes to `/api/config/import/inspect` as `application/gzip` with its
/// `Content-Length` and decodes the inspection; import posts the same to `/api/config/import` with `expected_sha256`
/// and `allow_version_mismatch` in the query and decodes the result.
#[tokio::test]
async fn inspect_and_import_send_the_file_with_the_confirmed_digest() {
    bounded(async {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("farhelm.tar.gz");
        let bundle: Vec<u8> = (0..UPLOAD_READ_BYTES * 2 + 5).map(|i| (i % 249) as u8).collect();
        std::fs::write(&file, &bundle).unwrap();

        let expected = inspection();
        let stub = Stub::start(Script::Bytes(
            200,
            serde_json::to_vec(&expected).unwrap(),
        ))
        .await;
        let inspected = spawn(endpoint(stub.addr))
            .inspect_config_import(file.clone())
            .await
            .unwrap();
        assert_eq!(inspected, expected);
        let request = stub.request().await;
        assert!(
            request.head.starts_with("POST /api/config/import/inspect HTTP/1.1\r\n"),
            "{}",
            request.head
        );
        assert_eq!(request.header("content-type"), Some("application/gzip"));
        assert_eq!(
            request.header("content-length"),
            Some(bundle.len().to_string().as_str())
        );
        assert!(request.body == bundle, "the body arrived changed");

        for (allow, query) in [(false, "false"), (true, "true")] {
            let stub = Stub::start(Script::Answer(
                200,
                r#"{"imported":{"ssh_hosts":2,"launch_templates":3,"recipes":1,"custom_agents":0,"credentials":0},"removed_ssh_hosts":1}"#,
            ))
            .await;
            let imported = spawn(endpoint(stub.addr))
                .import_config(file.clone(), "ab12", allow)
                .await
                .unwrap();
            assert_eq!(imported.removed_ssh_hosts, 1);
            assert_eq!(imported.imported.launch_templates, 3);
            let request = stub.request().await;
            let target = format!(
                "POST /api/config/import?expected_sha256=ab12&allow_version_mismatch={query} HTTP/1.1\r\n"
            );
            assert!(request.head.starts_with(&target), "{}", request.head);
            assert_eq!(request.header("authorization"), Some("Bearer device-secret"));
            assert!(request.body == bundle, "the body arrived changed");
        }
    })
    .await;
}
