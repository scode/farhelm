//! Real local process and socket lifetimes, with a stand-in for the SSH client.

use super::*;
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
    let mut process = InteractiveChild::new(child, false);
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
                        TEST_WAIT,
                        &mut |_| {},
                    )
                    .await;
                assert!(result.unwrap_err().is::<CancelRequested>());
                let cleanup = process.cancel().await;
                assert!(cleanup.group_signalled);
                assert_eq!(cleanup.status.unwrap().signal(), Some(libc::SIGKILL));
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

/// A silent SSH peer reaches the ordinary dial deadline. Keep Tailscale's
/// offline report, but neither count our kill as SSH's exit nor freeze retries.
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
    let mut process = InteractiveChild::new(child, true);
    let questions = Questions::default();
    let error = process
        .run(
            listener,
            &questions,
            &Attempt::for_sessions(17, false),
            Instant::now(),
            TEST_WAIT,
            &mut |_| panic!("the silent peer should never publish a question"),
        )
        .await
        .expect_err("the unanswered dial reached its deadline");
    let failure = error
        .downcast_ref::<BeforeQuestion>()
        .expect("ordinary dial failure");
    assert!(failure.timed_out);
    assert!(failure.tailscale_offline);
    assert!(failure.snapshot.exit.is_none());
    assert!(questions.list().is_empty());
    let cleanup = process.cancel().await;
    assert!(cleanup.group_signalled);
    assert_eq!(cleanup.status.unwrap().signal(), Some(libc::SIGKILL));
}

/// A sign-in relay with a stand-in for the SSH client, for the real inspection, interactive process and final socket
/// check. The stand-in speaks the same askpass framing as the setup tests, so a synthetic echo must have made the round
/// trip through the helper socket. `mode` picks what it does.
struct StandIn {
    dir: tempfile::TempDir,
    questions: Arc<Questions>,
    changed: tokio::sync::watch::Receiver<u64>,
    relay: SignIn,
}

impl StandIn {
    fn new(mode: &str) -> Self {
        let dir = tempfile::tempdir_in("/tmp").unwrap();
        let program = dir.path().join("ssh");
        std::fs::write(&program, STAND_IN).unwrap();
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o700)).unwrap();
        std::fs::write(dir.path().join("mode"), mode).unwrap();
        let questions = Arc::new(Questions::default());
        let events = Arc::new(crate::feed::FleetEvents::new());
        let changed = events.subscribe();
        questions.publish_to(events);
        let relay = SignIn::new(
            dir.path().into(),
            "/bin/true".into(),
            Arc::clone(&questions),
        );
        Self {
            dir,
            questions,
            changed,
            relay,
        }
    }

    async fn establish(
        &self,
        attempt: &Attempt,
        connect_timeout: Duration,
        on_question: &mut (dyn FnMut(bool) + Send),
    ) -> anyhow::Result<()> {
        self.relay
            .establish(
                &self.dir.path().join("ssh"),
                "fixture.invalid",
                SignInAccess::Resolve(ssh::SshAccessKind::UserConfig),
                attempt,
                connect_timeout,
                on_question,
            )
            .await
    }

    /// Answer the one open question the way the user would.
    fn reply(&self, answer: Answer) {
        let shown = self.questions.list();
        assert_eq!(shown.len(), 1);
        assert_eq!(
            self.questions.reply(&shown[0].id, answer),
            axum::http::StatusCode::NO_CONTENT
        );
    }

    /// Let a stand-in that waits (`late` after its answer, the `check` modes after their link) go on.
    fn finish(&self) {
        std::fs::write(self.dir.path().join("finish"), "").unwrap();
    }

    /// Have a stand-in that waits in a `check` mode print more.
    fn print(&self, words: &str) {
        // Written whole under another name first, so the stand-in never reads a part of it.
        let ready = self.dir.path().join("more-next");
        std::fs::write(&ready, words).unwrap();
        std::fs::rename(ready, self.dir.path().join("more")).unwrap();
    }

    /// Drive the sign-in until exactly one question is open and it fits.
    async fn until_shown(
        &self,
        mut run: std::pin::Pin<&mut impl Future<Output = anyhow::Result<()>>>,
        fits: impl Fn(&SshQuestion) -> bool,
    ) -> SshQuestion {
        let mut changed = self.changed.clone();
        timeout(TEST_WAIT * 2, async {
            loop {
                if let [question] = &self.questions.list()[..]
                    && fits(question)
                {
                    return question.clone();
                }
                tokio::select! {
                    result = run.as_mut() => panic!("SSH ended early: {result:?}"),
                    ready = changed.changed() => ready.unwrap(),
                }
            }
        })
        .await
        .expect("the expected question should open")
    }
}

const STAND_IN: &str = r##"#!/usr/bin/env python3
import os
from pathlib import Path
import socket
import struct
import sys
import time

root = Path(__file__).parent
mode = (root / "mode").read_text()
if "-O" in sys.argv:
    # As with the real client, there is no connection to reuse before the login is through.
    if not (root / ("finish" if mode in ("late", "check", "check-code") else "ran")).exists():
        print("expected absence", file=sys.stderr)
        sys.exit(255)
    if mode in ("recovered", "late", "check", "check-code", "repeat-success"):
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
if mode.startswith("check"):
    print("# Tailscale SSH requires an additional check.", file=sys.stderr)
    print("# To authenticate, visit: https://login.tailscale.com/a/fixture1", file=sys.stderr)
    for _ in range(6000):
        if (root / "finish").exists():
            break
        more = root / "more"
        if more.exists():
            print(more.read_text(), file=sys.stderr)
            more.unlink()
        time.sleep(0.01)
    else:
        sys.exit("the test never let the login finish")
    if mode == "check":
        sys.exit(0)
    if mode == "check-refused":
        print("Permission denied (publickey).", file=sys.stderr)
        sys.exit(255)
if mode == "early-exit":
    print("x" * 200, file=sys.stderr)
    print("wrapper output")
    sys.exit(75)

def ask(prompt, expected=b"fixture-code"):
    """Each hop opens a fresh helper socket, even when the prompts match."""
    with socket.socket(socket.AF_UNIX) as connection:
        connection.connect(os.environ["FARHELM_SSH_ASKPASS_SOCKET"])
        connection.sendall(struct.pack("!BH", int(mode == "notice"), len(prompt)) + prompt)
        with connection.makefile("rb") as response:
            size = struct.unpack("!H", response.read(2))[0]
            answer = response.read(size)
            assert answer == expected
            return answer

if mode.startswith("repeat-"):
    for hop in range(2):
        ask(b"Enter passphrase for key 'shared': ")
    if mode == "repeat-success":
        sys.exit(0)
    if mode == "repeat-drop":
        print("Permission denied, please try again.", file=sys.stderr)
        print("Connection reset by peer", file=sys.stderr)
        sys.exit(255)
    if mode == "repeat-jump":
        print("guest@jump.invalid: Permission denied (publickey,password).", file=sys.stderr)
        print("Connection closed by UNKNOWN port 65535", file=sys.stderr)
        sys.exit(255)
elif mode == "host-key":
    ask(b"The authenticity of host 'password' can't be established.\n"
        b"Are you sure you want to continue connecting (yes/no/[fingerprint])?", b"no")
elif mode == "password":
    ask(b"guest@fixture.invalid's password: ")
else:
    answer = ask(b"Code:")
if mode in ("repeat-refused", "host-key", "password", "code-refused", "wrong-exit"):
    print("guest@fixture.invalid: Permission denied (publickey,password).", file=sys.stderr)
    sys.exit(75 if mode == "wrong-exit" else 255)
if mode == "late":
    # This process has a group of its own, so nothing ends it when the test process is killed.
    for _ in range(6000):
        if (root / "finish").exists():
            sys.exit(0)
        time.sleep(0.01)
    sys.exit("the test never let the login finish")
if mode == "check-code":
    sys.exit(0)
if mode == "silent":
    sys.exit(255)
if mode == "echo":
    print(answer.decode(), file=sys.stderr)
if mode == "lost-client":
    Path(__file__).unlink()
print("unrelated\x1berror", file=sys.stderr)
print("wrapper output")
sys.exit(0 if mode == "missing" else 75)
"##;

/// A jump and a target can use the same encrypted key. Both prompts need
/// fresh ids even when both answers work. Until SSH finishes there's no
/// way to tell that case from a refusal, a drop or an abandoned question.
#[farhelm_testtrace::test(flavor = "current_thread")]
async fn repeating_a_passphrase_does_not_decide_the_sign_in_outcome() {
    for (mode, expected) in [
        ("repeat-success", None),
        ("repeat-drop", None),
        ("repeat-jump", Some(SignInOutcome::Rejected)),
        ("repeat-refused", Some(SignInOutcome::Rejected)),
        ("repeat-cancel", Some(SignInOutcome::Cancelled)),
        ("repeat-expire", Some(SignInOutcome::Expired)),
    ] {
        let stand_in = StandIn::new(mode);
        let attempt = Attempt::for_sessions(17, false);
        let mut on_question = |_: bool| {};
        let run = stand_in.establish(&attempt, TEST_WAIT, &mut on_question);
        tokio::pin!(run);
        let first = stand_in.until_shown(run.as_mut(), |_| true).await;
        assert!(first.first_prompt && !first.repeated_prompt);
        stand_in.reply(Answer::Send("fixture-code".into()));
        let second = stand_in
            .until_shown(run.as_mut(), |q| q.id != first.id)
            .await;
        assert_eq!(second.prompt, first.prompt);
        assert_eq!(second.attempt, first.attempt);
        assert!(!second.first_prompt && second.repeated_prompt);
        match mode {
            "repeat-cancel" => stand_in.reply(Answer::Cancel),
            "repeat-expire" => {
                // The child is blocked on the second answer. Only the
                // question deadline needs to run on simulated time.
                tokio::time::pause();
                tokio::time::advance(QUESTION_LIFETIME + Duration::from_secs(1)).await;
                tokio::time::resume();
            }
            _ => stand_in.reply(Answer::Send("fixture-code".into())),
        }
        let result = timeout(TEST_WAIT * 2, run).await.unwrap();
        if mode == "repeat-success" {
            result.unwrap();
            continue;
        }
        let error = result.unwrap_err();
        assert!(error.is::<SignInNeeded>());
        let view = error
            .downcast_ref::<CommandFailure>()
            .unwrap()
            .clone()
            .into_sign_in_view();
        assert_eq!(view.sign_in_outcome, expected, "{mode}");
        if mode == "repeat-drop" {
            assert!(view.detail.contains("Connection reset by peer"));
        }
    }
}

/// File permissions and host-key failures have different remedies from
/// a refused login, though all three can end with the same SSH status.
#[farhelm_testtrace::test]
fn only_authentication_diagnostics_explain_a_sign_in_refusal() {
    for (line, refused) in [
        ("Load key: Permission denied (os error 13)", false),
        ("Host key verification failed.", false),
        ("Connection closed by remote host", false),
        (
            "Permission denied (publickey,keyboard-interactive).\r\n",
            true,
        ),
        ("User authentication failed.", true),
        (
            "Received disconnect from UNKNOWN port 65535:2: Too many authentication failures\r\nDisconnected from UNKNOWN port 65535\r\n",
            true,
        ),
    ] {
        let output = SshObservation::new();
        output.observe_chunk(line.as_bytes());
        assert_eq!(
            authentication_refused(&output.snapshot(), u64::MAX),
            refused,
            "{line}"
        );
    }
}

/// An earlier error can survive alongside a later transport failure or
/// be repeated verbatim. Only a fresh line can explain the answer. Copy
/// must keep the same diagnostic regardless of where the answer fell.
#[farhelm_testtrace::test]
fn only_new_lines_can_explain_the_last_answer() {
    for (earlier, later, refused) in [
        (
            "Authentication failed.\n",
            "Connection reset by peer\n",
            false,
        ),
        (
            "Too many authentication failures",
            "Connection reset by peer\n",
            false,
        ),
        ("Authentication failed.\n", "Authentication failed.\n", true),
        ("banner", "\nAuthentication failed.", true),
    ] {
        let output = SignInOutput {
            stderr: SshObservation::new(),
            lines: Default::default(),
            stdout: SshObservation::new(),
            links: watch::channel(None).1,
            drain: None,
        };
        let mut lines = output.lines.lock().unwrap();
        lines.observe(&output.stderr, earlier.as_bytes());
        let before = lines.position();
        lines.observe(&output.stderr, later.as_bytes());
        drop(lines);
        assert_eq!(
            output.refused_since(before),
            refused,
            "{earlier:?} {later:?}"
        );
        assert_eq!(
            output.stderr.snapshot().diagnostic_stderr().0,
            format!("{earlier}{later}").trim_end().as_bytes()
        );
    }
}

/// Neither a denial alone nor a sent answer alone warrants a retry
/// warning. In particular, saying no to a host key sends an answer too.
#[farhelm_testtrace::test]
async fn a_refusal_needs_an_authentication_answer_and_an_ssh_failure() {
    for (mode, expected) in [
        ("host-key", None),
        ("password", Some(SignInOutcome::Rejected)),
        ("code-refused", Some(SignInOutcome::Rejected)),
        ("wrong-exit", None),
        ("silent", None),
    ] {
        let stand_in = StandIn::new(mode);
        let attempt = Attempt::for_sessions(17, false);
        let mut on_question = |_: bool| {};
        let run = stand_in.establish(&attempt, TEST_WAIT, &mut on_question);
        tokio::pin!(run);
        let shown = stand_in.until_shown(run.as_mut(), |_| true).await;
        assert!(shown.first_prompt && !shown.repeated_prompt);
        let answer = if mode == "host-key" {
            "no"
        } else {
            "fixture-code"
        };
        stand_in.reply(Answer::Send(answer.into()));
        let error = timeout(TEST_WAIT * 2, run).await.unwrap().unwrap_err();
        assert!(error.is::<SignInNeeded>());
        let view = error
            .downcast_ref::<CommandFailure>()
            .unwrap()
            .clone()
            .into_sign_in_view();
        assert_eq!(view.detail.contains("Permission denied"), mode != "silent");
        assert_eq!(view.sign_in_outcome, expected, "{mode}");
    }
}

/// One whole sign-in with the user's part played by `mode`. In the timeout case check the same flag the UI
/// channel sees, since a correct error on the host alone would still leave typing unprotected in the window.
async fn sign_in_fixture(mode: &str, attempt: Attempt) -> anyhow::Result<()> {
    let stand_in = StandIn::new(mode);
    let mut changed = stand_in.changed.clone();
    let questions = Arc::clone(&stand_in.questions);
    let mut on_question = |_: bool| {};
    let run = stand_in.establish(&attempt, TEST_WAIT, &mut on_question);
    tokio::pin!(run);
    let mut expiry = None;
    if !matches!(
        mode,
        "early" | "early-exit" | "config" | "bad-config" | "wrapper" | "mixed" | "capitalized"
    ) {
        tokio::select! {
            result = &mut run => panic!("SSH ended before asking: {result:?}"),
            ready = timeout(TEST_WAIT * 2, changed.changed()) => ready.unwrap().unwrap(),
        }
        let (shown, flags) = questions.snapshot();
        assert_eq!(shown.len(), 1);
        assert_eq!(shown[0].prompt, "Code:");
        if mode == "expire" {
            expiry = Some((shown[0].id.clone(), flags));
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
    let result = timeout(TEST_WAIT * 2, run)
        .await
        .expect("SSH fixture and question must finish");
    if let Some((id, mut flags)) = expiry {
        assert!(questions.list().is_empty());
        assert_eq!(flags.take_expired(std::slice::from_ref(&id)), [id]);
    }
    result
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

    // SSH can also exit 0 without leaving a connection. Then its own words, on either stream, and the check's result
    // are all the user has to go by, for setup as for sessions (R-9242Z).
    let error = sign_in_fixture("missing", Attempt::for_draft())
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
    assert!(card.contains("Exit status: 0"));
    assert!(card.contains("wrapper output"));
    assert!(card.contains("final socket failure"));
    assert!(card.contains("Exit status: 255"));
    let public = format!("{error:#}");
    assert!(!public.contains("wrapper output"));
    assert!(!public.contains("final socket failure"));
}

/// The two minutes belong to the user. Without time of its own, SSH would be stopped seconds after an answer given in
/// time, and the host would wait for another sign-in as though nobody had answered (R-CGPVE).
///
/// The connection timeouts are those of sessions and of setup. The clock jumps past the question's end only while the
/// stand-in waits for this test, so starting and ending processes keeps real time.
#[farhelm_testtrace::test(flavor = "current_thread")]
async fn a_late_answer_leaves_ssh_its_ordinary_time() {
    const LEFT: Duration = Duration::from_secs(5);
    for (attempt, connect_timeout) in [
        (Attempt::for_sessions(17, false), Duration::from_secs(20)),
        (Attempt::for_draft(), Duration::from_secs(15)),
    ] {
        let stand_in = StandIn::new("late");
        let (asking, mut asked) = tokio::sync::watch::channel(false);
        let mut on_question = |open: bool| {
            asking.send_replace(open);
        };
        let run = stand_in.establish(&attempt, connect_timeout, &mut on_question);
        tokio::pin!(run);
        tokio::select! {
            result = &mut run => panic!("SSH ended before asking: {result:?}"),
            ready = timeout(TEST_WAIT * 2, asked.wait_for(|open| *open)) => { ready.unwrap().unwrap(); }
        }
        tokio::time::pause();
        tokio::time::advance(QUESTION_LIFETIME - LEFT).await;
        tokio::time::resume();
        stand_in.reply(Answer::Send("fixture-code".into()));
        tokio::select! {
            result = &mut run => panic!("SSH ended before its answer was delivered: {result:?}"),
            ready = timeout(TEST_WAIT, asked.wait_for(|open| !open)) => { ready.unwrap().unwrap(); }
        }
        tokio::time::pause();
        tokio::time::advance(LEFT + Duration::from_secs(1)).await;
        tokio::time::resume();
        // One poll is enough for a passed deadline to end the attempt, before the stand-in can hide it by finishing.
        tokio::select! {
            biased;
            result = &mut run => panic!("SSH was stopped with the question's deadline: {result:?}"),
            () = std::future::ready(()) => {}
        }
        stand_in.finish();
        timeout(TEST_WAIT * 2, run)
            .await
            .expect("the stand-in was told to finish")
            .expect("SSH had its ordinary time after the answer");
    }
}

/// Two spellings of one machine share a socket, so the second sign-in waits for the first and can give up while the
/// first still has a question open. It must say what to do about that. It must not claim that a question is open,
/// because the first can also still be finishing after its answer (R-TEF1W, R-0GZCQ).
#[farhelm_testtrace::test(flavor = "current_thread")]
async fn a_second_sign_in_says_the_first_has_not_finished() {
    let stand_in = StandIn::new("late");
    // Both sign in for setup: sessions and setup have separate sockets, so those two never wait for each other.
    let (first, second) = (
        Attempt::for_host(17, SharedConnection::Provisioning),
        Attempt::for_draft(),
    );
    let (asking, mut asked) = tokio::sync::watch::channel(false);
    let mut on_question = |open: bool| {
        asking.send_replace(open);
    };
    let run = stand_in.establish(&first, QUESTION_LIFETIME, &mut on_question);
    tokio::pin!(run);
    tokio::select! {
        result = &mut run => panic!("SSH ended before asking: {result:?}"),
        ready = timeout(TEST_WAIT * 2, asked.wait_for(|open| *open)) => { ready.unwrap().unwrap(); }
    }
    for answered in [false, true] {
        if answered {
            stand_in.reply(Answer::Send("fixture-code".into()));
            tokio::select! {
                result = &mut run => panic!("SSH ended before its answer was delivered: {result:?}"),
                ready = timeout(TEST_WAIT, asked.wait_for(|open| !open)) => { ready.unwrap().unwrap(); }
            }
        }
        let mut on_second = |_: bool| panic!("the second sign-in should ask nothing");
        let refused = stand_in.establish(&second, TEST_WAIT, &mut on_second);
        tokio::pin!(refused);
        // The second one holds the gate too once it waits. Only then may its clock jump: its own socket checks before
        // that run real processes.
        let waiting = async {
            while stand_in
                .relay
                .gates
                .lock()
                .unwrap()
                .values()
                .all(|gate| gate.strong_count() < 2)
            {
                tokio::task::yield_now().await;
            }
        };
        tokio::select! {
            result = &mut run => panic!("the first sign-in ended early: {result:?}"),
            result = &mut refused => panic!("the second sign-in never waited: {result:?}"),
            ready = timeout(TEST_WAIT * 2, waiting) => ready.expect("the second sign-in should reach the gate"),
        }
        tokio::time::pause();
        tokio::time::advance(TEST_WAIT).await;
        tokio::time::resume();
        let error = tokio::select! {
            result = &mut run => panic!("the first sign-in ended early: {result:?}"),
            result = timeout(TEST_WAIT, refused) => result.unwrap().unwrap_err(),
        };
        assert_eq!(
            format!("{error:#}"),
            "Another SSH sign-in to the same machine hasn't finished. If a sign-in prompt is open, finish or cancel \
             it first, then try again."
        );
        assert_eq!(stand_in.questions.list().len(), usize::from(!answered));
    }
    stand_in.finish();
    timeout(TEST_WAIT * 2, run)
        .await
        .expect("the stand-in was told to finish")
        .expect("the first sign-in is unaffected");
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

/// Tailscale can report an answering peer as offline. All three reports
/// must reach SSH, using the same pin and master, and only an explicit
/// false should add a hint to the login failure.
#[farhelm_testtrace::test]
async fn tailscale_online_status_never_stops_sign_in_or_changes_the_peer() {
    use crate::ssh::tailscale::TailscaleSshAccess;

    let stand_in = StandIn::new("early");
    let root = stand_in.dir.path();
    // Leave room for OpenSSH's temporary master suffix even on macOS.
    let runtime = tempfile::Builder::new()
        .prefix("")
        .tempdir_in("/tmp")
        .unwrap();
    // The key store creates a directory named "tailscale" under this same root.
    let program = root.join("tailscale-cli");
    let mut original = None;
    for online in [None, Some(true), Some(false)] {
        let mut peer = serde_json::json!({
            "HostName": "fixture", "DNSName": "fixture.invalid.",
            "TailscaleIPs": ["100.100.12.34"], "SSH_HostKeys": ["ssh-ed25519 AAAA"]
        });
        if let Some(value) = online {
            peer["Online"] = value.into();
        }
        let status =
            serde_json::json!({"TUN":true,"BackendState":"Running","Peer":{"fixture":peer}});
        std::fs::write(&program, format!("#!/bin/sh\nprintf '%s' '{status}'\n")).unwrap();
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o700)).unwrap();
        let peer =
            TailscaleSshAccess::prepare_with(&program, root, runtime.path(), "fixture.invalid")
                .await
                .unwrap();
        assert_eq!(peer.peer_online, online);
        let first = original.get_or_insert_with(|| peer.clone());
        assert!(first.same_peer(&peer));
        let access = SshAccess::Tailscale(peer);
        let socket = access
            .control_socket(root, SharedConnection::Supervisor)
            .unwrap();
        assert_eq!(
            Some(socket),
            SshAccess::Tailscale(first.clone()).control_socket(root, SharedConnection::Supervisor)
        );
        let error = stand_in
            .relay
            .establish(
                &root.join("ssh"),
                "fixture.invalid",
                SignInAccess::Prepared(&access),
                &Attempt::for_sessions(17, false),
                TEST_WAIT,
                &mut |_| panic!("unexpected question"),
            )
            .await
            .unwrap_err();
        let failure = error.downcast_ref::<BeforeQuestion>().unwrap();
        assert_eq!(
            failure.snapshot.stderr_tail.last().unwrap().bytes,
            b"before the question"
        );
        assert_eq!(failure.tailscale_offline, online == Some(false));
    }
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
    assert_eq!(
        format!("{failure:#}"),
        "SSH could not read its configuration. Check ~/.ssh/config."
    );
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

/// Run `/bin/sh` in ssh's place, named for jumps with `helper`. Like OpenSSH for a `ProxyJump`, it runs its own name
/// with the user's shell. That shell replaces PATH first, as a `~/.zshenv` can.
async fn jump_through_a_shell_that_resets_path(dir: &Path, helper: &Path) -> std::process::Output {
    let shell = dir.join("login-shell");
    std::fs::write(
        &shell,
        "#!/bin/sh\nPATH=/nonexistent\nexport PATH\nexec /bin/sh \"$@\"\n",
    )
    .unwrap();
    std::fs::set_permissions(&shell, std::fs::Permissions::from_mode(0o700)).unwrap();
    let mut ssh = Command::new("/bin/sh");
    name_for_jumps(&mut ssh, helper);
    // `sh -c` reports its own argv[0] as `$0`. A script could not, because the kernel replaces it.
    ssh.args([
        "-c",
        r#"echo "called as $0"; "$USER_SHELL" -c "$0 -W target jump""#,
    ])
    .env("USER_SHELL", &shell);
    timeout(TEST_WAIT, ssh.output()).await.unwrap().unwrap()
}

/// A jump host must work whatever the user's shell does to PATH at startup: ssh runs the jump's command through that
/// shell, and a helper found by a bare name is lost there, which ended every sign-in through a jump host.
///
/// A path that a shell or OpenSSH would read differently is never used as the name. ssh then keeps its own.
#[farhelm_testtrace::test]
async fn the_jump_helper_is_found_without_the_search_path() {
    let dir = tempfile::tempdir_in("/tmp").unwrap();
    let install = |parent: &Path| {
        let helper = parent.join(askpass::ASKPASS_JUMP_PROGRAM_NAME);
        std::fs::write(
            &helper,
            "#!/bin/sh\necho \"helper got $* with PATH $PATH\"\n",
        )
        .unwrap();
        std::fs::set_permissions(&helper, std::fs::Permissions::from_mode(0o700)).unwrap();
        helper
    };
    let helper = install(dir.path());
    let output = jump_through_a_shell_that_resets_path(dir.path(), &helper).await;
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        format!(
            "called as {}\nhelper got -W target jump with PATH /nonexistent\n",
            helper.display()
        )
    );

    for folder in ["with space", "with%h", "with$HOME", "with'quote", "höher"] {
        let folder = dir.path().join(folder);
        std::fs::create_dir(&folder).unwrap();
        let output = jump_through_a_shell_that_resets_path(dir.path(), &install(&folder)).await;
        let shown = String::from_utf8_lossy(&output.stdout);
        assert_eq!(
            shown.lines().next(),
            Some("called as /bin/sh"),
            "{folder:?}"
        );
        assert!(!shown.contains("helper got"), "{folder:?}");
    }
}

const CHECK: &str = "https://login.tailscale.com/a/fixture1";

/// All three ways to cancel a setup sign-in need the same evidence. A sessions sign-in still freezes the host,
/// and a setup caller that has already started work still needs the ordinary failure and its local diagnostic.
#[farhelm_testtrace::test]
async fn only_cancel_on_a_live_setup_question_can_confirm_cancellation() {
    for (mode, connection) in [
        ("cancel", SharedConnection::Provisioning),
        ("notice", SharedConnection::Provisioning),
        ("check", SharedConnection::Provisioning),
        ("check", SharedConnection::Supervisor),
    ] {
        let stand_in = StandIn::new(mode);
        let attempt = Attempt::for_host(17, connection);
        let mut on_question = |_: bool| {};
        let run = stand_in.establish(&attempt, TEST_WAIT, &mut on_question);
        tokio::pin!(run);
        let shown = stand_in.until_shown(run.as_mut(), |_| true).await;
        assert_eq!(shown.notice, mode != "cancel");
        assert_eq!(shown.first_prompt, !shown.notice);
        assert!(!shown.repeated_prompt);
        assert_eq!(shown.link.as_deref(), (mode == "check").then_some(CHECK));
        stand_in.reply(Answer::Cancel);
        let error = timeout(TEST_WAIT, run).await.unwrap().unwrap_err();
        assert_eq!(
            error.is::<SignInCancelled>(),
            connection == SharedConnection::Provisioning
        );
        assert!(error.is::<SignInNeeded>());
        assert!(
            error
                .downcast_ref::<CommandFailure>()
                .unwrap()
                .detail()
                .contains(QUESTION_CANCELLED)
        );
        assert!(!format!("{error:#?}").contains(CHECK));
    }
}

/// A dropped reply sender, an expired deadline and a surviving setup socket can all coincide with a killed SSH
/// client. None of them warrants ending the user's wait quietly.
#[farhelm_testtrace::test(flavor = "current_thread")]
async fn an_inconclusive_browser_check_stays_a_failure() {
    for end in ["lost sender", "expired", "socket"] {
        let stand_in = StandIn::new("check");
        let attempt = Attempt::for_host(17, SharedConnection::Provisioning);
        let mut on_question = |_: bool| {};
        let run = stand_in.establish(&attempt, TEST_WAIT, &mut on_question);
        tokio::pin!(run);
        let shown = stand_in
            .until_shown(run.as_mut(), |q| is_check(q, CHECK))
            .await;
        let _master;
        match end {
            "lost sender" => {
                // Replacing the entry drops its original sender without delivering an answer.
                drop(stand_in.questions.open(shown, Instant::now() + TEST_WAIT));
            }
            "expired" => {
                // Both branches are ready when the relay next runs. Expiry takes precedence.
                stand_in.reply(Answer::Cancel);
                tokio::time::pause();
                tokio::time::advance(QUESTION_LIFETIME + Duration::from_secs(1)).await;
                tokio::time::resume();
            }
            _ => {
                // The stand-in still reports a negative master check. The expanded path says otherwise.
                _master = UnixListener::bind(stand_in.dir.path().join("master")).unwrap();
                stand_in.reply(Answer::Cancel);
            }
        }
        let error = timeout(TEST_WAIT, run).await.unwrap().unwrap_err();
        assert!(error.is::<SignInNeeded>(), "{end}");
        assert!(!error.is::<SignInCancelled>(), "{end}");
        let detail = error.downcast_ref::<CommandFailure>().unwrap().detail();
        assert_eq!(detail.contains(QUESTION_EXPIRED), end == "expired");
        assert_eq!(detail.contains(QUESTION_CANCELLED), end == "socket");
    }
}

/// Even after killpg succeeds the client can have exited on its own. Test the competing wait results directly
/// so the test needn't win a scheduling race between the child and the sign-in task.
#[farhelm_testtrace::test]
fn cancellation_requires_a_matching_reap_and_unambiguous_socket_absence() {
    let dir = tempfile::tempdir_in("/tmp").unwrap();
    let path = dir.path().join("master");
    let killed = Cleanup {
        group_signalled: true,
        status: Some(ExitStatus::from_raw(libc::SIGKILL)),
    };
    assert!(killed.without_master(&path));
    assert!(!killed.without_master(&dir.path().join("p%C")));
    assert_eq!(killed.competing_exit(), None);
    let fallback = Cleanup {
        group_signalled: false,
        ..killed
    };
    assert!(!fallback.without_master(&path));
    assert_eq!(fallback.competing_exit(), None);
    for group_signalled in [true, false] {
        for status in [None, Some(0), Some(255 << 8), Some(libc::SIGTERM)] {
            let status = status.map(ExitStatus::from_raw);
            let cleanup = Cleanup {
                group_signalled,
                status,
            };
            assert!(!cleanup.without_master(&path));
            assert_eq!(cleanup.competing_exit(), status);
        }
    }
    std::fs::write(&path, "").unwrap();
    // ENOTDIR is a failed inspection even though the lookup finds no socket.
    assert!(!killed.without_master(&path.join("socket")));
}

fn is_check(question: &SshQuestion, link: &str) -> bool {
    question.notice && question.link.as_deref() == Some(link)
}

/// Tailscale's SSH server prints a link and waits until the user approves the connection in the browser. Without the
/// notice the user never saw the link, and sign-in timed out before anybody could use it (R-REZPK).
///
/// Both connections sign in for themselves, so both have to show it and to wait past their ordinary time.
#[farhelm_testtrace::test(flavor = "current_thread")]
async fn a_browser_check_is_shown_and_waited_for() {
    for (attempt, connect_timeout) in [
        (Attempt::for_sessions(17, false), Duration::from_secs(20)),
        (Attempt::for_draft(), Duration::from_secs(15)),
    ] {
        let stand_in = StandIn::new("check");
        let (asking, asked) = watch::channel(false);
        let mut on_question = |open: bool| {
            asking.send_replace(open);
        };
        let run = stand_in.establish(&attempt, connect_timeout, &mut on_question);
        tokio::pin!(run);
        let shown = stand_in
            .until_shown(run.as_mut(), |question| is_check(question, CHECK))
            .await;
        assert_eq!(shown.attempt, attempt.id);
        assert!(shown.prompt.starts_with("The host sent a Tailscale link"));
        assert!(*asked.borrow(), "the host shows that it waits for sign-in");

        tokio::time::pause();
        tokio::time::advance(connect_timeout + Duration::from_secs(1)).await;
        tokio::time::resume();
        // One poll is enough for a passed deadline to end the attempt, before the stand-in can hide it by finishing.
        tokio::select! {
            biased;
            result = &mut run => panic!("SSH was stopped at its ordinary deadline: {result:?}"),
            () = std::future::ready(()) => {}
        }
        stand_in.finish();
        timeout(TEST_WAIT * 2, run)
            .await
            .expect("the stand-in was told to finish")
            .expect("the approved connection signed in");
        assert!(stand_in.questions.list().is_empty());
    }
}

/// A browser check counts as a question: once the user has seen it, only the user starts another sign-in, however this
/// one ends (R-K0SBY). It takes no answer, so even an explicit authentication
/// refusal leaves the outcome unknown. The link can admit somebody else,
/// so it stays out of what reaches logs and agents (R-9242Z).
#[farhelm_testtrace::test(flavor = "current_thread")]
async fn a_browser_check_that_comes_to_nothing_waits_for_the_user() {
    for (mode, end) in [
        ("check", "cancelled"),
        ("check", "question expired"),
        ("check-refused", "Permission denied (publickey)."),
    ] {
        let stand_in = StandIn::new(mode);
        let attempt = Attempt::for_sessions(17, false);
        let mut on_question = |_: bool| {};
        let run = stand_in.establish(&attempt, TEST_WAIT, &mut on_question);
        tokio::pin!(run);
        stand_in
            .until_shown(run.as_mut(), |question| is_check(question, CHECK))
            .await;
        match end {
            "cancelled" => stand_in.reply(Answer::Cancel),
            "question expired" => {
                tokio::time::pause();
                tokio::time::advance(QUESTION_LIFETIME + Duration::from_secs(1)).await;
                tokio::time::resume();
            }
            _ => stand_in.finish(),
        }
        let error = timeout(TEST_WAIT * 2, run)
            .await
            .expect("the sign-in should end")
            .unwrap_err();
        assert!(error.is::<SignInNeeded>(), "{end}");
        let detail = error.downcast_ref::<CommandFailure>().unwrap().detail();
        assert!(detail.contains(end), "{detail}");
        let outcome = error
            .downcast_ref::<CommandFailure>()
            .unwrap()
            .clone()
            .into_sign_in_view()
            .sign_in_outcome;
        assert_eq!(
            outcome,
            match end {
                "cancelled" => Some(SignInOutcome::Cancelled),
                "question expired" => Some(SignInOutcome::Expired),
                _ => None, // Even a refusal after the browser check had no answer.
            }
        );
        for public in [format!("{error:#}"), format!("{error:?}")] {
            assert!(!public.contains("login.tailscale.com"), "{public}");
        }
        assert!(stand_in.questions.list().is_empty());
    }
}

/// The notice names what ssh waits for now. A new link takes its place, the same link again changes nothing, and a
/// question from ssh means the check is over (R-REZPK). The new link shares the first one's two minutes, or a host that
/// keeps printing links would never be timed out.
#[farhelm_testtrace::test(flavor = "current_thread")]
async fn whatever_ssh_does_next_replaces_a_browser_check() {
    const NEXT: &str = "https://login.tailscale.com/a/fixture2";
    let stand_in = StandIn::new("check-code");
    let attempt = Attempt::for_sessions(17, false);
    let mut on_question = |_: bool| {};
    let run = stand_in.establish(&attempt, TEST_WAIT, &mut on_question);
    tokio::pin!(run);
    let first = stand_in
        .until_shown(run.as_mut(), |question| is_check(question, CHECK))
        .await;
    // The jump moves only the clock that deadlines use. The expiry shown to the user is wall-clock time, so it comes
    // out earlier by the time that the first link has used.
    const USED: Duration = Duration::from_secs(60);
    tokio::time::pause();
    tokio::time::advance(USED).await;
    tokio::time::resume();
    let openings = stand_in.changed.clone();
    let before = *openings.borrow();
    // The later line proves that the repeated link before it has been read.
    stand_in.print(&format!("{CHECK}\nuse {NEXT} instead"));
    let second = stand_in
        .until_shown(run.as_mut(), |question| is_check(question, NEXT))
        .await;
    assert_ne!(first.id, second.id);
    assert!(
        second.expires_at <= first.expires_at - USED.as_millis() as i64 / 2,
        "a further link gets no time of its own"
    );
    assert_eq!(
        *openings.borrow() - before,
        2,
        "one notice closed and one opened"
    );

    stand_in.finish();
    let code = stand_in
        .until_shown(run.as_mut(), |question| question.prompt == "Code:")
        .await;
    assert!(!code.notice);
    assert!(code.first_prompt && !code.repeated_prompt);
    assert_eq!(code.link, None);
    stand_in.reply(Answer::Send("fixture-code".into()));
    timeout(TEST_WAIT * 2, run)
        .await
        .expect("the stand-in asks only once")
        .expect("the answered sign-in went on");
}

/// A pipe can deliver a line in pieces, and half an address would open the wrong page. The reader waits for the whole
/// line, and drops one too long to keep whole.
#[farhelm_testtrace::test(flavor = "current_thread")]
async fn a_browser_check_link_is_read_whole_or_not_at_all() {
    let (mut ssh, pipe) = tokio::io::duplex(4096);
    let links = watch::Sender::new(None);
    let mut seen = links.subscribe();
    let reader = tokio::spawn(SignInOutput::read(
        pipe,
        SshObservation::new(),
        Some((links, Default::default())),
    ));
    ssh.write_all(b"# To authenticate, visit: https://login.tailscale.com/a/fix")
        .await
        .unwrap();
    for _ in 0..16 {
        tokio::task::yield_now().await;
    }
    assert!(!seen.has_changed().unwrap(), "the line is not complete yet");
    ssh.write_all(b"ture1\r\n").await.unwrap();
    timeout(TEST_WAIT, seen.changed()).await.unwrap().unwrap();
    assert_eq!(seen.borrow_and_update().as_deref(), Some(CHECK));

    let long = format!("{TAILSCALE_LOGIN}{}\n", "a".repeat(600));
    ssh.write_all(long.as_bytes()).await.unwrap();
    drop(ssh);
    timeout(TEST_WAIT, reader).await.unwrap().unwrap();
    assert_eq!(
        seen.borrow().as_deref(),
        Some(CHECK),
        "a line too long to keep whole offers nothing"
    );
}

/// Only an address at Tailscale's own login site is ever offered, and only one that is shown exactly as it opens. A host
/// controls every byte of this line (R-REZPK).
#[farhelm_testtrace::test]
fn only_a_plain_tailscale_login_address_is_a_browser_check() {
    for (line, link) in [
        (
            "# To authenticate, visit: https://login.tailscale.com/a/fixture1\r",
            Some(CHECK),
        ),
        ("https://login.tailscale.com/a/fixture1", Some(CHECK)),
        (
            "see https://example.invalid/ or https://login.tailscale.com/a/fixture1",
            Some(CHECK),
        ),
        ("https://login.tailscale.com.example/a/fixture1", None),
        ("https://login.tailscale.com@example.invalid/", None),
        (
            "https://example.invalid/https://login.tailscale.com/a/fixture1",
            None,
        ),
        ("http://login.tailscale.com/a/fixture1", None),
        ("https://login.tailscale.com/a/\x1b[31mfixture1", None),
        ("https://login.tailscale.com/a/\u{202e}fixture1", None),
        ("# Tailscale SSH requires an additional check.", None),
    ] {
        assert_eq!(tailscale_link(line.as_bytes()).as_deref(), link, "{line:?}");
    }
}
