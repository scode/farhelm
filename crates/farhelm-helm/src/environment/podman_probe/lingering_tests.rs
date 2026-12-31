//! Tests of lingering on container hosts (R-8A4M7): what a check reads and shows, and the button that turns it on
//! through `POST /api/hosts/{id}/enable-lingering`.
//!
//! Two promises run through all of them. Reading is all a check may do, and nothing about lingering ever decides
//! whether a host is usable. [`AccountHost`] stands in for the host, so no test reaches this machine's `loginctl`.

use super::*;
use crate::rest_harness::{self, FleetBuilder, Harness, HostScript};
use axum::http::StatusCode;

/// The place identity of a machine other than [`TEST_PLACE_IDENTITY`]'s, with the same account.
const OTHER_PLACE_IDENTITY: &str = "aa001122aabbccddeeff001122aabbcc\n1000\n";

/// How long a test waits for a check to publish before it fails.
const SETTLES: Duration = Duration::from_secs(10);

/// What the host answers when a check reads the lingering setting.
#[derive(Clone, Copy, Debug)]
enum Reading {
    /// The account's name and the setting, after the same login's identity.
    Says(&'static str),
    /// The command fails.
    Fails,
    /// The command never ends.
    Hangs,
}

/// A step at which the host can wait for the test.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    /// The check's last command, after it has read the lingering setting.
    Identity,
    /// The request that turns lingering on.
    Enable,
}

/// A container host that passes every check and keeps one lingering setting.
///
/// Turning lingering on works only through the place proof, as in production: the fake checks the identity the command
/// was wrapped for against [`Self::identity`], and refuses the bare command.
struct AccountHost {
    /// Refuse the very first command, before either account read.
    unavailable: Mutex<bool>,
    /// Count the guard even when it prevented the command from running.
    guarded_requests: Mutex<usize>,
    identity: Mutex<&'static str>,
    reading: Mutex<Reading>,
    /// How the request to turn lingering on ends: its exit status and stderr. Status 0 also turns the setting on.
    enabling: Mutex<(i32, &'static str)>,
    /// The next time this step is reached, tell `entered` and wait for `release`. One use.
    hold: Mutex<Option<Step>>,
    entered: tokio::sync::Notify,
    release: tokio::sync::Notify,
    /// What ran on the host, in order. A command the place check refused did not run.
    ran: Mutex<Vec<String>>,
}

impl AccountHost {
    fn reading(reading: Reading) -> Arc<Self> {
        Arc::new(Self {
            unavailable: Mutex::new(false),
            guarded_requests: Mutex::new(0),
            identity: Mutex::new(TEST_PLACE_IDENTITY),
            reading: Mutex::new(reading),
            enabling: Mutex::new((0, "")),
            hold: Mutex::new(None),
            entered: tokio::sync::Notify::new(),
            release: tokio::sync::Notify::new(),
            ran: Mutex::new(Vec::new()),
        })
    }

    /// Wait for the test if it asked to hold `step`.
    async fn pause_at(&self, step: Step) {
        let held = self
            .hold
            .lock()
            .unwrap()
            .take_if(|held| *held == step)
            .is_some();
        if held {
            self.entered.notify_one();
            self.release.notified().await;
        }
    }

    /// Where in the order of everything that ran `text` appears.
    fn positions(&self, text: &str) -> Vec<usize> {
        let ran = self.ran.lock().unwrap();
        (0..ran.len())
            .filter(|at| ran[*at].contains(text))
            .collect()
    }

    /// How many checks have begun. `uname -s` is a check's first command.
    fn checks(&self) -> usize {
        self.positions("uname -s").len()
    }

    /// How often something asked the host to turn lingering on.
    fn enables(&self) -> usize {
        self.positions("enable-linger").len()
    }
}

#[async_trait::async_trait]
impl PlaceCommands for AccountHost {
    async fn run(&self, _route: &BaseRoute, argv: &[String]) -> anyhow::Result<String> {
        self.ran.lock().unwrap().push(argv.join(" "));
        anyhow::ensure!(!*self.unavailable.lock().unwrap(), "host unreachable");
        let answer = match (argv[0].as_str(), argv.get(2).map(String::as_str)) {
            ("uname", _) if argv[1] == "-s" => "Linux",
            ("uname", _) => "x86_64",
            ("sh", Some(PLACE_IDENTITY_READ)) => {
                self.pause_at(Step::Identity).await;
                let identity: &'static str = *self.identity.lock().unwrap();
                identity
            }
            ("sh", Some(LINGERING_READ)) => {
                let reading = *self.reading.lock().unwrap();
                match reading {
                    Reading::Says(text) => {
                        return Ok(format!("{}{text}", *self.identity.lock().unwrap()));
                    }
                    Reading::Fails => anyhow::bail!("loginctl: command not found"),
                    Reading::Hangs => std::future::pending().await,
                }
            }
            ("sh", _) => "/usr/bin/podman",
            ("/usr/bin/podman", _) => {
                r#"{"version":{"Version":"4.9.3"},"host":{"security":{"rootless":true},"cgroupVersion":"v2","cgroupManager":"systemd"}}"#
            }
            ("busctl", _) => r#"{"type":"as","data":[]}"#,
            ("systemd-run" | "systemctl", _) => "",
            (other, _) => anyhow::bail!("unexpected command {other}"),
        };
        Ok(answer.to_owned())
    }

    async fn run_bounded(
        &self,
        _route: &BaseRoute,
        argv: &[String],
        timeout: Duration,
        _proof: Option<&str>,
    ) -> anyhow::Result<CommandResult> {
        anyhow::ensure!(
            argv.get(2).map(String::as_str) != Some(ENABLE_LINGER_SCRIPT),
            "lingering was turned on without checking the machine and account"
        );
        *self.guarded_requests.lock().unwrap() += 1;
        let identity = *self.identity.lock().unwrap();
        let answer = simulate_verified_place(argv, identity, |argv| async move {
            anyhow::ensure!(
                argv.get(2).map(String::as_str) == Some(ENABLE_LINGER_SCRIPT),
                "unexpected command {argv:?}"
            );
            self.ran.lock().unwrap().push(argv.join(" "));
            self.pause_at(Step::Enable).await;
            let (code, stderr) = *self.enabling.lock().unwrap();
            if code == 0 {
                *self.reading.lock().unwrap() = Reading::Says("dev\nyes\n");
            }
            Ok(CommandResult {
                code: Some(code),
                signal: None,
                stdout: Vec::new(),
                stderr: stderr.to_owned(),
            })
        });
        // As in production, a command that runs out of time fails without a result.
        tokio::time::timeout(timeout, answer).await?
    }
}

/// A helm with one container host answered by `commands`, already checked. Nothing else runs on the host, whose
/// supervisor is unreachable: a container host needs none.
async fn checked_helm(commands: &Arc<AccountHost>) -> (Harness, HostRow) {
    let (builder, host) = FleetBuilder::new()
        .await
        .place_commands(commands.clone())
        .ssh(
            "containers.test",
            HostScript {
                reachable: false,
                ..HostScript::default()
            },
        )
        .await;
    let harness = builder.start().await;
    harness
        .await_state(host, |state| state.phase() == "unreachable-reprobing")
        .await;
    let row = current_row(&harness.store, host).await.unwrap();
    harness
        .state
        .podman_places
        .refresh(harness.store.clone(), host)
        .await
        .unwrap();
    let view = settled(&harness, &row, |view| !view.refreshing).await;
    assert!(view.usable, "premise: the host is usable: {view:?}");
    (harness, row)
}

/// The host's check once `done` holds for it.
async fn settled(harness: &Harness, row: &HostRow, done: impl Fn(&ProbeView) -> bool) -> ProbeView {
    let places = &harness.state.podman_places;
    let waiting = async {
        loop {
            let changed = places.changed.notified();
            tokio::pin!(changed);
            changed.as_mut().enable();
            let view = places.view(row, &[]).unwrap();
            if done(&view) {
                return view;
            }
            changed.await;
        }
    };
    match tokio::time::timeout(SETTLES, waiting).await {
        Ok(view) => view,
        Err(_elapsed) => panic!(
            "the check never got there: {:?}",
            places.view(row, &[]).unwrap()
        ),
    }
}

/// An explicit Refresh, including publication, so a test can distinguish the next check from this one.
async fn recheck(harness: &Harness, row: &HostRow) -> ProbeView {
    harness
        .state
        .podman_places
        .refresh(harness.store.clone(), row.id)
        .await
        .unwrap();
    settled(harness, row, |view| !view.refreshing).await
}

/// Press with the target the pushed warning carries, before the helm can refresh an expired check.
async fn press(harness: &Harness, row: &HostRow) -> (StatusCode, String) {
    let check = harness
        .state
        .podman_places
        .view(row, &[])
        .unwrap()
        .container_check();
    assert!(check.lingering_command.is_some(), "premise: the host warns");
    let target = check.lingering_target.expect("the warning has a target");
    post(harness, row.id, serde_json::json!({ "target": target })).await
}

/// Route the real request body through authentication and decoding, including malformed cases.
async fn post(harness: &Harness, host: HostId, body: serde_json::Value) -> (StatusCode, String) {
    let request = axum::http::Request::builder()
        .method("POST")
        .uri(format!("/api/hosts/{host}/enable-lingering"))
        .header("host", "127.0.0.1:7433")
        .header("content-type", "application/json")
        .body(axum::body::Body::from(body.to_string()))
        .unwrap();
    let response = tower::ServiceExt::oneshot(harness.router(), request)
        .await
        .unwrap();
    let status = response.status();
    let body = axum::body::to_bytes(response.into_body(), 1 << 20)
        .await
        .unwrap();
    (status, String::from_utf8(body.to_vec()).unwrap())
}

/// The command shown for an account named `dev`.
const DEV_COMMAND: &str = "sudo loginctl enable-linger dev";

// ---- What a check reads and shows ---------------------------------------------------------------------------------

/// Only a clear "off" warns, and nothing the read returns makes a host unusable.
///
/// Why it matters: a check decides whether a launch may go ahead, so a host without `loginctl`, or with one that
/// answers oddly, must keep working as before; and a warning shown on a guess would teach people to ignore the real
/// one. The name goes into a command people paste after `sudo`, so one the shell would act on must not reach it.
///
/// Specified, for each answer: the host stays usable; the command shows only for an exact `no`, naming the account or
/// `<account>` when its name is not a plain one; and the check itself never asks to turn lingering on.
#[farhelm_testtrace::test]
async fn only_a_clear_off_warns_and_no_reading_makes_a_host_unusable() {
    for (reading, shown) in [
        (Reading::Says("dev\nno\n"), Some(DEV_COMMAND)),
        (
            Reading::Says("$(reboot)\nno\n"),
            Some("sudo loginctl enable-linger <account>"),
        ),
        (Reading::Says("dev\nyes\n"), None),
        (Reading::Says("dev\n\n"), None),
        (Reading::Says("dev\nNo\n"), None),
        (Reading::Says("no\n"), None),
        (Reading::Says("dev\nno\nmore\n"), None),
        (Reading::Says(""), None),
        (Reading::Fails, None),
    ] {
        let commands = AccountHost::reading(reading);
        let (harness, row) = checked_helm(&commands).await;
        let view = harness.state.podman_places.view(&row, &[]).unwrap();
        assert!(
            view.usable && view.reason.is_none(),
            "{reading:?}: {view:?}"
        );
        assert_eq!(view.lingering_command.as_deref(), shown, "{reading:?}");
        assert_eq!(view.lingering_target.is_some(), shown.is_some());
        assert!(
            !view.lingering_unverified,
            "a new helm remembers no prior warning"
        );
        assert_eq!(
            view.container_check().lingering_command.as_deref(),
            shown,
            "{reading:?}: the pushed host entry carries the same"
        );
        assert_eq!(commands.enables(), 0, "{reading:?}: a check only reads");
    }
}

/// A read that never ends costs a check five seconds, not the check.
///
/// Why it matters: a launch waits at most 30 seconds for its check, and every prerequisite may take 20, so an optional
/// question must not be able to use that time up. Specified: with the read stuck, the check passes after
/// `LINGERING_READ_TIMEOUT` with the setting unknown.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_stuck_lingering_read_does_not_hold_up_the_check() {
    let commands = AccountHost::reading(Reading::Hangs);
    let started = tokio::time::Instant::now();
    let ready = probe(commands.as_ref(), &BaseRoute::Local)
        .await
        .expect("the host still passes its check");
    let waited = started.elapsed();
    assert_eq!(ready.lingering, Lingering::Unknown);
    assert!(
        waited >= LINGERING_READ_TIMEOUT
            && waited <= LINGERING_READ_TIMEOUT + Duration::from_millis(1),
        "the check took {waited:?}"
    );
}

/// A host that cannot be used gives its reason and no lingering warning.
///
/// Why it matters: the warning is about sessions that would run there, and beside a refusal it would read as something
/// to fix first. Specified: with lingering off and the machine's identity unreadable, the view is unusable with a
/// reason and has no command.
#[farhelm_testtrace::test]
async fn an_unusable_host_shows_its_reason_and_no_lingering_warning() {
    let commands = AccountHost::reading(Reading::Says("dev\nno\n"));
    let (harness, row) = checked_helm(&commands).await;
    *commands.identity.lock().unwrap() = "not an identity";
    let places = &harness.state.podman_places;
    places.refresh(harness.store.clone(), row.id).await.unwrap();
    let view = settled(&harness, &row, |view| !view.refreshing).await;
    assert!(!view.usable && view.reason.is_some(), "premise: {view:?}");
    assert_eq!(view.lingering_command, None);
}

/// Even a route that moves back must not resurrect an old warning. The
/// replacement account's unreadable setting also cannot inherit it.
#[farhelm_testtrace::test]
async fn an_unreadable_setting_on_a_replacement_retires_the_old_warning() {
    let commands = AccountHost::reading(Reading::Says("dev\nno\n"));
    let (harness, row) = checked_helm(&commands).await;
    assert!(
        harness
            .state
            .podman_places
            .view(&row, &[])
            .unwrap()
            .lingering_command
            .is_some()
    );
    *commands.reading.lock().unwrap() = Reading::Fails;
    for identity in [OTHER_PLACE_IDENTITY, TEST_PLACE_IDENTITY] {
        *commands.identity.lock().unwrap() = identity;
        let view = recheck(&harness, &row).await;
        assert!(view.usable && !view.lingering_unverified, "{view:?}");
        assert!(view.lingering_command.is_none() && view.lingering_target.is_none());
    }
}

/// Moving the SSH alias between logins must never pair one account's
/// warning and administrator command with another account's button.
/// An "on" from the wrong account can't clear a confirmed warning either.
#[farhelm_testtrace::test]
async fn a_lingering_read_from_another_login_cannot_authorize_a_warning() {
    let commands = AccountHost::reading(Reading::Fails);
    let (harness, row) = checked_helm(&commands).await;
    let places = &harness.state.podman_places;
    assert!(places.view(&row, &[]).unwrap().lingering_command.is_none());
    *commands.reading.lock().unwrap() = Reading::Says("dev\nno\n");
    *commands.hold.lock().unwrap() = Some(Step::Identity);
    places.refresh(harness.store.clone(), row.id).await.unwrap();
    tokio::time::timeout(SETTLES, commands.entered.notified())
        .await
        .expect("held after reading the original account's setting");
    assert_eq!(commands.positions(LINGERING_READ).len(), 2);
    *commands.identity.lock().unwrap() = OTHER_PLACE_IDENTITY;
    commands.release.notify_one();
    let view = settled(&harness, &row, |view| !view.refreshing).await;
    assert!(view.usable, "{view:?}");
    assert!(view.lingering_command.is_none() && view.lingering_target.is_none());
    assert!(
        places.ready(&row).unwrap().identity.unwrap()
            == parse_place_identity(OTHER_PLACE_IDENTITY).unwrap()
    );

    // A consistent read now confirms "off" on the replacement. Only the
    // optional read will reach the original account on the following check.
    let confirmed = recheck(&harness, &row).await;
    assert_eq!(confirmed.lingering_command.as_deref(), Some(DEV_COMMAND));
    let target = confirmed.lingering_target.unwrap();
    *commands.reading.lock().unwrap() = Reading::Says("old\nyes\n");
    *commands.identity.lock().unwrap() = TEST_PLACE_IDENTITY;
    *commands.hold.lock().unwrap() = Some(Step::Identity);
    places.refresh(harness.store.clone(), row.id).await.unwrap();
    tokio::time::timeout(SETTLES, commands.entered.notified())
        .await
        .expect("held after the original account answered yes");
    assert_eq!(commands.positions(LINGERING_READ).len(), 4);
    *commands.identity.lock().unwrap() = OTHER_PLACE_IDENTITY;
    commands.release.notify_one();
    let view = settled(&harness, &row, |view| !view.refreshing).await;
    assert!(view.usable && view.lingering_unverified, "{view:?}");
    assert_eq!(view.lingering_command.as_deref(), Some(DEV_COMMAND));
    assert_eq!(view.lingering_target, Some(target));
}

/// The read's shell text prints the identity, the account's name and then the setting.
///
/// Why it matters: every other test here scripts the answer, so a quoting mistake in the real command would leave each
/// host's setting unknown and the warning would never show. Specified: with `cat`, `id` and `loginctl` replaced inside the
/// shell, the script asks `loginctl` for that account's setting and prints all four lines. When `loginctl` fails, so does
/// the script.
#[farhelm_testtrace::test]
fn the_lingering_read_prints_the_account_and_the_setting() {
    for (loginctl, stdout, passes) in [("echo no", "dev\nno\n", true), ("return 1", "dev\n", false)]
    {
        let output = std::process::Command::new("sh")
            .arg("-c")
            .arg(format!(
                "cat() {{ [ \"$1\" = /etc/machine-id ] && echo fe001122aabbccddeeff001122aabbcc; }}\n\
                 id() {{ case \"$1\" in -un) echo dev ;; -u) echo 1000 ;; *) exit 99 ;; esac; }}\n\
                 loginctl() {{ case \"$*\" in \
                 'show-user -p Linger --value -- dev') {loginctl} ;; \
                 *) exit 99 ;; esac; }}\n{LINGERING_READ}"
            ))
            .output()
            .unwrap();
        assert_eq!(output.status.success(), passes, "{loginctl}: {output:?}");
        assert_eq!(
            String::from_utf8(output.stdout).unwrap(),
            format!("{TEST_PLACE_IDENTITY}{stdout}"),
            "{loginctl}"
        );
    }
}

// ---- The button ---------------------------------------------------------------------------------------------------

/// Turning lingering on clears the warning without another action from the user.
///
/// Why it matters: the app shows only what the pushed check says, so a success that started no check would leave the
/// warning up although it no longer holds. Specified: a press answers 204, runs the command once, and the check that
/// follows shows no command.
#[farhelm_testtrace::test]
async fn turning_lingering_on_clears_the_warning() {
    let commands = AccountHost::reading(Reading::Says("dev\nno\n"));
    let (harness, row) = checked_helm(&commands).await;
    let places = &harness.state.podman_places;
    assert_eq!(
        places.view(&row, &[]).unwrap().lingering_command.as_deref(),
        Some(DEV_COMMAND),
        "premise: the host warns"
    );

    let (status, body) = press(&harness, &row).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    let view = settled(&harness, &row, |view| view.lingering_command.is_none()).await;
    assert!(view.usable, "{view:?}");
    assert_eq!(commands.enables(), 1);
    assert_eq!(
        commands.checks(),
        2,
        "one check before the press, one after"
    );
}

/// A refusal says why in fixed words and leaves the warning, which already shows the administrator's command.
///
/// Why it matters: the reason is shown in the app beside a button, while the host's stderr is untrusted text of any
/// length. Specified, for a refused request, another failure of `loginctl` and a status that names no cause: the reply
/// is an error holding the matching reason and nothing of the stderr, and the command still shows. A failure `loginctl`
/// reported starts no check; a status that leaves open what the host did starts one.
#[farhelm_testtrace::test]
async fn a_refusal_gives_its_reason_and_keeps_the_warning() {
    for (code, stderr, reason, checks_again) in [
        (
            1,
            "Could not enable linger: Access denied by zebra",
            "Lingering was refused.",
            false,
        ),
        (
            4,
            "zebra",
            "Lingering could not be enabled (loginctl exited with status 4).",
            false,
        ),
        (255, "zebra", "Lingering could not be enabled.", true),
    ] {
        let commands = AccountHost::reading(Reading::Says("dev\nno\n"));
        *commands.enabling.lock().unwrap() = (code, stderr);
        let (harness, row) = checked_helm(&commands).await;

        let (status, body) = press(&harness, &row).await;
        assert!(status.is_server_error(), "{code}: {status} {body}");
        assert!(body.contains(reason), "{code}: {body}");
        assert!(!body.contains("zebra"), "{code}: {body}");
        assert_eq!(
            commands.enables(),
            1,
            "premise: the request reached the host"
        );
        let checks = 1 + usize::from(checks_again);
        let view = settled(&harness, &row, |view| {
            !view.refreshing && commands.checks() >= checks
        })
        .await;
        assert_eq!(view.lingering_command.as_deref(), Some(DEV_COMMAND));
        assert_eq!(commands.checks(), checks, "{code}");
    }
}

/// Exercise real cache expiry without waiting five minutes or changing the wall clock.
fn expire(harness: &Harness, host: HostId) {
    let mut cache = harness.state.podman_places.cache.lock().unwrap();
    let probe = cache.probes.get_mut(&host).unwrap();
    probe.observed = Instant::now()
        .checked_sub(FRESH_FOR + Duration::from_secs(1))
        .expect("this machine has been up longer than a check stays fresh");
}

/// A check too old to launch on is too old to act on: a press checks the host again first.
///
/// Why it matters: Settings can stay open for hours, and by then the address may lead to another machine or account.
/// Specified: with the cached check older than `FRESH_FOR`, a press runs a whole check before the command that turns
/// lingering on, and then succeeds.
#[farhelm_testtrace::test]
async fn a_press_on_an_outdated_check_checks_the_host_first() {
    let commands = AccountHost::reading(Reading::Says("dev\nno\n"));
    let (harness, row) = checked_helm(&commands).await;
    expire(&harness, row.id);

    let (status, body) = press(&harness, &row).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    let enabled = commands.positions("enable-linger");
    let checks = commands.positions("uname -s");
    assert_eq!(enabled.len(), 1);
    assert_eq!(
        checks.iter().filter(|at| **at < enabled[0]).count(),
        2,
        "the first check and the one the press needed both came before the change"
    );
}

/// A press never changes a machine or account other than the one that was checked.
///
/// Why it matters: the setting covers everything an account runs, and an SSH alias can come to mean another machine
/// between the check and the press (R-31EF2). With a fresh check only the shell can catch this. After expiry the
/// press itself sees the change before sending any command to enable lingering. Both publish before answering, even
/// when the new account already lingers and there is no longer a warning.
#[farhelm_testtrace::test]
async fn a_press_changes_nothing_on_another_machine() {
    const OTHER_ACCOUNT: &str = "fe001122aabbccddeeff001122aabbcc\n2401\n";
    for (replacement, expired, lingers) in [
        (OTHER_PLACE_IDENTITY, false, true),
        (OTHER_ACCOUNT, true, true),
        (OTHER_ACCOUNT, false, false),
        (OTHER_PLACE_IDENTITY, true, false),
    ] {
        let commands = AccountHost::reading(Reading::Says("dev\nno\n"));
        let (harness, row) = checked_helm(&commands).await;
        let places = &harness.state.podman_places;
        let before = places.view(&row, &[]).unwrap().lingering_target.unwrap();
        *commands.identity.lock().unwrap() = replacement;
        *commands.reading.lock().unwrap() =
            Reading::Says(if lingers { "new\nyes\n" } else { "new\nno\n" });
        if expired {
            expire(&harness, row.id);
        }

        let (status, body) = press(&harness, &row).await;
        assert_eq!(status, StatusCode::CONFLICT, "{body}");
        assert!(body.contains("different machine or account"), "{body}");
        assert_eq!(commands.enables(), 0);
        assert_eq!(
            *commands.guarded_requests.lock().unwrap(),
            usize::from(!expired)
        );
        assert_eq!(commands.checks(), 2);
        let view = places.view(&row, &[]).unwrap();
        assert!(view.usable && !view.refreshing, "{view:?}");
        assert_eq!(view.lingering_target.is_some(), !lingers);
        assert_ne!(view.lingering_target, Some(before));
        assert_eq!(
            view.lingering_command.as_deref(),
            (!lingers).then_some("sudo loginctl enable-linger new")
        );
    }
}

/// When the guard refuses and the recheck can't even reach the host, the
/// warning vanishes. The UI still needs the original refusal and its SSH
/// remedy, with the status that keeps them visible through that check.
#[farhelm_testtrace::test]
async fn a_failed_recheck_keeps_the_lingering_guards_own_refusal() {
    let commands = AccountHost::reading(Reading::Says("dev\nno\n"));
    let (harness, row) = checked_helm(&commands).await;
    *commands.identity.lock().unwrap() = OTHER_PLACE_IDENTITY;
    // Only the probe uses run(). The guarded request still reaches the host.
    *commands.unavailable.lock().unwrap() = true;

    let (status, body) = press(&harness, &row).await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(body, ssh_place_unverified());
    assert_eq!(*commands.guarded_requests.lock().unwrap(), 1);
    assert_eq!(commands.enables(), 0);
    assert_eq!(commands.checks(), 2);
    let view = harness.state.podman_places.view(&row, &[]).unwrap();
    assert!(
        !view.usable && !view.refreshing && view.reason.is_some(),
        "{view:?}"
    );
    assert!(view.lingering_command.is_none());
}

/// A container pins its original place. A fresh probe can identify a
/// replacement even though it refuses admission there. The user still
/// gets the mismatch answer, and no command goes to the replacement.
#[farhelm_testtrace::test]
async fn a_lingering_press_reports_a_replacement_even_when_admission_fails() {
    let commands = AccountHost::reading(Reading::Says("dev\nno\n"));
    let (harness, row) = checked_helm(&commands).await;
    let container = harness
        .store
        .register_pending_session_container(
            "farhelm-sess-test".into(),
            "dev".into(),
            row.id,
            Some(parse_place_identity(TEST_PLACE_IDENTITY).unwrap()),
        )
        .await
        .unwrap();
    let references = harness.store.place_references(row.id).await.unwrap();
    assert!(
        references
            .containers
            .iter()
            .any(|entry| entry.host == container)
    );
    *commands.identity.lock().unwrap() = OTHER_PLACE_IDENTITY;
    expire(&harness, row.id);

    let (status, body) = press(&harness, &row).await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert!(body.contains("different machine or account"), "{body}");
    assert_eq!(*commands.guarded_requests.lock().unwrap(), 0);
    assert_eq!(commands.enables(), 0);
    assert_eq!(commands.checks(), 2);
    let view = harness.state.podman_places.view(&row, &[]).unwrap();
    assert!(!view.usable && !view.refreshing, "{view:?}");
    assert_eq!(view.reason.as_deref(), Some(CHANGED_PLACE));
    assert!(view.lingering_command.is_none());
}

/// A stale button must not act across host entries or restarts. The target is the only identity the GUI gets, and
/// the route refuses to interpret a body carrying anything else, even alongside a valid target.
#[farhelm_testtrace::test]
async fn the_button_uses_only_an_opaque_target_for_this_entry_and_helm() {
    let commands = AccountHost::reading(Reading::Says("dev\nno\n"));
    let (harness, row) = checked_helm(&commands).await;
    let places = &harness.state.podman_places;
    let view = places.view(&row, &[]).unwrap();
    let identity = parse_place_identity(TEST_PLACE_IDENTITY).unwrap();
    let target = view.lingering_target.as_ref().unwrap();
    for json in [
        serde_json::json!(view),
        serde_json::json!(view.container_check()),
    ] {
        assert!(!json.to_string().contains(&identity.machine_id));
        assert!(json.get("uid").is_none() && json.get("machine_id").is_none());
        assert_eq!(json["lingering_target"], *target);
    }
    let (status, _) = post(
        &harness,
        row.id,
        serde_json::json!({"target": target, "other": true}),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    for wrong in [
        places.lingering_target(row.id + 1, &identity),
        PodmanPlaces::with_commands(commands.clone()).lingering_target(row.id, &identity),
    ] {
        assert_ne!(wrong, *target);
        let (status, body) = post(&harness, row.id, serde_json::json!({"target": wrong})).await;
        assert_eq!(status, StatusCode::CONFLICT, "{body}");
    }
    assert_eq!(commands.enables(), 0);
}

/// A host that does not answer gets the user a reply in time, and a success after that still clears the warning.
///
/// Why it matters: the app's connection resets when a command stays unanswered for 30 seconds (R-JC44E), and the host
/// may have made the change although nobody was waiting any more. Specified, with the clock paused: the press answers
/// 504 at `HOST_REPLY_BOUND` saying that the host did not answer; when the host then succeeds, a new check shows no
/// command.
#[farhelm_testtrace::test]
async fn a_silent_host_is_answered_at_the_bound_and_a_late_success_clears_the_warning() {
    let commands = AccountHost::reading(Reading::Says("dev\nno\n"));
    let (harness, row) = checked_helm(&commands).await;
    *commands.hold.lock().unwrap() = Some(Step::Enable);
    // Only now: the harness settles its hosts on real time.
    tokio::time::pause();
    let started = tokio::time::Instant::now();
    let (status, body) = rest_harness::within_reply_bound(press(&harness, &row)).await;
    rest_harness::assert_answered_at_reply_bound(started.elapsed(), "the press");
    assert_eq!(status, StatusCode::GATEWAY_TIMEOUT, "{body}");
    assert!(body.contains("did not answer within 20 seconds"), "{body}");
    assert_eq!(commands.enables(), 1, "premise: the request was sent");
    let view = harness.state.podman_places.view(&row, &[]).unwrap();
    assert_eq!(view.lingering_command.as_deref(), Some(DEV_COMMAND));
    tokio::time::resume();

    commands.release.notify_one();
    settled(&harness, &row, |view| view.lingering_command.is_none()).await;
    assert_eq!(commands.enables(), 1);
}

/// When the request itself runs out of time, the host is asked what it did.
///
/// Why it matters: ending the command does not take the request back, so the host may have turned lingering on although
/// nobody heard its answer. A later check can confirm what happened. Specified: with
/// the request unanswered until its own bound and the setting on by then, a new check shows no command.
#[farhelm_testtrace::test]
async fn a_request_that_runs_out_of_time_is_followed_by_a_check() {
    let commands = AccountHost::reading(Reading::Says("dev\nno\n"));
    let (harness, row) = checked_helm(&commands).await;
    *commands.hold.lock().unwrap() = Some(Step::Enable);
    // Only now: the harness settles its hosts on real time.
    tokio::time::pause();
    let (status, body) = rest_harness::within_reply_bound(press(&harness, &row)).await;
    assert_eq!(status, StatusCode::GATEWAY_TIMEOUT, "{body}");
    assert_eq!(commands.enables(), 1, "premise: the request was sent");
    assert_eq!(commands.checks(), 1, "premise: nothing has checked since");
    *commands.reading.lock().unwrap() = Reading::Says("dev\nyes\n");
    tokio::time::advance(LINGERING_ENABLE_TIMEOUT).await;
    tokio::time::resume();

    settled(&harness, &row, |view| view.lingering_command.is_none()).await;
    assert_eq!(commands.checks(), 2);
}

/// Silence after a timeout is no proof of success. Even a failed check or unreadable identity in between must only
/// hide the warning while the host is unusable. A usable check with no reading restores it as unverified, with the
/// original command and target, until another check confirms the change.
#[farhelm_testtrace::test]
async fn an_unreadable_check_after_a_timeout_keeps_the_last_confirmed_warning() {
    let commands = AccountHost::reading(Reading::Says("dev\nno\n"));
    let (harness, row) = checked_helm(&commands).await;
    let target = harness
        .state
        .podman_places
        .view(&row, &[])
        .unwrap()
        .lingering_target
        .unwrap();
    *commands.hold.lock().unwrap() = Some(Step::Enable);
    tokio::time::pause();
    let (status, body) = rest_harness::within_reply_bound(press(&harness, &row)).await;
    assert_eq!(status, StatusCode::GATEWAY_TIMEOUT);
    assert!(body.contains("If the next check confirms it"), "{body}");
    assert_eq!(
        commands.enables(),
        1,
        "premise: the command reached the host"
    );
    *commands.reading.lock().unwrap() = Reading::Fails;
    tokio::time::advance(LINGERING_ENABLE_TIMEOUT).await;
    tokio::time::resume();

    let view = settled(&harness, &row, |view| {
        !view.refreshing && commands.checks() == 2
    })
    .await;
    let assert_retained = |view: ProbeView| {
        let check = view.container_check();
        assert!(check.usable && check.lingering_unverified, "{check:?}");
        assert_eq!(check.lingering_command.as_deref(), Some(DEV_COMMAND));
        assert_eq!(check.lingering_target.as_ref(), Some(&target));
    };
    assert_retained(view);
    for (unavailable, identity) in [(true, TEST_PLACE_IDENTITY), (false, "unreadable")] {
        *commands.unavailable.lock().unwrap() = unavailable;
        *commands.identity.lock().unwrap() = identity;
        let hidden = recheck(&harness, &row).await;
        assert!(!hidden.usable && hidden.reason.is_some());
        assert!(hidden.lingering_command.is_none() && hidden.lingering_target.is_none());
        *commands.unavailable.lock().unwrap() = false;
        *commands.identity.lock().unwrap() = TEST_PLACE_IDENTITY;
        assert_retained(recheck(&harness, &row).await);
    }
    *commands.reading.lock().unwrap() = Reading::Says("dev\nyes\n");
    let clear = recheck(&harness, &row).await;
    assert!(clear.usable && !clear.lingering_unverified && clear.lingering_command.is_none());
    *commands.reading.lock().unwrap() = Reading::Fails;
    assert!(recheck(&harness, &row).await.lingering_command.is_none());
}

/// A check that was already running when lingering was turned on does not get the last word.
///
/// Why it matters: opening New session starts a check, so one often runs while the user presses the button. It may have
/// read "off" a moment earlier, and a request for another check only joins it, so the warning would stay up after a
/// success until the next Refresh. Specified: with a check held after its lingering read, a press succeeds; once the
/// held check has ended, one more check runs and the command is gone.
#[farhelm_testtrace::test]
async fn a_check_that_read_the_old_setting_is_followed_by_another() {
    let commands = AccountHost::reading(Reading::Says("dev\nno\n"));
    let (harness, row) = checked_helm(&commands).await;
    *commands.hold.lock().unwrap() = Some(Step::Identity);
    let places = &harness.state.podman_places;
    places.refresh(harness.store.clone(), row.id).await.unwrap();
    tokio::time::timeout(SETTLES, commands.entered.notified())
        .await
        .expect("the second check reaches its last command, where it is held");
    assert_eq!(
        commands.positions(LINGERING_READ).len(),
        2,
        "premise: the held check has already read the setting"
    );

    let (status, body) = press(&harness, &row).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    let view = places.view(&row, &[]).unwrap();
    assert!(view.refreshing, "premise: the held check still runs");
    commands.release.notify_one();
    let view = settled(&harness, &row, |view| view.lingering_command.is_none()).await;
    assert!(view.usable, "{view:?}");
    assert_eq!(commands.checks(), 3);
}
