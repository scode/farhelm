//! Real local process and socket lifetimes, with a stand-in for the SSH client.

use super::*;
use std::os::unix::process::ExitStatusExt as _;
use tokio::io::AsyncWriteExt as _;
use tokio::time::timeout;

const TEST_WAIT: Duration = Duration::from_secs(5);

async fn split_question(stream: &mut UnixStream) {
    stream.write_u8(0).await.unwrap();
    stream.write_u16(5).await.unwrap();
    stream.write_all(b"Code:").await.unwrap();
}

/// Cancel must kill SSH while its helper still waits for an answer. An EOF first can become an empty 2FA reply.
#[farhelm_testtrace::test]
async fn cancellation_kills_the_owned_process_and_revokes_the_question() {
    let dir = tempfile::Builder::new()
        .prefix("fh-askpass-")
        .tempdir_in("/tmp")
        .unwrap();
    let path = dir.path().join("ask");
    let listener = UnixListener::bind(&path).unwrap();
    let mut child = Command::new("cat")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .process_group(0)
        .kill_on_drop(true)
        .spawn()
        .unwrap();
    let _keep_pipe_open = child.stdin.take().unwrap();
    assert!(
        child.try_wait().unwrap().is_none(),
        "the counterpart must be alive when the prompt is installed"
    );
    let mut process = InteractiveChild::new(child);
    let questions = Questions::default();
    let events = Arc::new(crate::feed::FleetEvents::new());
    let mut changed = events.subscribe();
    questions.publish_to(events);

    timeout(TEST_WAIT, async {
        let ((), ()) = tokio::join!(
            async {
                let result = process
                    .run(
                        listener,
                        &questions,
                        &Attempt::for_sessions(17, true),
                        Instant::now() + TEST_WAIT,
                        &mut |_| {},
                    )
                    .await;
                assert!(result.unwrap_err().is::<SignInNeeded>());
                assert_eq!(
                    process.cancel().await.unwrap().signal(),
                    Some(libc::SIGKILL)
                );
                assert!(
                    process.helper.is_some(),
                    "the helper socket must stay open through reaping"
                );
                drop(process);
            },
            async {
                // A touch can finish while its notice helper writes the frame. The live client can still ask a
                // subsequent question.
                let mut notice = UnixStream::connect(&path).await.unwrap();
                notice.write_u8(1).await.unwrap();
                drop(notice);
                let mut helper = UnixStream::connect(&path).await.unwrap();
                split_question(&mut helper).await;
                changed.changed().await.unwrap();
                let shown = questions.list();
                assert_eq!(shown.len(), 1);
                assert_eq!(shown[0].prompt, "Code:");
                assert!(
                    shown[0].startup,
                    "the first-dial origin travels with the question"
                );
                assert_eq!(
                    questions.reply(&shown[0].id, Answer::Cancel),
                    axum::http::StatusCode::NO_CONTENT
                );
                assert_eq!(
                    helper.read_u8().await.unwrap_err().kind(),
                    std::io::ErrorKind::UnexpectedEof
                );
                assert!(questions.list().is_empty());
            },
        );
    })
    .await
    .expect(
        "the owned sign-in should end on cancellation without waiting for the authentication timer",
    );
}

/// A silent SSH peer reaches the ordinary dial deadline. A local kill must not masquerade as SSH's exit status
/// or put the host in the state that requires the user to sign in again.
#[farhelm_testtrace::test]
async fn a_silent_peer_expires_without_a_sign_in_question() {
    let dir = tempfile::tempdir_in("/tmp").unwrap();
    let listener = UnixListener::bind(dir.path().join("ask")).unwrap();
    let mut child = Command::new("cat")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .process_group(0)
        .kill_on_drop(true)
        .spawn()
        .unwrap();
    let _keep_pipe_open = child.stdin.take().unwrap();
    assert!(
        child.try_wait().unwrap().is_none(),
        "premise: the child is live"
    );
    let mut process = InteractiveChild::new(child);
    let questions = Questions::default();
    let error = process
        .run(
            listener,
            &questions,
            &Attempt::for_sessions(17, false),
            Instant::now(),
            &mut |_| panic!("the silent peer should never publish a question"),
        )
        .await
        .expect_err("the unanswered dial reached its deadline");
    let failure = error
        .downcast_ref::<BeforeQuestion>()
        .expect("ordinary dial failure");
    assert!(failure.timed_out);
    assert!(failure.snapshot.exit.is_none());
    assert!(questions.list().is_empty());
    assert_eq!(
        process.cancel().await.unwrap().signal(),
        Some(libc::SIGKILL)
    );
}

/// Exercise the real inspection, interactive process and final socket check.
/// The stand-in speaks the same askpass framing as the setup tests, so a
/// synthetic echo must have made the round trip through the helper socket.
async fn sign_in_fixture(mode: &str, attempt: Attempt) -> anyhow::Result<()> {
    let dir = tempfile::tempdir_in("/tmp").unwrap();
    let program = dir.path().join("ssh");
    std::fs::write(
        &program,
        r#"#!/usr/bin/env python3
import os
from pathlib import Path
import socket
import struct
import sys

root = Path(__file__).parent
mode = (root / "mode").read_text()
if "-O" in sys.argv:
    if not (root / "ran").exists():
        print("expected absence", file=sys.stderr)
        sys.exit(255)
    if mode == "recovered":
        sys.exit(0)
    print("final socket failure", file=sys.stderr)
    sys.exit(255)
if "-G" in sys.argv:
    if mode == "bad-config":
        print("private-config")
        print("x" * 262144, file=sys.stderr)
        print("bad\x1bkeyword", file=sys.stderr)
        sys.exit(23)
    if mode == "config":
        print("proxycommand private-config")
    elif mode == "wrapper":
        print("Port 22 is blocked by policy")
        print("Port 2222")
        print("unfamiliar configuration error")
    elif mode == "capitalized":
        print("Host key verification failed.")
        print("ProxyCommand=proxy --token private-config")
        print("host private-config")
        print("user private-config")
        print("SetEnv TOKEN=private-config")
        print("User authentication failed.")
    elif mode == "mixed":
        print("unexpected wrapper message")
        print("user private-config")
        print("futuredirective private-config")
        print("proxycommand private-config")
        print("unfamiliar configuration error")
    else:
        print(f"controlpath {root}/master")
    sys.exit(0)

assert sys.argv[-1] == "true" and "BatchMode=no" in sys.argv
(root / "ran").touch()
if mode == "early":
    print("before the question", file=sys.stderr)
    sys.exit(255)
if mode == "early-exit":
    print("x" * 200, file=sys.stderr)
    print("wrapper output")
    sys.exit(75)
with socket.socket(socket.AF_UNIX) as connection:
    connection.connect(os.environ["FARHELM_SSH_ASKPASS_SOCKET"])
    connection.sendall(struct.pack("!BH", 0, 5) + b"Code:")
    with connection.makefile("rb") as response:
        size = struct.unpack("!H", response.read(2))[0]
        answer = response.read(size)
        assert answer == b"fixture-code"
if mode == "silent":
    sys.exit(255)
if mode == "echo":
    print(answer.decode(), file=sys.stderr)
if mode == "lost-client":
    Path(__file__).unlink()
print("unrelated\x1berror", file=sys.stderr)
print("wrapper output")
sys.exit(0 if mode == "missing" else 75)
"#,
    )
    .unwrap();
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o700)).unwrap();
    std::fs::write(dir.path().join("mode"), mode).unwrap();
    let questions = Arc::new(Questions::default());
    let events = Arc::new(crate::feed::FleetEvents::new());
    let mut changed = events.subscribe();
    questions.publish_to(events);
    let relay = SignIn::new(
        dir.path().into(),
        "/bin/true".into(),
        Arc::clone(&questions),
    );
    let mut on_question = |_: bool| {};
    let run = relay.establish(
        &program,
        "fixture.invalid",
        SignInAccess::Resolve(ssh::SshAccessKind::UserConfig),
        &attempt,
        TEST_WAIT,
        &mut on_question,
    );
    tokio::pin!(run);
    if !matches!(
        mode,
        "early" | "early-exit" | "config" | "bad-config" | "wrapper" | "mixed" | "capitalized"
    ) {
        tokio::select! {
            result = &mut run => panic!("SSH ended before asking: {result:?}"),
            ready = timeout(TEST_WAIT * 2, changed.changed()) => ready.unwrap().unwrap(),
        }
        let shown = questions.list();
        assert_eq!(shown.len(), 1);
        assert_eq!(shown[0].prompt, "Code:");
        if mode == "expire" {
            // Advance only while the stand-in is blocked waiting for
            // us. Process launch and teardown use the real clock.
            tokio::time::pause();
            tokio::time::advance(QUESTION_LIFETIME + Duration::from_secs(1)).await;
            tokio::time::resume();
        } else {
            let answer = if mode == "cancel" {
                Answer::Cancel
            } else {
                Answer::Send("fixture-code".into())
            };
            assert_eq!(
                questions.reply(&shown[0].id, answer),
                axum::http::StatusCode::NO_CONTENT
            );
        }
    }
    timeout(TEST_WAIT * 2, run)
        .await
        .expect("SSH fixture and question must finish")
}

/// A local diagnostic can include an echo from SSH. The ordinary error must
/// stay safe to report for both kinds of shared connection.
#[farhelm_testtrace::test(flavor = "current_thread")]
async fn only_local_sign_in_diagnostics_keep_an_ssh_echo() {
    for mode in [
        "echo",
        "unrelated",
        "silent",
        "cancel",
        "expire",
        "missing",
        "lost-client",
    ] {
        let error = sign_in_fixture(mode, Attempt::for_sessions(17, false))
            .await
            .unwrap_err();
        assert!(error.is::<SignInNeeded>());
        let detail = error.downcast_ref::<CommandFailure>().unwrap().detail();
        let view = error
            .downcast_ref::<CommandFailure>()
            .unwrap()
            .clone()
            .into_sign_in_view();
        let card = view.sign_in.unwrap();
        assert!(detail.contains("fixture.invalid"));
        assert!(!card.contains("fixture.invalid"));
        assert!(!card.contains("Command:"));
        assert_eq!(card.contains("fixture-code"), mode == "echo");
        assert!(detail.contains("SSH sign-in"));
        assert!(!detail.contains("expected absence"));
        assert_eq!(detail.contains("fixture-code"), mode == "echo");
        for public in [
            format!("{error:#}"),
            format!("{error:?}"),
            format!("{error:#?}"),
        ] {
            assert!(!public.contains("fixture-code"));
            assert!(!public.contains("unrelated"));
            assert!(!public.contains("wrapper output"));
        }
        match mode {
            "cancel" => assert!(detail.contains("cancelled")),
            "expire" => assert!(detail.contains("question expired")),
            "silent" => assert!(detail.contains("Exit status: 255")),
            "lost-client" => {
                // Losing the executable before the final check must not
                // erase the earlier child's result or lift the freeze.
                assert!(detail.contains("Exit status: 75"));
                assert!(detail.contains("unrelated"));
                assert!(detail.contains("Checking the shared SSH connection"));
                assert!(detail.contains("-O"));
            }
            "missing" => {
                assert!(detail.contains("Exit status: 0"));
                assert!(detail.contains("final socket failure"));
                assert!(detail.contains("Exit status: 255"));
            }
            _ => {
                assert!(detail.contains("Exit status: 75"));
                assert!(detail.contains("unrelated"));
                assert!(!detail.contains('\x1b'));
                assert!(detail.contains("wrapper output"));
                assert!(!detail.contains("final socket failure"));
            }
        }
    }
    let setup = sign_in_fixture(
        "echo",
        Attempt::for_host(17, SharedConnection::Provisioning),
    )
    .await
    .unwrap_err();
    assert!(setup.is::<SignInNeeded>());
    assert!(
        setup
            .downcast_ref::<CommandFailure>()
            .unwrap()
            .detail()
            .contains("fixture-code")
    );
    assert!(!format!("{setup:#?}").contains("fixture-code"));
    assert!(!setup.is::<BeforeQuestion>());
}

/// A failed socket check must explain why verification couldn't run.
/// Losing the SSH executable after a prompt must still keep the original
/// command's exit and stderr private outside the GUI.
#[farhelm_testtrace::test]
async fn setup_keeps_a_failed_final_check_alongside_the_ssh_exit() {
    let error = sign_in_fixture("lost-client", Attempt::for_draft())
        .await
        .unwrap_err();
    assert!(error.is::<SignInNeeded>());
    let card = error
        .downcast_ref::<CommandFailure>()
        .unwrap()
        .clone()
        .into_sign_in_view()
        .sign_in
        .unwrap();
    assert!(card.contains("Exit status: 75"));
    assert!(card.contains("unrelated"));
    assert!(card.contains("Checking the shared SSH connection"));
    assert!(card.contains("SSH started: no"));
    assert!(card.contains(&std::io::Error::from_raw_os_error(libc::ENOENT).to_string()));
    assert!(!format!("{error:#}").contains("unrelated"));
}

/// An authenticated master wins even when the remote refuses the throwaway
/// command. A failure before asking still uses the ordinary retry ladder.
#[farhelm_testtrace::test]
async fn a_live_master_supersedes_a_failed_ssh_command() {
    sign_in_fixture("recovered", Attempt::for_sessions(17, false))
        .await
        .unwrap();
    let error = sign_in_fixture("early", Attempt::for_sessions(17, false))
        .await
        .unwrap_err();
    assert!(error.is::<BeforeQuestion>());
    assert!(!error.is::<SignInNeeded>());
    let detail = error.downcast_ref::<CommandFailure>().unwrap().detail();
    assert!(detail.contains("before the question"));
    assert!(detail.contains("Exit status: 255"));
}

/// The manager prints the entire public error chain. Command evidence
/// must neither duplicate its message nor attribute a cut to the wrong pipe.
#[farhelm_testtrace::test]
async fn an_early_exit_keeps_one_public_error_and_marks_the_cut_stream() {
    let error = sign_in_fixture("early-exit", Attempt::for_sessions(17, false))
        .await
        .unwrap_err();
    let status = ExitStatus::from_raw(75 << 8);
    assert_eq!(
        format!("{error:#}"),
        format!("the SSH sign-in command exited with {status}")
    );
    let detail = error.downcast_ref::<CommandFailure>().unwrap().detail();
    assert!(detail.contains("wrapper output"));
    assert!(detail.contains("stderr [truncated]"));
}

/// An unsuccessful config lookup can include wrapper prose or a partial
/// configuration. A missing control path never makes the latter safe to copy,
/// and lowercase wrapper text on either side of the dump is still evidence.
#[farhelm_testtrace::test]
async fn configuration_is_not_an_ssh_error_excerpt() {
    let setup = sign_in_fixture(
        "config",
        Attempt::for_host(17, SharedConnection::Provisioning),
    )
    .await
    .unwrap_err();
    assert!(
        !setup
            .downcast_ref::<CommandFailure>()
            .unwrap()
            .detail()
            .contains("private-config")
    );
    assert_eq!(format!("{setup:#}"), "SSH did not report a shared socket");
    // More than a pipeful on stderr before stdout closes exercises
    // concurrent drainage. Even unrecognized stdout stays private here.
    let failure = sign_in_fixture("bad-config", Attempt::for_draft())
        .await
        .unwrap_err();
    let diagnostic = failure.downcast_ref::<CommandFailure>().unwrap().detail();
    assert!(diagnostic.contains("Exit status: 23"));
    assert!(diagnostic.contains("keyword"));
    assert!(diagnostic.contains("stderr [truncated]"));
    assert!(!diagnostic.contains('\x1b'));
    assert!(!diagnostic.contains("private-config"));
    assert!(!format!("{failure:#}").contains("keyword"));
    for mode in ["config", "wrapper", "mixed", "capitalized"] {
        let error = sign_in_fixture(mode, Attempt::for_sessions(17, false))
            .await
            .unwrap_err();
        let detail = error.downcast_ref::<CommandFailure>().unwrap().detail();
        assert!(detail.contains("-G"));
        assert!(detail.contains("Exit status: 0"));
        assert!(!detail.contains("private-config"));
        assert!(!detail.contains("Port 2222"));
        assert_eq!(
            detail.contains("Port 22 is blocked by policy"),
            mode == "wrapper"
        );
        assert_eq!(
            detail.contains("unfamiliar configuration error"),
            matches!(mode, "wrapper" | "mixed")
        );
        assert_eq!(
            detail.contains("Host key verification failed."),
            mode == "capitalized"
        );
        assert_eq!(
            detail.contains("User authentication failed."),
            mode == "capitalized"
        );
        assert_eq!(
            detail.contains("unexpected wrapper message"),
            mode == "mixed"
        );
    }
}
