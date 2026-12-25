//! The remote Mac's launchd job and uninstall shell contracts.
//!
//! These builders contain no transport or plan authority. Callers freeze the SSH
//! user's `user/<uid>` domain and the installation's paths before confirmation,
//! then execute the resulting script with the ordinary bounded SSH runner.

use std::path::Path;
use std::time::Duration;

use super::backend::{BackendFailure, path_text, shell_path};
use crate::ssh::shell_quote;

/// How long launchd lets a stopping supervisor run after SIGTERM before it
/// SIGKILLs it (the plist's `ExitTimeOut`).
///
/// launchd's own default was measured at about five seconds (macOS 26 and
/// 27, over SSH, in the `user/<uid>` domain), which cuts the supervisor's
/// orderly stop short: closing output clients and checkpointing terminal
/// hosts may take ten seconds by design, then a few more for pending windows
/// and the final database checkpoint (`stop_in_order` in the supervisor). A
/// SIGKILL there loses the checkpoints, so the next supervisor replays more
/// output.
///
/// Sixty seconds is the most launchd allows: on both versions it records any
/// larger value (61, 90 and 300 were tried) as 60, and a job asking for 90
/// was killed 60 seconds after bootout. The Linux unit gets 90 seconds
/// ([`crate::units::SUPERVISOR_STOP_GRACE`], systemd's default); the Mac
/// gets as close to that as launchd permits, still several times the
/// orderly stop's design length. Measured on both versions, launchd honors
/// the key for `bootout` (20 seconds asked, 20 waited). launchd.plist(5)
/// ties the key to system shutdown as well, so a remote Mac's shutdown or
/// reboot may now wait for the supervisor's orderly stop too, as systemd
/// does on Linux; that effect was not measured.
pub(super) const SUPERVISOR_EXIT_TIMEOUT: Duration = Duration::from_secs(60);

/// How long [`bootout_job_sh`] waits for launchd to drop a booted-out job:
/// [`SUPERVISOR_EXIT_TIMEOUT`] plus margin, so that launchd's own SIGKILL
/// always comes first and the wait fails only if launchd itself misbehaves.
/// Callers that boot out a job size their SSH command bound with this.
pub(super) const BOOTOUT_WAIT: Duration =
    SUPERVISOR_EXIT_TIMEOUT.saturating_add(Duration::from_secs(15));

/// Render the foreground supervisor job without giving launchd its children.
///
/// `AbandonProcessGroup` is essential: terminal hosts must survive both a crash
/// and a replacement of the supervisor. The Background session type permits an
/// SSH-only user domain. `ExitTimeOut` gives the supervisor's orderly stop its
/// time ([`SUPERVISOR_EXIT_TIMEOUT`]); a job loaded from an older plist keeps
/// launchd's short default until an Update reloads it, and that Update's own
/// bootout still stops the old job under the old timeout. `/usr/bin/env`
/// removes session markers inherited by the user manager before the supervisor
/// starts; arguments are plist strings, never shell text. Shared-directory
/// permissions and plist installation belong to the plan, not this renderer.
pub(super) fn supervisor_plist(
    farhelm: &Path,
    state_dir: &Path,
    label: &str,
) -> Result<String, BackendFailure> {
    validate_label(label)?;
    let program = absolute_path(farhelm)?;
    let state = absolute_path(state_dir)?;
    let parent = farhelm
        .parent()
        .ok_or_else(|| BackendFailure::new("the supervisor program has no parent directory", ""))?;
    let path = format!(
        "{}:/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin",
        path_text(parent)?
    );
    let arguments = [
        "/usr/bin/env",
        "-u",
        "FARHELM_SESSION_ID",
        "-u",
        "FARHELM_AGENT_ID",
        "-u",
        "FARHELM_TAB_ID",
        &program,
        "supervisor",
        "run",
        "--state-dir",
        &state,
    ];
    let arguments = arguments
        .iter()
        .map(|argument| format!("        <string>{}</string>\n", xml_text(argument)))
        .collect::<String>();
    Ok(format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
<plist version=\"1.0\">\n<dict>\n\
    <key>Label</key><string>{}</string>\n\
    <key>ProgramArguments</key>\n    <array>\n{}    </array>\n\
    <key>EnvironmentVariables</key>\n    <dict>\n\
        <key>PATH</key><string>{}</string>\n    </dict>\n\
    <key>LimitLoadToSessionType</key><string>Background</string>\n\
    <key>RunAtLoad</key><true/>\n\
    <key>KeepAlive</key>\n    <dict>\n\
        <key>SuccessfulExit</key><false/>\n    </dict>\n\
    <key>AbandonProcessGroup</key><true/>\n\
    <key>ExitTimeOut</key><integer>{}</integer>\n\
</dict>\n</plist>\n",
        xml_text(label),
        arguments,
        xml_text(&path),
        SUPERVISOR_EXIT_TIMEOUT.as_secs(),
    ))
}

/// Start a known installation, reloading its registration only for Update.
///
/// A loaded job must name this plist before it can be left running or replaced.
/// Rewriting a plist does not change launchd's loaded configuration, so refresh
/// removes that registration before bootstrapping the new file. An ordinary
/// start asks an existing job to run without killing an already running process.
/// Discovery itself remains the caller's responsibility and precedes this action.
pub(super) fn start_script(
    domain: &str,
    label: &str,
    plist: &Path,
    refresh: bool,
) -> Result<String, BackendFailure> {
    absolute_path(plist)?;
    let mut script = job_inspection_script(domain, label)?;
    script.push_str(&format!("expected={}\n", shell_path(plist)?));
    // Only Update may unload the job, so an ordinary start never even defines
    // the function that would.
    if refresh {
        script.push_str(&bootout_job_sh());
    }
    script.push_str(
        r#"if [ "$active" = active ]; then
    loaded=$(readlink -f -- "$fragment") || exit 1
    planned=$(readlink -f -- "$expected") || exit 1
    if [ -z "$loaded" ] || [ "$loaded" != "$planned" ]; then
        printf '%s\n' "launchd job $job_target is loaded from $fragment, not $expected" >&2
        exit 1
    fi
"#,
    );
    if refresh {
        script.push_str(
            r#"    bootout_job || exit 1
else
    :
fi
launchctl bootstrap "$domain" "$expected" || exit 1
"#,
        );
    } else {
        script.push_str(
            r#"    launchctl kickstart "$job_target" || exit 1
else
    launchctl bootstrap "$domain" "$expected" || exit 1
fi
"#,
        );
    }
    Ok(script)
}

/// Remove the exact job, then confirm every terminal and agent host stopped
/// before cleanup.
///
/// The caller has already removed the plist and checked uninstall authority.
/// Hosts are stopped only once launchd no longer lists the job
/// ([`bootout_job_sh`]), which is after the supervisor process has exited.
/// Bootout alone deliberately preserves children; the installed command's exit
/// status 0 is the stable proof for hosts, and it ends both kinds. It runs
/// when either socket directory, `hosts` or `agents`, exists, so agent hosts
/// with no terminal host beside them are not left running. Only leftover
/// socket files are removed afterwards. A retry after lib removal succeeds
/// only if both directories are absent; permission errors, unsupported
/// commands and unexpected entries remain failures, and a lookup error on
/// either directory fails the step before `stop-terminal-hosts` runs (the job
/// is already booted out by then). Stdout is `absent`
/// only when neither the job nor either socket directory existed.
pub(super) fn stop_script(
    domain: &str,
    label: &str,
    farhelm_program: &Path,
    state_dir: &Path,
) -> Result<String, BackendFailure> {
    absolute_path(farhelm_program)?;
    absolute_path(state_dir)?;
    let mut script = job_inspection_script(domain, label)?;
    script.push_str(&format!(
        "farhelm={}\ndata={}\nhost_dirs='{} {}'\nterminal_dir='{}'\nchanged=no\npresent=\n",
        shell_path(farhelm_program)?,
        shell_path(state_dir)?,
        farhelm_common::terminal_hosts::HOSTS_DIR_NAME,
        farhelm_common::terminal_hosts::AGENTS_DIR_NAME,
        // The one directory `kinds` names terminal hosts for, from the same
        // constant as `host_dirs`, so the two can never disagree.
        farhelm_common::terminal_hosts::HOSTS_DIR_NAME,
    ));
    script.push_str(&bootout_job_sh());
    script.push_str(
        r#"if [ "$active" = active ]; then
    bootout_job || exit 1
    changed=yes
fi
# The directory names are fixed words, so `$host_dirs` and `$present`
# (those of them that exist) split safely unquoted.
for name in $host_dirs; do
    dir=$data/$name
    if inspection=$(/usr/bin/stat -f '%HT' "$dir" 2>&1); then
        present="$present $name"
    else
        case "$inspection" in
            "stat: $dir: stat: No such file or directory") ;;
            *) printf '%s\n' "$inspection" >&2; exit 1 ;;
        esac
    fi
done
kinds() {
    case "$1" in
        "$terminal_dir") what='terminal hosts'; one='terminal host' ;;
        *) what='agent hosts'; one='agent host' ;;
    esac
}
if [ -n "$present" ]; then
    if program=$(/usr/bin/stat -L -f '%HT' "$farhelm" 2>&1); then :; else
        case "$program" in
            "stat: $farhelm: stat: No such file or directory")
                for name in $present; do
                    kinds "$name"
                    dir=$data/$name
                    printf '%s\n' "$what may still be running: $dir exists, but $farhelm, which would stop them, is gone; end every process whose command line names a socket in $dir, remove $dir, and run uninstall again" >&2
                done ;;
            *) printf '%s\n' "$program" >&2 ;;
        esac
        exit 1
    fi
    if error=$("$farhelm" internal stop-terminal-hosts --state-dir "$data" 2>&1); then
        changed=yes
    else
        status=$?
        [ -z "$error" ] || printf '%s\n' "$error" >&2
        for name in $present; do
            kinds "$name"
            printf '%s\n' "$farhelm internal stop-terminal-hosts exited with status $status; $what in $data/$name may still be running" >&2
        done
        exit "$status"
    fi
    for name in $present; do
        kinds "$name"
        dir=$data/$name
        others=$(find "$dir" -mindepth 1 -maxdepth 1 ! -type s -print 2>&1) || {
            printf '%s\n' "$others" "cannot list $dir to remove what its stopped $what left" >&2
            exit 1
        }
        if [ -n "$others" ]; then
            printf '%s\n' "the $what stopped, but $dir holds entries that are not $one sockets, which uninstall does not remove; remove them and run uninstall again:" "$others" >&2
            exit 1
        fi
        removal=$(find "$dir" -mindepth 1 -maxdepth 1 -type s -exec rm -f -- {} \; 2>&1) || {
            printf '%s\n' "$removal" >&2
            exit 1
        }
        if error=$(rmdir -- "$dir" 2>&1); then :; else
            left=$(ls -A -- "$dir" 2>&1)
            printf '%s\n' "$error" "the $what stopped, but $dir could not be removed; left in it:" "$left" >&2
            exit 1
        fi
    done
fi
if [ "$changed" = no ]; then printf absent; fi
"#,
    );
    Ok(script)
}

/// Inspect launchd without confusing an unavailable manager with a missing job.
///
/// This fragment defines and runs `inspect_job`, leaving `active` (`active` or
/// `inactive`), `fragment` (the absolute loaded plist path or empty) and
/// `running_state` (the state directory the job's process was started with, or
/// empty) for the common uninstall response encoder. Loaded-but-idle jobs are
/// active because KeepAlive can start them again. Only the measured
/// missing-service diagnostic with status 113, after a successful domain print,
/// proves absence.
pub(super) fn job_inspection_script(domain: &str, label: &str) -> Result<String, BackendFailure> {
    let uid = validate_domain(domain)?;
    validate_label(label)?;
    let missing =
        format!("Bad request.\nCould not find service \"{label}\" in domain for uid: {uid}");
    Ok(format!(
        "export LC_ALL=C\ndomain={}\njob_target={}\nmissing_job={}\n{}inspect_job || exit 1\n",
        shell_quote(domain),
        shell_quote(&format!("{domain}/{label}")),
        shell_quote(&missing),
        JOB_INSPECTION_SH,
    ))
}

/// Read only the top-level fields; nested launchd diagnostics are not paths.
///
/// `running_state` is the argument after `--state-dir` in the `arguments`
/// block, and only for a job with a process. Not finding it never fails the
/// inspection: Update, the stop step and the wait after bootout run this too,
/// and to them an idle job is still a loaded one. Only uninstall planning
/// refuses when it is empty (R-Y1A56). `launchctl print` is a diagnostic whose
/// layout Apple does not promise, so the test on a real Mac
/// (`tests/macos_real_tests.rs`) is what shows that this reading holds.
///
/// A domain proof is repeated on every call, including after bootout. Unexpected
/// print errors and successful prints without exactly one path fail closed. The
/// loaded path remains in its original spelling for the shared uninstall path
/// resolver, which owns home-alias normalization and same-file checks.
const JOB_INSPECTION_SH: &str = r#"inspect_job() {
    if domain_output=$(launchctl print "$domain" 2>&1); then :; else
        printf '%s\n' "$domain_output" >&2
        return 1
    fi
    active=inactive
    fragment=''
    running_state=''
    if job_output=$(launchctl print "$job_target" 2>&1); then
        active=active
        paths=0
        job_pid=no
        in_arguments=no
        state_argument=unseen
        tab=$(printf '\t')
        while IFS= read -r line; do
            case "$line" in
                "$tab"'path = '*)
                    paths=$((paths + 1))
                    fragment=${line#"$tab"'path = '}
                    ;;
                "$tab"'pid = '[0-9]*) job_pid=yes ;;
                "$tab"'arguments = {') in_arguments=yes ;;
                "$tab"'}') in_arguments=no ;;
                "$tab$tab"*)
                    case "$in_arguments $state_argument" in
                        'yes unseen')
                            [ "$line" != "$tab$tab--state-dir" ] || state_argument=next ;;
                        'yes next')
                            running_state=${line#"$tab$tab"}
                            state_argument=read
                            ;;
                    esac
                    ;;
            esac
        done <<EOF_JOB
$job_output
EOF_JOB
        [ "$job_pid" = yes ] || running_state=''
        case "$fragment" in
            /*) ;;
            *) printf '%s\n' "cannot read the loaded plist path of launchd job $job_target" >&2; return 1 ;;
        esac
        if [ "$paths" != 1 ]; then
            printf '%s\n' "launchd job $job_target has an ambiguous loaded plist path" >&2
            return 1
        fi
    else
        status=$?
        if [ "$status" != 113 ] || [ "$job_output" != "$missing_job" ]; then
            printf '%s\n' "$job_output" "cannot inspect launchd job $job_target (status $status)" >&2
            return 1
        fi
    fi
}
"#;

/// Unload the inspected job and wait until launchd no longer lists it.
///
/// `launchctl bootout` does not wait for the job to go away. It sends SIGTERM
/// and returns within milliseconds, and launchd keeps listing the job (as
/// `state = SIGTERMed`) for a while after. Measured over SSH on macOS 26 and
/// 27 with a throwaway job, the job was still listed right after a successful
/// bootout in every probe, even when its process exited at once on SIGTERM,
/// and was gone 0.2 to 2.6 seconds later. A single check right after bootout
/// therefore failed the uninstall of a running supervisor on its first try;
/// Update runs the same sequence and was not observed separately.
///
/// launchd SIGKILLs a process still running when the job's `ExitTimeOut`
/// runs out, and the job disappears then (measured on macOS 26 and 27 with
/// launchd's default of about five seconds, 20 and the 60-second maximum).
/// The wait runs until [`BOOTOUT_WAIT`] has passed by the wall clock, which
/// outlasts [`SUPERVISOR_EXIT_TIMEOUT`], so it gives up only on a job launchd
/// itself fails to drop. A deadline rather than a poll count keeps the bound
/// independent of how long each poll takes; the clock is not monotonic, but a
/// step backwards only lengthens the wait into the SSH bound's slack, and a
/// large step forwards fails early into a retry. A job still listed at the
/// deadline, or an inspection failure on any poll, fails the step. A retry
/// then finds the job gone or boots it out again: a second bootout of a job
/// launchd is still removing returned 0 in the same probes.
///
/// Polls come every 0.2 seconds for the first ten, which covers the usual
/// case of a job gone within a few seconds without adding latency, then once
/// a second, so a supervisor that uses its whole grace costs about 70 polls
/// rather than 300. A job loaded from a plist without `ExitTimeOut` keeps
/// launchd's short default, so it is gone well inside this wait.
///
/// Requires the inspection fragment ([`job_inspection_script`]) earlier in
/// the same script, since it reuses `inspect_job`, `job_target` and `active`.
/// `date` and `sleep` are called by name so the unit tests can stand in for
/// the clock.
fn bootout_job_sh() -> String {
    let seconds = BOOTOUT_WAIT.as_secs();
    format!(
        r#"bootout_job() {{
    launchctl bootout "$job_target" || return 1
    now=$(date +%s) || return 1
    deadline=$((now + {seconds}))
    polls=0
    while :; do
        inspect_job || return 1
        [ "$active" = active ] || return 0
        now=$(date +%s) || return 1
        if [ "$now" -ge "$deadline" ]; then
            printf '%s\n' "launchd job $job_target is still loaded {seconds} seconds after bootout" >&2
            return 1
        fi
        polls=$((polls + 1))
        if [ "$polls" -le 10 ]; then sleep 0.2; else sleep 1; fi
    done
}}
"#
    )
}

/// A failed `mount` must stop both inspection and removal. Even a plausible
/// partial listing can omit a volume whose files `rm -rf` would delete.
///
/// macOS `mount` has no machine-readable `-p` mode. Its C-locale display uses
/// `source on path (options)`. An unrelated volume can have a name with the
/// same delimiters, so on success skip ambiguous lines. This can miss a
/// nested mount with such a name. Keep skipped lines silent to avoid
/// overflowing the caller's bounded command capture. Report matches on or
/// below the given path with the caller's trusted printf separator (`\0` or
/// `\n`).
pub(super) const MAC_MOUNT_POINTS_SH: &str = r#"mount_points() {
    mount_table=$(LC_ALL=C mount 2>/dev/null) || {
        printf '%s\n' 'cannot list mounted volumes. Check the mount command on the Mac and retry Uninstall, or use Remove in Hosts to stop using this host.' >&2
        return 1
    }
    while IFS= read -r mount_line; do
        case "$mount_line" in
            *' on '*' ('*')') ;;
            *) continue ;;
        esac
        mount_rest=${mount_line#*' on '}
        mount_source=${mount_line%%' on '*}
        mount_point=${mount_rest%%' ('*}
        mount_options=${mount_rest#*' ('}
        case "$mount_rest" in
            *' on '*) continue ;;
        esac
        case "$mount_source$mount_options" in
            *' ('*) continue ;;
        esac
        case "$mount_point" in
            /*) ;;
            *) continue ;;
        esac
        case "$mount_point" in
            "$1"|"$1"/*) printf "%s$2" "$mount_point" ;;
        esac
    done <<EOF_MOUNTS
$mount_table
EOF_MOUNTS
    return 0
}
"#;

/// Keep service targets within one explicit per-user domain, never a GUI alias.
fn validate_domain(domain: &str) -> Result<&str, BackendFailure> {
    let uid = domain.strip_prefix("user/").unwrap_or_default();
    if uid.is_empty()
        || !uid.bytes().all(|byte| byte.is_ascii_digit())
        || !uid
            .parse::<u32>()
            .is_ok_and(|value| value.to_string() == uid)
    {
        return Err(BackendFailure::new("invalid launchd user domain", ""));
    }
    Ok(uid)
}

/// Labels cross launchctl's service-target grammar as well as the shell boundary.
fn validate_label(label: &str) -> Result<(), BackendFailure> {
    if label.is_empty()
        || !label
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._-".contains(&byte))
    {
        return Err(BackendFailure::new("invalid launchd job label", ""));
    }
    Ok(())
}

/// The foreground command and cleanup CLI must never reinterpret relative paths.
fn absolute_path(path: &Path) -> Result<String, BackendFailure> {
    if !path.is_absolute() {
        return Err(BackendFailure::new(
            "launchd provisioning requires an absolute path",
            "",
        ));
    }
    path_text(path)
}

/// Escape plist text without applying shell or systemd argument quoting to argv.
fn xml_text(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::{fs, os::unix::fs::PermissionsExt, process::Output};

    /// Execute generated POSIX shell against owned tools, never the host manager.
    ///
    /// Child-only environment injection keeps tests independent of the runner's
    /// launchd, PATH and session markers. The command log distinguishes a refusal
    /// before mutation from an error raised after a destructive command ran.
    struct ShellFixture {
        directory: tempfile::TempDir,
    }

    impl ShellFixture {
        /// Allocate one private command namespace and log for this test case.
        fn new() -> Self {
            Self {
                directory: tempfile::tempdir().unwrap(),
            }
        }

        /// Install a stub whose argv is retained even when it fails deliberately.
        fn tool(&self, name: &str, body: &str) {
            let path = self.directory.path().join(name);
            fs::write(
                &path,
                format!("#!/bin/sh\nprintf '%s\\n' \"{name} $*\" >> \"$COMMAND_LOG\"\n{body}\n"),
            )
            .unwrap();
            fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
        }

        /// Make the domain and job answers independently controllable.
        fn launchctl(&self, domain_status: u8, job_status: u8, job_output: &str) {
            self.tool(
                "launchctl",
                &format!(
                    "if [ \"$2\" = user/501 ]; then printf '%s\\n' domain; exit {domain_status}; fi\n\
                     printf '%s\\n' {}\nexit {job_status}",
                    shell_quote(job_output)
                ),
            );
        }

        /// Only the spawned shell receives the fixture environment.
        fn run(&self, script: &str) -> Output {
            // Linux cannot execute BSD stat. Rewrite only its absolute path;
            // a bare stat must still reach PATH, where the test can reject it.
            let script = script.replace(
                "/usr/bin/stat",
                &shell_quote(self.directory.path().join("native-stat").to_str().unwrap()),
            );
            std::process::Command::new("/bin/sh")
                .args(["-c", &script])
                .env_clear()
                .env(
                    "PATH",
                    format!("{}:/usr/bin:/bin", self.directory.path().display()),
                )
                .env("COMMAND_LOG", self.directory.path().join("commands"))
                .output()
                .unwrap()
        }

        /// Retain the exact reached commands for assertions about mutation order.
        fn commands(&self) -> String {
            fs::read_to_string(self.directory.path().join("commands")).unwrap()
        }
    }

    /// The job must preserve children and pass paths as individual XML arguments.
    ///
    /// The whole text is compared because launchd accepts a job that lost most
    /// of these settings, and only the opt-in tests on a real Mac could notice
    /// some of the losses: `RunAtLoad` starts the supervisor at once, `PATH`
    /// covers Homebrew's programs as well as the system's, and
    /// `AbandonProcessGroup` keeps its terminals when it is replaced.
    /// `ExitTimeOut` is 60 because launchd records anything above
    /// that as 60, so a larger value would only misstate the grace the
    /// supervisor gets.
    #[test]
    fn plist_preserves_children_and_escapes_arguments() {
        let plist = supervisor_plist(
            Path::new("/owned/a & b/farhelm"),
            Path::new("/owned/state <one>"),
            "io.farhelm.test",
        )
        .unwrap();
        let expected = r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
<key>Label</key><string>io.farhelm.test</string>
<key>ProgramArguments</key>
    <array>
        <string>/usr/bin/env</string>
        <string>-u</string>
        <string>FARHELM_SESSION_ID</string>
        <string>-u</string>
        <string>FARHELM_AGENT_ID</string>
        <string>-u</string>
        <string>FARHELM_TAB_ID</string>
        <string>/owned/a &amp; b/farhelm</string>
        <string>supervisor</string>
        <string>run</string>
        <string>--state-dir</string>
        <string>/owned/state &lt;one&gt;</string>
    </array>
<key>EnvironmentVariables</key>
    <dict>
<key>PATH</key><string>/owned/a &amp; b:/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin</string>
    </dict>
<key>LimitLoadToSessionType</key><string>Background</string>
<key>RunAtLoad</key><true/>
<key>KeepAlive</key>
    <dict>
<key>SuccessfulExit</key><false/>
    </dict>
<key>AbandonProcessGroup</key><true/>
<key>ExitTimeOut</key><integer>60</integer>
</dict>
</plist>
"#;
        assert_eq!(plist, expected);
    }

    /// Invalid service targets must fail before a host command can be formed.
    #[test]
    fn builders_refuse_relative_paths_and_non_user_targets() {
        assert!(job_inspection_script("gui/501", "io.farhelm.test").is_err());
        assert!(job_inspection_script("user/0501", "io.farhelm.test").is_err());
        assert!(job_inspection_script("user/501", "foreign/job").is_err());
        assert!(
            start_script("user/501", "io.farhelm.test", Path::new("job.plist"), false).is_err()
        );
        assert!(supervisor_plist(Path::new("relative"), Path::new("/state"), "test").is_err());
    }

    /// Refresh must replace registration after checking the old loaded path.
    #[test]
    fn refresh_reloads_registration_without_killing_a_process_group() {
        let script = start_script(
            "user/501",
            "io.farhelm.test",
            Path::new("/owned/job's file.plist"),
            true,
        )
        .unwrap();
        let compare = script.find("[ \"$loaded\" != \"$planned\" ]").unwrap();
        let bootout = script.find("bootout_job || exit 1").unwrap();
        let bootstrap = script.find("launchctl bootstrap").unwrap();
        assert!(compare < bootout && bootout < bootstrap);
        assert!(!script.contains("kill "));
        assert!(!script.contains("launchctl disable"));
        let start = start_script(
            "user/501",
            "io.farhelm.test",
            Path::new("/owned/job.plist"),
            false,
        )
        .unwrap();
        assert!(
            !start.contains("bootout"),
            "an ordinary start must never unload the running job"
        );
    }

    /// Install a `launchctl` that keeps listing the job, as `state =
    /// SIGTERMed`, for `lingering` prints after bootout, then reports it
    /// missing with launchd's real status and diagnostic. This is what real
    /// launchd does: bootout returns before the job is gone (measured on
    /// macOS 26 and 27). `lingering = None` models a job that never goes away.
    /// `sleep` is stubbed so the wait costs nothing; every call is
    /// still logged, which lets tests count polls.
    fn lingering_launchctl(fixture: &ShellFixture, lingering: Option<u32>) {
        let state = fixture.directory.path().join("job-state");
        fs::write(&state, "loaded").unwrap();
        let limit = lingering.map_or_else(|| "never".to_owned(), |n| n.to_string());
        fixture.tool(
            "launchctl",
            &format!(
                r#"state={state}
case "$1 $2" in
    'print user/501') exit 0 ;;
    'print user/501/io.farhelm.test')
        case "$(cat "$state")" in
            loaded) printf 'job = {{\n\tpath = /owned/job.plist\n\tstate = running\n}}\n' ;;
            'lingering never'|'lingering '[1-9]*)
                left=$(cut -d' ' -f2 "$state")
                [ "$left" = never ] || echo "lingering $((left - 1))" > "$state"
                printf 'job = {{\n\tpath = /owned/job.plist\n\tstate = SIGTERMed\n}}\n' ;;
            *)
                echo gone > "$state"
                printf '%s\n' 'Bad request.' 'Could not find service "io.farhelm.test" in domain for uid: 501' >&2
                exit 113 ;;
        esac ;;
    'bootout user/501/io.farhelm.test') echo 'lingering {limit}' > "$state" ;;
    'bootstrap user/501') [ "$(cat "$state")" = gone ] || exit 90 ;;
    *) exit 92 ;;
esac"#,
                state = shell_path(&state).unwrap(),
            ),
        );
        fixture.tool("sleep", ":");
    }

    /// Update of a running Mac runs the same bootout as the uninstall that
    /// failed with "still loaded": bootout returns while launchd still lists
    /// the job, so refresh must keep inspecting and bootstrap only once the
    /// job is reported missing.
    #[test]
    fn refresh_waits_for_a_booted_out_job_to_disappear_before_bootstrap() {
        let fixture = ShellFixture::new();
        lingering_launchctl(&fixture, Some(3));
        fixture.tool("readlink", "printf '%s\\n' \"$3\"");
        let result = fixture.run(
            &start_script(
                "user/501",
                "io.farhelm.test",
                Path::new("/owned/job.plist"),
                true,
            )
            .unwrap(),
        );
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        let commands = fixture.commands();
        assert_eq!(commands.matches("sleep 0.2").count(), 3, "{commands}");
        assert!(
            commands.ends_with(
                "launchctl print user/501/io.farhelm.test\nlaunchctl bootstrap user/501 /owned/job.plist\n"
            ),
            "{commands}"
        );
    }

    /// Regression for the Mac uninstall step failing with "still loaded" on
    /// its first try: the stop must wait out a job launchd still lists after
    /// bootout and only then stop terminal hosts. The host-stop stub refuses
    /// unless launchd already reports the job missing, so a stop that ran
    /// early fails the test rather than passing on order of log lines alone.
    #[test]
    fn stop_waits_for_a_booted_out_job_to_disappear_before_stopping_hosts() {
        let fixture = ShellFixture::new();
        lingering_launchctl(&fixture, Some(2));
        fixture.tool("native-stat", "printf '%s\\n' Directory");
        fixture.tool(
            "farhelm",
            &format!(
                "[ \"$(cat {})\" = gone ] || exit 93",
                shell_path(&fixture.directory.path().join("job-state")).unwrap()
            ),
        );
        fixture.tool("find", ":");
        fixture.tool("rmdir", ":");
        let result = fixture.run(
            &stop_script(
                "user/501",
                "io.farhelm.test",
                &fixture.directory.path().join("farhelm"),
                Path::new("/owned/state"),
            )
            .unwrap(),
        );
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        // A job that was there is a change, never `absent`.
        assert!(result.stdout.is_empty());
        let commands = fixture.commands();
        assert_eq!(commands.matches("sleep 0.2").count(), 2, "{commands}");
        assert_eq!(commands.matches("launchctl bootout").count(), 1);
        let last_print = commands
            .rfind("launchctl print user/501/io.farhelm.test")
            .unwrap();
        let host_stop = commands
            .find("farhelm internal stop-terminal-hosts")
            .expect("the terminal hosts were never stopped");
        assert!(last_print < host_stop, "{commands}");
    }

    /// An inspection failure while waiting fails the step at once: a launchd
    /// domain that stops answering is not evidence the job is gone, so
    /// neither script may go on to bootstrap or stop terminal hosts.
    #[test]
    fn an_inspection_failure_while_waiting_fails_without_continuing() {
        for refresh in [false, true] {
            let fixture = ShellFixture::new();
            let booted = fixture.directory.path().join("booted");
            fixture.tool(
                "launchctl",
                &format!(
                    r#"booted={}
case "$1 $2" in
    'print user/501')
        [ ! -e "$booted" ] || {{ printf '%s\n' 'domain unavailable' >&2; exit 5; }} ;;
    'print user/501/io.farhelm.test') printf 'job = {{\n\tpath = /owned/job.plist\n}}\n' ;;
    'bootout user/501/io.farhelm.test') : > "$booted" ;;
    *) exit 92 ;;
esac"#,
                    shell_path(&booted).unwrap()
                ),
            );
            fixture.tool("sleep", ":");
            fixture.tool("readlink", "printf '%s\\n' \"$3\"");
            fixture.tool("native-stat", "exit 99");
            let script = if refresh {
                start_script(
                    "user/501",
                    "io.farhelm.test",
                    Path::new("/owned/job.plist"),
                    true,
                )
            } else {
                stop_script(
                    "user/501",
                    "io.farhelm.test",
                    Path::new("/owned/lib/farhelm"),
                    Path::new("/owned/state"),
                )
            }
            .unwrap();
            let result = fixture.run(&script);
            assert_eq!(result.status.code(), Some(1), "refresh={refresh}");
            assert!(
                String::from_utf8_lossy(&result.stderr).contains("domain unavailable"),
                "refresh={refresh}"
            );
            let commands = fixture.commands();
            assert!(booted.exists(), "refresh={refresh}: bootout never ran");
            assert!(!commands.contains("sleep"), "refresh={refresh}");
            assert!(!commands.contains("bootstrap"), "refresh={refresh}");
            assert!(!commands.contains("native-stat"), "refresh={refresh}");
        }
    }

    /// The wait is bounded by the clock: a job launchd keeps listing fails the
    /// step with a diagnostic naming [`BOOTOUT_WAIT`] once that much time has
    /// passed since bootout, and nothing after bootout (terminal hosts,
    /// bootstrap) runs. A stub `date` advances five seconds per call, so the
    /// deadline falls on the fifteenth poll; that also shows the backoff (ten
    /// short sleeps, then one-second ones) without a real 75-second wait.
    #[test]
    fn a_job_that_never_disappears_fails_after_the_bounded_wait() {
        assert_eq!(
            BOOTOUT_WAIT,
            Duration::from_secs(75),
            "the counts below assume it"
        );
        for refresh in [false, true] {
            let fixture = ShellFixture::new();
            lingering_launchctl(&fixture, None);
            let clock = fixture.directory.path().join("clock");
            fs::write(&clock, "0").unwrap();
            fixture.tool(
                "date",
                &format!(
                    "clock={}\nnow=$(cat \"$clock\")\necho $((now + 5)) > \"$clock\"\nprintf '%s\\n' \"$now\"",
                    shell_path(&clock).unwrap()
                ),
            );
            fixture.tool("readlink", "printf '%s\\n' \"$3\"");
            fixture.tool("native-stat", "exit 99");
            let script = if refresh {
                start_script(
                    "user/501",
                    "io.farhelm.test",
                    Path::new("/owned/job.plist"),
                    true,
                )
            } else {
                stop_script(
                    "user/501",
                    "io.farhelm.test",
                    Path::new("/owned/lib/farhelm"),
                    Path::new("/owned/state"),
                )
            }
            .unwrap();
            let result = fixture.run(&script);
            assert_eq!(result.status.code(), Some(1), "refresh={refresh}");
            assert!(
                String::from_utf8_lossy(&result.stderr)
                    .contains("is still loaded 75 seconds after bootout"),
                "refresh={refresh}: {}",
                String::from_utf8_lossy(&result.stderr)
            );
            let commands = fixture.commands();
            // The deadline is 0 + 75; polls read 5, 10, ... 75, and the one
            // reading 75 fails before sleeping.
            assert_eq!(
                commands
                    .matches("launchctl print user/501/io.farhelm.test")
                    .count(),
                16,
                "refresh={refresh}: the first inspection plus 15 polls"
            );
            // Epoch seconds: `%S` would wrap every minute and break the deadline.
            assert!(commands.contains("date +%s\n"), "refresh={refresh}");
            assert_eq!(
                commands.matches("sleep 0.2").count(),
                10,
                "refresh={refresh}"
            );
            assert_eq!(commands.matches("sleep 1").count(), 4, "refresh={refresh}");
            assert!(!commands.contains("bootstrap"), "refresh={refresh}");
            assert!(!commands.contains("native-stat"), "refresh={refresh}");
        }
    }

    /// A failed print is absence only for the measured status and diagnostic.
    #[test]
    fn inspection_distinguishes_absence_from_manager_and_protocol_failures() {
        let missing =
            "Bad request.\nCould not find service \"io.farhelm.test\" in domain for uid: 501";
        for (domain_status, job_status, output, succeeds) in [
            (0, 113, missing, true),
            (0, 1, missing, false),
            (0, 113, "permission denied", false),
            (1, 113, missing, false),
            (0, 0, "job = {\n\tstate = waiting\n}", false),
        ] {
            let fixture = ShellFixture::new();
            fixture.launchctl(domain_status, job_status, output);
            let script = job_inspection_script("user/501", "io.farhelm.test").unwrap()
                + "printf '%s|%s' \"$active\" \"$fragment\"\n";
            let result = fixture.run(&script);
            assert_eq!(
                result.status.success(),
                succeeds,
                "domain={domain_status}, job={job_status}, stderr={}",
                String::from_utf8_lossy(&result.stderr),
            );
            if succeeds {
                assert_eq!(result.stdout, b"inactive|");
            }
            if domain_status != 0 {
                assert_eq!(fixture.commands(), "launchctl print user/501\n");
            }
        }
    }

    /// An idle loaded job can restart; its path must still constrain uninstall.
    #[test]
    fn inspection_keeps_idle_jobs_active_and_preserves_path_spaces() {
        let fixture = ShellFixture::new();
        fixture.launchctl(
            0,
            0,
            "job = {\n\tpath = /owned/Launch Agents/job.plist\n\tstate = waiting\n}",
        );
        let script = job_inspection_script("user/501", "io.farhelm.test").unwrap()
            + "printf '%s|%s' \"$active\" \"$fragment\"\n";
        let result = fixture.run(&script);
        assert!(result.status.success());
        assert_eq!(result.stdout, b"active|/owned/Launch Agents/job.plist");
    }

    /// Uninstall tells the service's supervisor from the connected one by the
    /// folder in the job's `arguments`; the Update and stop scripts run the
    /// same inspection and need no folder at all.
    ///
    /// Spec: the argument after the first `--state-dir` in the job's own
    /// `arguments` block is the folder, spaces included, and only while the
    /// job has a process. A job without a process, without the block or
    /// without that argument still inspects as active with its plist path,
    /// and with an empty folder (R-Y1A56, R-C8FF5).
    ///
    /// The samples follow launchctl's layout from knowledge of the tool; the
    /// test on a real Mac is what checks it.
    #[test]
    fn inspection_reads_the_running_jobs_state_directory() {
        const PATH: &str = "\tpath = /owned/job.plist\n";
        const PID: &str = "\tpid = 4242\n";
        const ARGUMENTS: &str = "\targuments = {\n\t\t/owned/farhelm\n\t\tsupervisor\n\t\trun\n\t\t\
                                 --state-dir\n\t\t/owned/state folder\n\t}\n";
        // The same words in another block are not the job's arguments.
        const ENVIRONMENT: &str = "\tenvironment = {\n\t\t--state-dir\n\t\t/foreign/state\n\t}\n";
        for (what, body, folder) in [
            (
                "a running job",
                format!("{PATH}{ENVIRONMENT}{ARGUMENTS}{ENVIRONMENT}{PID}"),
                "/owned/state folder",
            ),
            ("no process", format!("{PATH}{ARGUMENTS}"), ""),
            (
                "no arguments block",
                format!("{PATH}{ENVIRONMENT}{PID}"),
                "",
            ),
            (
                "no folder argument",
                format!("{PATH}\targuments = {{\n\t\t/owned/farhelm\n\t}}\n{ENVIRONMENT}{PID}"),
                "",
            ),
        ] {
            let fixture = ShellFixture::new();
            fixture.launchctl(0, 0, &format!("job = {{\n{body}}}"));
            let script = job_inspection_script("user/501", "io.farhelm.test").unwrap()
                + "printf '%s|%s|%s' \"$active\" \"$fragment\" \"$running_state\"\n";
            let result = fixture.run(&script);
            assert!(result.status.success(), "{what}");
            assert_eq!(
                String::from_utf8_lossy(&result.stdout),
                format!("active|/owned/job.plist|{folder}"),
                "{what}"
            );
        }
    }

    /// Refresh must not boot out a same-label job loaded from another plist.
    #[test]
    fn refresh_refuses_a_foreign_loaded_plist_before_mutation() {
        let fixture = ShellFixture::new();
        fixture.launchctl(0, 0, "job = {\n\tpath = /foreign/job.plist\n}");
        fixture.tool("readlink", "printf '%s\\n' \"$3\"");
        let result = fixture.run(
            &start_script(
                "user/501",
                "io.farhelm.test",
                Path::new("/owned/job.plist"),
                true,
            )
            .unwrap(),
        );
        assert!(!result.status.success());
        assert!(String::from_utf8_lossy(&result.stderr).contains("loaded from"));
        let commands = fixture.commands();
        assert!(!commands.contains("launchctl bootout"));
        assert!(!commands.contains("launchctl bootstrap"));
    }

    /// Replacing a registration must observe its removal before bootstrapping.
    #[test]
    fn refresh_boots_out_then_bootstraps_only_after_verified_absence() {
        let fixture = ShellFixture::new();
        let loaded = fixture.directory.path().join("loaded");
        fs::write(&loaded, "").unwrap();
        fixture.tool(
            "launchctl",
            &format!(
                r#"loaded={}
case "$1 $2" in
    'print user/501') exit 0 ;;
    'print user/501/io.farhelm.test')
        if [ -f "$loaded" ]; then
            printf 'job = {{\n\tpath = /owned/job.plist\n}}\n'
        else
            printf '%s\n' 'Bad request.' 'Could not find service "io.farhelm.test" in domain for uid: 501' >&2
            exit 113
        fi ;;
    'bootout user/501/io.farhelm.test') rm "$loaded" ;;
    'bootstrap user/501')
        [ ! -e "$loaded" ] || exit 90
        [ "$3" = /owned/job.plist ] || exit 91
        : > "$loaded" ;;
    *) exit 92 ;;
esac"#,
                shell_path(&loaded).unwrap()
            ),
        );
        fixture.tool("readlink", "printf '%s\\n' \"$3\"");
        let result = fixture.run(
            &start_script(
                "user/501",
                "io.farhelm.test",
                Path::new("/owned/job.plist"),
                true,
            )
            .unwrap(),
        );
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        assert!(loaded.exists(), "the replacement job was never registered");
        let commands = fixture.commands();
        assert!(commands.ends_with(
            "launchctl bootout user/501/io.farhelm.test\nlaunchctl print user/501\nlaunchctl print user/501/io.farhelm.test\nlaunchctl bootstrap user/501 /owned/job.plist\n"
        ));
    }

    /// Command status 2 must retain hosts even if an older binary knows no verb.
    #[test]
    fn stop_refuses_an_unsupported_host_stop_before_socket_cleanup() {
        let fixture = ShellFixture::new();
        fixture.launchctl(
            0,
            113,
            "Bad request.\nCould not find service \"io.farhelm.test\" in domain for uid: 501",
        );
        fixture.tool("native-stat", "printf '%s\\n' Directory");
        fixture.tool("stat", "exit 91");
        fixture.tool("farhelm", "printf '%s\\n' 'unknown subcommand' >&2; exit 2");
        fixture.tool("find", "exit 99");
        let result = fixture.run(
            &stop_script(
                "user/501",
                "io.farhelm.test",
                &fixture.directory.path().join("farhelm"),
                Path::new("/owned/state"),
            )
            .unwrap(),
        );
        assert_eq!(result.status.code(), Some(2));
        assert!(!fixture.commands().contains("find "));
        assert!(String::from_utf8_lossy(&result.stderr).contains("unknown subcommand"));
    }

    /// A stand-in for macOS's `stat` that answers by the path it is asked
    /// about (its last argument): `Directory` for a path `answers` gives,
    /// and otherwise BSD stat's own missing-path diagnostic for that path.
    /// Path-aware because the stop script looks up `hosts`, `agents` and the
    /// `farhelm` separately, and a diagnostic naming the wrong path is not
    /// absence.
    fn path_aware_stat(answers: &[(&str, &str)]) -> String {
        let mut cases = String::new();
        for (path, answer) in answers {
            cases.push_str(&format!("    {}) {answer} ;;\n", shell_quote(path)));
        }
        format!(
            "for path; do :; done\ncase \"$path\" in\n{cases}    *) printf 'stat: %s: stat: No such file or directory\\n' \"$path\" >&2; exit 1 ;;\nesac"
        )
    }

    /// A lib-gone retry may skip the command only when both socket
    /// directories are positively missing; a denied lookup of either keeps
    /// the host.
    ///
    /// Why: the retry after the lib removal has no `farhelm` to stop hosts
    /// with, so skipping on anything less than proof that neither `hosts`
    /// nor `agents` exists could leave hosts running with their install
    /// gone. Spec: with the other directory missing, a lookup of `hosts` or
    /// of `agents` that fails with "No such file or directory" lets the step
    /// succeed as `absent`; one that fails with "Permission denied" fails
    /// it; neither runs the host stop.
    #[test]
    fn stop_retry_distinguishes_missing_hosts_from_a_denied_lookup() {
        for dir in ["hosts", "agents"] {
            for (message, succeeds) in [
                ("No such file or directory", true),
                ("Permission denied", false),
            ] {
                let fixture = ShellFixture::new();
                fixture.launchctl(
                    0,
                    113,
                    "Bad request.\nCould not find service \"io.farhelm.test\" in domain for uid: 501",
                );
                let path = format!("/owned/state/{dir}");
                let answer = format!(
                    "printf '%s\\n' {} >&2; exit 1",
                    shell_quote(&format!("stat: {path}: stat: {message}"))
                );
                fixture.tool("native-stat", &path_aware_stat(&[(&path, &answer)]));
                let result = fixture.run(
                    &stop_script(
                        "user/501",
                        "io.farhelm.test",
                        Path::new("/owned/lib/farhelm"),
                        Path::new("/owned/state"),
                    )
                    .unwrap(),
                );
                assert_eq!(result.status.success(), succeeds, "{dir}: {message}");
                if succeeds {
                    assert_eq!(result.stdout, b"absent", "{dir}");
                }
                assert!(
                    !fixture.commands().contains("internal stop-terminal-hosts"),
                    "{dir}: {message}"
                );
            }
        }
    }

    /// An `agents` directory alone runs the host stop and is cleaned up
    /// after it, and with its `farhelm` gone fails with a way to end the
    /// agent hosts by hand.
    ///
    /// Why: agent hosts outlive their supervisor like terminal hosts, and a
    /// state directory may hold only agent hosts; an uninstall that keyed
    /// the stop on `hosts` alone would leave them running and remove their
    /// install (R-D9RM5, R-8TA7N). Spec: with `agents` a directory and
    /// `hosts` missing, the step runs `farhelm internal stop-terminal-hosts
    /// --state-dir /owned/state`, then removes `/owned/state/agents` (and
    /// never touches `hosts`), and succeeds as a change; with the
    /// `farhelm` missing as well, it fails without running it, saying agent
    /// hosts may still be running in `/owned/state/agents`.
    #[test]
    fn an_agents_directory_alone_runs_the_host_stop() {
        let fixture = ShellFixture::new();
        fixture.launchctl(
            0,
            113,
            "Bad request.\nCould not find service \"io.farhelm.test\" in domain for uid: 501",
        );
        let farhelm = fixture.directory.path().join("farhelm");
        let farhelm_path = farhelm.to_str().unwrap().to_owned();
        fixture.tool(
            "native-stat",
            &path_aware_stat(&[
                ("/owned/state/agents", "printf '%s\\n' Directory"),
                (&farhelm_path, "printf '%s\\n' 'Regular File'"),
            ]),
        );
        fixture.tool("farhelm", ":");
        fixture.tool("find", ":");
        fixture.tool("rmdir", ":");
        let result = fixture.run(
            &stop_script(
                "user/501",
                "io.farhelm.test",
                &farhelm,
                Path::new("/owned/state"),
            )
            .unwrap(),
        );
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        assert!(result.stdout.is_empty(), "a host stop is a change");
        let commands = fixture.commands();
        let host_stop = commands
            .find("farhelm internal stop-terminal-hosts --state-dir /owned/state\n")
            .expect("the agent hosts were never stopped");
        let removal = commands
            .find("rmdir -- /owned/state/agents\n")
            .expect("agents was never removed");
        assert!(host_stop < removal, "{commands}");
        assert!(
            !commands.contains("find /owned/state/hosts")
                && !commands.contains("rmdir -- /owned/state/hosts"),
            "{commands}"
        );

        let fixture = ShellFixture::new();
        fixture.launchctl(
            0,
            113,
            "Bad request.\nCould not find service \"io.farhelm.test\" in domain for uid: 501",
        );
        fixture.tool(
            "native-stat",
            &path_aware_stat(&[("/owned/state/agents", "printf '%s\\n' Directory")]),
        );
        let result = fixture.run(
            &stop_script(
                "user/501",
                "io.farhelm.test",
                Path::new("/owned/lib/farhelm"),
                Path::new("/owned/state"),
            )
            .unwrap(),
        );
        assert_eq!(result.status.code(), Some(1));
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert!(
            stderr.contains(
                "agent hosts may still be running: /owned/state/agents exists, but /owned/lib/farhelm"
            ),
            "{stderr}"
        );
        assert!(!fixture.commands().contains("internal stop-terminal-hosts"));
    }

    /// The stop script names each socket directory's hosts by their kind:
    /// terminal hosts for the terminal hosts' directory, agent hosts for the
    /// other.
    ///
    /// Why: the script tells the kinds apart by comparing a directory's name
    /// with the terminal hosts' directory name, which it gets from the same
    /// constant as the list of directories it looks at; a hard-coded name
    /// there could drift from that constant and call terminal hosts agent
    /// hosts in the one message that tells a person what may still run.
    /// Spec: with both `hosts` and `agents` present and the `farhelm` that
    /// would stop them missing, the step fails without running the host stop,
    /// saying terminal hosts may still be running in `/owned/state/hosts` and
    /// agent hosts in `/owned/state/agents`.
    #[test]
    fn each_socket_directory_is_named_by_its_kind_of_host() {
        let fixture = ShellFixture::new();
        fixture.launchctl(
            0,
            113,
            "Bad request.\nCould not find service \"io.farhelm.test\" in domain for uid: 501",
        );
        fixture.tool(
            "native-stat",
            &path_aware_stat(&[
                ("/owned/state/hosts", "printf '%s\\n' Directory"),
                ("/owned/state/agents", "printf '%s\\n' Directory"),
            ]),
        );
        let result = fixture.run(
            &stop_script(
                "user/501",
                "io.farhelm.test",
                Path::new("/owned/lib/farhelm"),
                Path::new("/owned/state"),
            )
            .unwrap(),
        );
        assert_eq!(result.status.code(), Some(1));
        let stderr = String::from_utf8_lossy(&result.stderr);
        for expected in [
            "terminal hosts may still be running: /owned/state/hosts exists",
            "agent hosts may still be running: /owned/state/agents exists",
        ] {
            assert!(stderr.contains(expected), "{stderr}");
        }
        assert!(!fixture.commands().contains("internal stop-terminal-hosts"));
    }

    /// A successful listing may contain unrelated volumes whose names confuse
    /// the parser. Skip those lines without losing ordinary spaces or hiding a
    /// clear match elsewhere in the listing.
    #[test]
    fn mount_guard_preserves_spaces_and_skips_ambiguous_lines() {
        for (table, expected) in [
            (
                "disk on /owned/lib (apfs, local)\nother on /owned/lib/nested mount (apfs)\nthird on /owned/library (apfs)",
                "/owned/lib\0/owned/lib/nested mount\0",
            ),
            ("source on name on /owned/lib/nested (apfs)", ""),
            ("disk on /owned/lib/odd (name (apfs)", ""),
            ("disk on /owned/lib/new\nline (apfs)", ""),
            ("disk on /Volumes/Backup (old) (apfs)", ""),
            ("disk on /Volumes/Backup on old (apfs)", ""),
            ("unparsable", ""),
            ("disk on relative/path (apfs)", ""),
            ("", ""),
            (
                "unparsable\ndisk on /owned/lib/nested (apfs)\nlast line skipped",
                "/owned/lib/nested\0",
            ),
        ] {
            let fixture = ShellFixture::new();
            fixture.tool("mount", &format!("printf '%s\\n' {}", shell_quote(table)));
            let result =
                fixture.run(&(MAC_MOUNT_POINTS_SH.to_owned() + "mount_points /owned/lib '\\0'\n"));
            assert!(result.status.success(), "table: {table:?}");
            assert_eq!(result.stdout, expected.as_bytes(), "table: {table:?}");
            assert!(result.stderr.is_empty(), "table: {table:?}");
            assert_eq!(fixture.commands(), "mount \n");
        }
    }

    /// Even a plausible mount line can be part of a failed listing. Both callers
    /// need the failure status, with no partial result or raw tool diagnostic.
    #[test]
    fn mount_guard_refuses_a_failed_read_before_parsing_partial_output() {
        let fixture = ShellFixture::new();
        fixture.tool(
            "mount",
            "printf '%s\\n' 'disk on /owned/lib/nested (apfs)'; printf '%s\\n' 'mount failed' >&2; exit 1",
        );
        let result =
            fixture.run(&(MAC_MOUNT_POINTS_SH.to_owned() + "mount_points /owned/lib '\\0'\n"));
        assert!(!result.status.success());
        assert!(result.stdout.is_empty());
        let error = String::from_utf8_lossy(&result.stderr);
        assert!(error.contains("cannot list mounted volumes"), "{error}");
        assert!(!error.contains("mount failed"), "{error}");
        assert_eq!(fixture.commands(), "mount \n");
    }
}
