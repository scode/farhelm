//! The locked install core, in process, against a temporary home.
//!
//! The shell harness (`scripts/test-install-sh.sh`) runs the real script and
//! the real binary end to end; what only an in-process test can do is stop a
//! run after each step of the write order (no kill switch exists in the
//! shipped program) and move the app away in the middle of a run, which is
//! what these tests add.

use super::*;
use crate::installation::{COMPAT_LOCK_FOLDER, InstallState, OwnershipRecord, RECORD_FILE};
use std::path::{Path, PathBuf};

/// Keep installation mechanics independent of the release's mutable floor.
/// This shadows the glob import deliberately: broad fixtures use historical
/// versions, while floor-policy tests call `install_with_floor` with their own
/// explicit boundary. A future floor raise must not change either test's role.
fn install(request: &InstallRequest, hook: StepHook<'_>) -> Result<Installed, Refusal> {
    super::install_with_floor(request, "0.0.0", hook)
}

/// The inode of `path`, as `install.sh` hands it over to vouch for an
/// older app (`InstallRequest::replace_legacy_bundle`).
fn inode(path: &Path) -> u64 {
    use std::os::unix::fs::MetadataExt as _;
    std::fs::symlink_metadata(path).expect("inode").ino()
}

/// A temporary home with `Applications/` and `.local/bin/`, and a staging
/// folder per version holding what the script would stage.
struct Home {
    root: tempfile::TempDir,
}

impl Home {
    fn new() -> Self {
        let root = tempfile::tempdir().expect("temp home");
        std::fs::create_dir_all(root.path().join(".local/bin")).unwrap();
        Self { root }
    }

    fn path(&self) -> &Path {
        self.root.path()
    }

    fn app(&self) -> PathBuf {
        self.path().join("Applications").join(APP_NAME)
    }

    /// Stage version `v`'s files; each one's contents names the version, so
    /// a test can tell which release a file came from.
    fn stage(&self, v: &str) -> PathBuf {
        let staging = self.path().join(format!("staging-{v}"));
        std::fs::create_dir_all(&staging).unwrap();
        for (name, text) in [
            ("farhelm", format!("farhelm {v}\n")),
            ("farhelm-desktop", format!("farhelm-desktop {v}\n")),
            ("Farhelm.icns", format!("icns {v}\n")),
            ("forwarder", "#!/bin/sh\n# forwarder\n".to_string()),
            ("Info.plist", format!("plist {v}\n")),
        ] {
            std::fs::write(staging.join(name), text).unwrap();
        }
        staging
    }

    fn request(&self, v: &str) -> InstallRequest {
        InstallRequest {
            staging: self.stage(v),
            version: v.to_string(),
            applications: self.path().join("Applications"),
            bin_dir: self.path().join(".local/bin"),
            link: self.path().join(".local/bin/farhelm"),
            running_records: vec![self.path().join("running-version")],
            update_only: false,
            replace_legacy_bundle: None,
            lock_wait: Duration::ZERO,
            expect: None,
        }
    }

    fn install(&self, v: &str) -> Result<Installed, Refusal> {
        install(&self.request(v), &mut |_| Ok(()))
    }

    fn read(&self, rel: &str) -> String {
        std::fs::read_to_string(self.app().join(rel)).unwrap_or_default()
    }

    fn record(&self) -> OwnershipRecord {
        OwnershipRecord::parse(
            &std::fs::read(self.app().join("Contents").join(RECORD_FILE)).unwrap(),
        )
        .expect("a valid record")
    }

    fn versions(&self) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(self.app().join("Contents/Versions"))
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .filter(|name| name != "installed")
            .collect();
        names.sort();
        names
    }

    /// Whether the app would start and its Terminal commands would run: the
    /// app program's own version (which it starts its supervisor from; the
    /// fixture program's text names it) has its `farhelm`, and so does the
    /// version the Installed record names (which the forwarder runs). During
    /// an update the two can differ, so both are checked.
    fn launchable(&self) -> bool {
        let desktop = self.read("Contents/MacOS/farhelm-desktop");
        let Some(own) = desktop.trim().strip_prefix("farhelm-desktop ") else {
            return false;
        };
        let installed = self.read("Contents/Versions/installed");
        [own, installed.trim()].iter().all(|version| {
            self.app()
                .join("Contents/Versions")
                .join(version)
                .join("farhelm")
                .is_file()
        })
    }

    /// Nothing this module stages or trashes is left beside the app, and
    /// the old installers' lock folder is gone.
    fn no_leftovers_beside_the_app(&self) -> bool {
        self.no_leftovers_beside_the_app_but("")
    }

    /// [`Self::no_leftovers_beside_the_app`], allowing one more entry a
    /// test put there itself.
    fn no_leftovers_beside_the_app_but(&self, allowed: &str) -> bool {
        std::fs::read_dir(self.path().join("Applications"))
            .unwrap()
            .all(|entry| {
                let name = entry.unwrap().file_name();
                name == APP_NAME || name == allowed
            })
    }
}

/// A fresh install builds the whole app, gives the installation a new id
/// with a complete generation, points the Terminal link at the forwarder,
/// and leaves nothing beside the app.
#[farhelm_testtrace::test]
fn a_fresh_install_builds_the_app_with_a_new_installation_id() {
    let home = Home::new();
    let done = home.install("1.2.3").expect("fresh install");
    assert_eq!(
        done,
        Installed {
            updated: false,
            previous: None,
            notes: vec![]
        }
    );
    assert!(home.launchable());
    assert_eq!(home.read("Contents/Versions/installed"), "1.2.3\n");
    let record = home.record();
    assert!(record.id.is_some());
    assert_eq!(
        (record.generation, record.state),
        (2, InstallState::Complete)
    );
    assert_eq!(record.link_path(), home.path().join(".local/bin/farhelm"));
    assert_eq!(
        std::fs::read_link(home.path().join(".local/bin/farhelm")).unwrap(),
        home.app().join("Contents/MacOS/farhelm")
    );
    assert!(home.no_leftovers_beside_the_app());
}

/// On a volume without locks, the installer leaves the app usable. Only
/// someone choosing manual removal needs to restart before deleting it. Check the full advice
/// so neither the app nor the command is recommended for unconditional deletion.
#[farhelm_testtrace::test]
fn an_unsupported_volume_refusal_puts_the_restart_before_deletion() {
    let refusal = unsupported_refusal(Path::new("/example/Applications"));
    assert_eq!(
        refusal.message,
        "/example/Applications is on a volume where files cannot be locked, which installing or updating \
         Farhelm safely needs; nothing was changed"
    );
    let advice = refusal.advice.join(" ");
    assert_eq!(
        advice,
        "The installed Farhelm, if any, keeps working on its current version. \
         To remove it, quit Farhelm and everything started from it. \
         Farhelm's background service keeps running after you quit the app, so reboot your Mac \
         with \"Reopen windows when logging back in\" turned off. Don't open Farhelm again until \
         you've finished removing it. After rebooting, check that ~/Applications/Farhelm.app is \
         the Farhelm app you meant to remove. If it is, delete it by hand. Otherwise, leave it alone. \
         Remove the command at ~/.local/bin/farhelm only if it belongs to this installation. \
         Leave other links and wrappers alone."
    );
}

/// A reboot can put a different app at the checked path. Only the fallback
/// asks for a reboot, and it must make removal conditional for the app and
/// both commands. Check the whole fallback so an unconditional step cannot
/// slip in alongside the check.
fn assert_manual_fallback(home: &Home, refusal: &Refusal) {
    let advice = refusal.advice.join(" ");
    let (primary, fallback) = advice
        .split_once("If uninstall is unavailable, cannot start, or leaves the app, follow these steps instead. ")
        .unwrap();
    assert!(
        primary.contains(
            "Stop any Farhelm processes you started by hand. Then run farhelm uninstall."
        ) && !primary.contains("restart")
            && !primary.contains("reboot"),
        "{advice}"
    );
    assert_eq!(
        fallback,
        format!(
            "{MAC_MANUAL_REMOVAL_RESTART_STEP} After rebooting, check that {} is the Farhelm app \
             you meant to remove. If it is, delete it by hand. Otherwise, leave it alone. \
             Remove {} and {} only if they belong to this installation. Keep your data and unrelated files.",
            home.app().display(),
            home.path().join(".local/bin/farhelm").display(),
            home.path().join(".local/bin/farhelm-desktop").display()
        )
    );
}

/// Both installer entry paths refuse an old source before any new app write.
/// The failure must leave a usable old install, its ownership generation and
/// command link intact, rather than merely returning a recognizable message.
/// Both remedies require stopping processes the user started by hand.
/// A restart belongs only in the manual fallback, before removing the app.
#[farhelm_testtrace::test]
fn an_update_below_the_floor_preserves_the_existing_installation() {
    for update_only in [false, true] {
        let home = Home::new();
        home.install("1.2.3").unwrap();
        assert!(home.launchable(), "premise: a usable existing installation");
        assert_eq!(home.read("Contents/Versions/installed"), "1.2.3\n");
        let paths = [
            "Contents/.farhelm-installation",
            "Contents/Versions/installed",
            "Contents/Versions/1.2.3/farhelm",
            "Contents/MacOS/farhelm-desktop",
            "Contents/MacOS/farhelm",
            "Contents/Resources/Farhelm.icns",
            "Contents/Info.plist",
        ];
        let before: Vec<_> = paths
            .iter()
            .map(|p| std::fs::read(home.app().join(p)).unwrap())
            .collect();
        let link = std::fs::read_link(home.path().join(".local/bin/farhelm")).unwrap();
        let mut request = home.request("1.3.0");
        request.update_only = update_only;
        let mut steps = Vec::new();
        let refusal = install_with_floor(&request, "1.2.4", &mut |at| {
            steps.push(at);
            Ok(())
        })
        .expect_err("source predates the floor");
        assert_eq!(refusal.status, UPGRADE_TOO_OLD);
        assert!(refusal.message.contains("1.2.3") && refusal.message.contains("1.2.4"));
        let advice = refusal.advice.join(" ");
        assert_manual_fallback(&home, &refusal);
        assert!(
            advice.contains("data stays on disk") && advice.contains("may not carry over cleanly")
        );
        assert!(steps.is_empty(), "no update/rebuild step began");
        let after: Vec<_> = paths
            .iter()
            .map(|p| std::fs::read(home.app().join(p)).unwrap())
            .collect();
        assert_eq!(after, before);
        assert_eq!(std::fs::read_link(&request.link).unwrap(), link);
        assert_eq!(home.versions(), ["1.2.3"]);
        assert!(home.launchable());
        assert!(home.no_leftovers_beside_the_app());
    }
}

/// The floor gates the source, never a fresh installation or an unknown build.
/// Exact equality and build metadata pin the supported boundary independently
/// from whatever minimum a future release chooses for production.
#[farhelm_testtrace::test]
fn fresh_and_supported_or_unknown_sources_can_install() {
    let home = Home::new();
    install_with_floor(&home.request("1.0.0"), "2.0.0", &mut |_| Ok(()))
        .expect("fresh install has no source to refuse");
    for source in [
        "1.2.0",
        "1.2.1",
        "1.2.0+build",
        "0.0.0-unreleased",
        "unknown",
        "",
    ] {
        let home = Home::new();
        home.install("1.2.0").unwrap();
        std::fs::write(home.app().join("Contents/Versions/installed"), source).unwrap();
        assert_eq!(
            home.read("Contents/Versions/installed"),
            source,
            "premise: {source}"
        );
        let done = install_with_floor(&home.request("1.3.0"), "1.2.0", &mut |_| Ok(()))
            .unwrap_or_else(|error| panic!("{source:?} should update: {error:?}"));
        // A source may pass the upgrade floor without being a release
        // folder name that the installer can quote in its report.
        let expected = match source {
            "unknown" | "" | "1.2.0+build" => None,
            _ => Some(source),
        };
        assert_eq!(done.previous.as_deref(), expected, "{source:?}");
        assert_eq!(home.read("Contents/Versions/installed"), "1.3.0\n");
        assert!(home.launchable());
    }
}

/// An absent or unreadable Installed record cannot authorize an update, while
/// the updater's stale expectation must still win first. Oversize is a portable
/// unreadable fixture even when a privileged runner could read mode-000 files.
/// Without this record uninstall may not start, so the refusal must include
/// the full manual removal instructions (R-99RQA).
#[farhelm_testtrace::test]
fn unknown_installation_records_refuse_and_expectations_still_run_first() {
    for oversized in [false, true] {
        let home = Home::new();
        home.install("1.2.3").unwrap();
        let installed = home.app().join("Contents/Versions/installed");
        if oversized {
            std::fs::write(&installed, vec![b'x'; 4097]).unwrap();
        } else {
            std::fs::remove_file(&installed).unwrap();
        }
        // Both cases give the same refusal. Check which one we actually
        // set up and that the installer leaves it that way.
        let assert_installed_record = || {
            if oversized {
                assert_eq!(std::fs::read(&installed).unwrap(), vec![b'x'; 4097]);
            } else {
                assert!(!installed.try_exists().unwrap());
            }
        };
        assert_installed_record();
        let record = std::fs::read(home.app().join("Contents").join(RECORD_FILE)).unwrap();
        let refusal = install_with_floor(&home.request("1.3.0"), "1.2.0", &mut |_| {
            panic!("no new installation work with an unknown source")
        })
        .expect_err("cannot establish the source");
        assert_eq!(refusal.status, UPGRADE_TOO_OLD);
        assert!(refusal.message.contains("missing or unreadable"));
        assert_manual_fallback(&home, &refusal);
        assert_installed_record();
        assert_eq!(
            std::fs::read(home.app().join("Contents").join(RECORD_FILE)).unwrap(),
            record
        );
        assert!(!home.app().join("Contents/Versions/1.3.0").exists());
    }
    let home = Home::new();
    home.install("1.2.3").unwrap();
    let mut request = home.request("1.3.0");
    request.expect = Some(super::super::Expectation {
        id: Some("00000000000000000000000000000000".into()),
        generation: 2,
        installed: Some("1.2.3".into()),
    });
    let refusal = install_with_floor(&request, "1.2.4", &mut |_| Ok(())).unwrap_err();
    assert_eq!(
        refusal.status, STATE_CHANGED,
        "expectation precedes the floor"
    );
}

/// A public command arriving after inspection belongs to its writer. Refusal
/// must preserve it and report an earlier foreign file already moved aside;
/// retrying then follows the ordinary visible-preservation path.
#[farhelm_testtrace::test]
fn a_late_terminal_command_is_kept_and_the_refusal_retains_preservation_notes() {
    for earlier_foreign in [false, true] {
        let home = Home::new();
        let request = home.request("1.2.3");
        if earlier_foreign {
            std::fs::write(&request.link, "earlier foreign command").unwrap();
        }
        let mut inspected = 0;
        let refusal = install(&request, &mut |at| {
            if at == Step::LinkChecked {
                inspected += 1;
                // Both public names have been inspected; the first is now
                // empty, including after preserving the earlier foreign file.
                if inspected == 2 {
                    assert!(!request.link.exists(), "premise: the name is free");
                    std::fs::write(&request.link, "late foreign command")?;
                }
            }
            Ok(())
        })
        .expect_err("the late arrival refuses final placement");
        assert_eq!(inspected, 2);
        assert_eq!(
            std::fs::read_to_string(&request.link).unwrap(),
            "late foreign command"
        );
        assert!(home.launchable(), "the completed app remains installed");
        assert!(
            refusal
                .message
                .contains(&request.link.display().to_string())
        );
        assert!(refusal.message.contains("left untouched"));
        assert!(refusal.message.contains("re-run the installer"));
        assert_eq!(refusal.advice.len(), usize::from(earlier_foreign));
        if earlier_foreign {
            let kept = std::fs::read_dir(&request.bin_dir)
                .unwrap()
                .map(|entry| entry.unwrap().path())
                .find(|path| {
                    path.file_name()
                        .unwrap()
                        .to_string_lossy()
                        .starts_with("farhelm.replaced-")
                })
                .expect("the earlier command has a visible backup");
            assert_eq!(
                std::fs::read_to_string(&kept).unwrap(),
                "earlier foreign command"
            );
            assert!(
                refusal.advice[0]
                    .contains(&kept.file_name().unwrap().to_string_lossy().to_string())
            );
        }
        home.install("1.2.3")
            .expect("retry preserves the arrival and places the link");
        assert_eq!(
            std::fs::read_link(&request.link).unwrap(),
            home.app().join("Contents/MacOS/farhelm")
        );
    }
}

/// A later migration refusal must still locate an earlier preserved command.
/// Replacing the recorded desktop copy with a directory or removing it after
/// inspection exercises both refusals without depending on permissions.
#[farhelm_testtrace::test]
fn a_migration_refusal_reports_the_foreign_command_already_kept() {
    for directory in [false, true] {
        let home = Home::new();
        let request = home.request("1.2.3");
        let desktop = request.bin_dir.join("farhelm-desktop");
        std::fs::write(&request.link, "foreign command").unwrap();
        std::fs::write(&desktop, "old desktop").unwrap();
        std::fs::write(
            request.bin_dir.join(".farhelm-installation"),
            format!(
                "farhelm-standalone\0unused\0not-the-foreign-command\0{}\0",
                sha256_of(&desktop).unwrap()
            ),
        )
        .unwrap();
        let mut inspected = 0;
        let refusal = install(&request, &mut |at| {
            if at == Step::LinkChecked {
                inspected += 1;
                if inspected == 2 {
                    assert!(
                        !request.link.exists(),
                        "the earlier command has left its name"
                    );
                    assert_eq!(std::fs::read_to_string(&desktop)?, "old desktop");
                    std::fs::remove_file(&desktop)?;
                    if directory {
                        std::fs::create_dir(&desktop)?;
                        std::fs::write(desktop.join("foreign"), "foreign directory contents")?;
                    }
                }
            }
            Ok(())
        })
        .expect_err("the changed desktop name refuses migration");
        assert_eq!(inspected, 2);
        assert!(home.launchable());
        if directory {
            assert!(refusal.message.contains(&desktop.display().to_string()));
            assert_eq!(refusal.advice.len(), 1);
        } else {
            assert!(refusal.message.contains("Farhelm is installed"));
            assert!(
                refusal
                    .message
                    .contains("Setting up the farhelm command failed")
            );
            let details = refusal.advice.join(" ");
            assert!(details.contains(&desktop.display().to_string()));
            assert!(details.contains(&io::Error::from(rustix::io::Errno::NOENT).to_string()));
            assert!(details.contains("Re-run the installer"));
        }
        let kept = std::fs::read_dir(&request.bin_dir)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .find(|path| {
                path.file_name()
                    .unwrap()
                    .to_string_lossy()
                    .starts_with("farhelm.replaced-")
            })
            .expect("the earlier command remains visibly preserved");
        assert_eq!(std::fs::read_to_string(&kept).unwrap(), "foreign command");
        assert!(
            refusal
                .advice
                .last()
                .unwrap()
                .contains(&kept.file_name().unwrap().to_string_lossy().to_string())
        );
        if directory {
            assert_eq!(
                std::fs::read_to_string(desktop.join("foreign")).unwrap(),
                "foreign directory contents"
            );
        } else {
            assert!(!desktop.exists());
        }
    }
}

/// The old layout authorizes deleting contents, never a public pathname.
/// Swap either recorded copy after inspection: only matching moved contents
/// disappear, while a replacement stays under its visible backup name.
#[farhelm_testtrace::test]
fn old_layout_copies_are_checked_only_after_they_leave_the_public_names() {
    for replaced in [None, Some("farhelm"), Some("farhelm-desktop")] {
        let home = Home::new();
        let request = home.request("1.2.3");
        for name in ["farhelm", "farhelm-desktop"] {
            std::fs::write(request.bin_dir.join(name), format!("old {name}")).unwrap();
        }
        std::fs::write(
            request.bin_dir.join(".farhelm-installation"),
            format!(
                "farhelm-standalone\0unused\0{}\0{}\0",
                sha256_of(&request.link).unwrap(),
                sha256_of(&request.bin_dir.join("farhelm-desktop")).unwrap()
            ),
        )
        .unwrap();
        let mut inspected = 0;
        let done = install(&request, &mut |at| {
            if at == Step::LinkChecked {
                let name = ["farhelm", "farhelm-desktop"][inspected];
                inspected += 1;
                if replaced == Some(name) {
                    let path = request.bin_dir.join(name);
                    assert_eq!(std::fs::read_to_string(&path)?, format!("old {name}"));
                    std::fs::remove_file(&path)?;
                    std::fs::write(path, "replacement command")?;
                }
            }
            Ok(())
        })
        .expect("migration keeps a foreign replacement visibly");
        assert_eq!(inspected, 2);
        assert!(home.launchable());
        assert_eq!(
            std::fs::read_link(&request.link).unwrap(),
            home.app().join("Contents/MacOS/farhelm")
        );
        assert!(!request.bin_dir.join("farhelm-desktop").exists());
        let kept: Vec<_> = std::fs::read_dir(&request.bin_dir)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| {
                path.file_name()
                    .unwrap()
                    .to_string_lossy()
                    .contains(".replaced-")
            })
            .collect();
        assert_eq!(kept.len(), usize::from(replaced.is_some()));
        assert_eq!(done.notes.len(), kept.len());
        if let Some(name) = replaced {
            assert!(
                kept[0]
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .starts_with(&format!("{name}.replaced-"))
            );
            assert_eq!(
                std::fs::read_to_string(&kept[0]).unwrap(),
                "replacement command"
            );
        }
    }
}

/// Updates keep the installation's id and move the generation on; pruning
/// keeps the target and the previously Installed version, and removes the
/// rest once nothing holds them.
#[farhelm_testtrace::test]
fn updates_keep_the_id_and_prune_by_todays_rule() {
    let home = Home::new();
    home.install("1.2.3").unwrap();
    let id = home.record().id;
    let done = home.install("1.2.4").expect("update");
    assert!(done.updated);
    assert_eq!(
        home.versions(),
        ["1.2.3", "1.2.4"],
        "the previous Installed version stays"
    );
    assert_eq!(home.record().id, id);
    assert_eq!(home.record().generation, 4);
    home.install("1.2.5").unwrap();
    assert_eq!(
        home.versions(),
        ["1.2.4", "1.2.5"],
        "1.2.3 is no longer kept"
    );
    assert!(home.no_leftovers_beside_the_app());
}

/// A version something still runs from is kept even when today's rule
/// would remove it (the union rule), and goes on a later run once it is
/// free; a version a Running record names is kept as before.
#[farhelm_testtrace::test]
fn a_busy_or_running_version_is_kept() {
    let home = Home::new();
    home.install("1.2.3").unwrap();
    home.install("1.2.4").unwrap();
    let user = std::fs::File::open(home.app().join("Contents/Versions/1.2.3/farhelm")).unwrap();
    user.lock_shared()
        .expect("a running 1.2.3 holds its version");
    home.install("1.2.5").unwrap();
    assert_eq!(
        home.versions(),
        ["1.2.3", "1.2.4", "1.2.5"],
        "busy 1.2.3 is kept"
    );
    drop(user);
    std::fs::write(home.path().join("running-version"), "1.2.4\n").unwrap();
    home.install("1.2.6").unwrap();
    assert_eq!(
        home.versions(),
        ["1.2.4", "1.2.5", "1.2.6"],
        "the free 1.2.3 goes; the running 1.2.4 stays"
    );
}

/// An update stopped after any step leaves an app that starts, and a rerun
/// finishes it. The write order's one ordering promise to older apps is
/// checked at every stop: once the Installed record names the new version,
/// the app program is already the new one; and the record says "installing"
/// until everything published is on disk.
#[farhelm_testtrace::test]
fn an_update_stopped_after_each_step_starts_and_a_rerun_finishes_it() {
    for stop in [
        Step::RecordInstalling,
        Step::Repaired,
        Step::VersionStaged,
        Step::VersionSwapped,
        Step::VersionPlaced,
        Step::AppProgram,
        Step::Icon,
        Step::Forwarder,
        Step::InstalledRecord,
        Step::InfoPlist,
        Step::RecordComplete,
        Step::Pruned,
        Step::LinkChecked,
        Step::Link,
    ] {
        let home = Home::new();
        home.install("1.2.3").unwrap();
        let mut reached = false;
        let mut hook = |at: Step| {
            if at == stop {
                reached = true;
                Err(io::Error::other("stopped"))
            } else {
                Ok(())
            }
        };
        let refusal = install(&home.request("1.2.4"), &mut hook).unwrap_err();
        assert!(
            reached,
            "{stop:?}: the run reached the step it was stopped at"
        );
        assert!(home.launchable(), "{stop:?}: the app still starts");
        if home.read("Contents/Versions/installed") == "1.2.4\n" {
            assert_eq!(
                home.read("Contents/MacOS/farhelm-desktop"),
                "farhelm-desktop 1.2.4\n",
                "{stop:?}: Installed names 1.2.4 only after the app program is 1.2.4's"
            );
        }
        let state = home.record().state;
        let finished = matches!(
            stop,
            Step::RecordComplete | Step::Pruned | Step::LinkChecked | Step::Link
        );
        // Only after the version comparison can a failed update promise
        // that a previously working app still opens.
        assert_eq!(
            refusal.message.contains("Farhelm is installed"),
            finished,
            "{stop:?}"
        );
        assert_eq!(
            refusal.message.contains("If Farhelm opened before"),
            !finished && !matches!(stop, Step::RecordInstalling | Step::Repaired),
            "{stop:?}"
        );
        assert_eq!(
            state == InstallState::Complete,
            finished,
            "{stop:?}: the record says installing until everything is on disk"
        );
        assert!(
            !home
                .path()
                .join("Applications")
                .join(COMPAT_LOCK_FOLDER)
                .exists(),
            "{stop:?}: no lock folder is left for older installers to trip on"
        );
        home.install("1.2.4").expect("a rerun finishes the update");
        assert_eq!(home.read("Contents/Versions/installed"), "1.2.4\n");
        assert_eq!(home.read("Contents/Info.plist"), "plist 1.2.4\n");
        assert_eq!(home.record().state, InstallState::Complete);
        assert!(
            home.no_leftovers_beside_the_app(),
            "{stop:?}: the rerun cleans up"
        );
    }
}

/// The work follows the app it checked: if the app is moved away mid-run
/// and something else appears at its place, the update lands in the moved
/// app and the newcomer is untouched (design, section 3). Even a late
/// failure must not direct the user to the newcomer as the installed app.
#[farhelm_testtrace::test]
fn the_update_follows_the_app_it_checked_when_finder_moves_it() {
    for stop_after_commit in [false, true] {
        let home = Home::new();
        home.install("1.2.3").unwrap();
        let moved = home.path().join("Applications/Moved.app");
        let app = home.app();
        let mut hook = |at: Step| {
            if at == Step::RecordInstalling {
                std::fs::rename(&app, &moved)?;
                std::fs::create_dir(&app)?;
                std::fs::write(app.join("newcomer"), b"not Farhelm")?;
            }
            if stop_after_commit && at == Step::RecordComplete {
                return Err(io::Error::other("stopped after commit"));
            }
            Ok(())
        };
        let result = install(&home.request("1.2.4"), &mut hook);
        if stop_after_commit {
            // Finder has already given the old path to another app. A failure
            // can name the requested destination but cannot locate Farhelm there.
            let refusal = result.unwrap_err();
            assert!(refusal.message.contains("Farhelm is installed."));
            assert!(
                refusal
                    .message
                    .contains(&format!("The original destination was {}", app.display()))
            );
            assert!(!refusal.message.contains("installed at"));
        } else {
            result.expect("the update completes");
        }
        assert_eq!(
            std::fs::read_to_string(moved.join("Contents/Versions/installed")).unwrap(),
            "1.2.4\n"
        );
        assert!(moved.join("Contents/Versions/1.2.4/farhelm").is_file());
        let newcomer: Vec<_> = std::fs::read_dir(&app).unwrap().collect();
        assert_eq!(
            newcomer.len(),
            1,
            "the app now at the old place is untouched"
        );
    }
}

/// A rebuild moves the app it inspected aside, not whatever is at the
/// place by then: if Finder swaps in another app between inspection and the
/// move, the rebuild refuses and that app is left exactly where it is,
/// neither deleted with the previous app nor replaced, and the inspected
/// app is untouched too.
#[farhelm_testtrace::test]
fn a_rebuild_never_moves_or_replaces_an_app_swapped_in_meanwhile() {
    let home = Home::new();
    std::fs::create_dir_all(home.app().join("Contents/MacOS")).unwrap();
    std::fs::write(home.app().join("Contents/MacOS/old"), b"older layout").unwrap();
    let mut request = home.request("1.2.3");
    request.replace_legacy_bundle = Some(inode(&home.app()));
    let app = home.app();
    let aside = home.path().join("Applications/Aside.app");
    let mut hook = |at: Step| {
        if at == Step::BundleBuilt {
            std::fs::rename(&app, &aside)?;
            std::fs::create_dir(&app)?;
            std::fs::write(app.join("newcomer"), b"not ours")?;
        }
        Ok(())
    };
    // Legacy updates are now gated before rebuilding. Exercise the retained
    // rebuild's own inode fence directly so its race protection stays covered.
    let lock = lock_installation(&request.applications, Duration::ZERO).unwrap();
    let identity = dirs::identity_at(lock.applications(), APP_NAME).unwrap();
    assert_eq!(identity.unwrap().1, request.replace_legacy_bundle.unwrap());
    let ctx = Context {
        request: &request,
        applications: lock.applications(),
        app_path: &app,
        phase: std::cell::Cell::new(Phase::BeforeCommit),
    };
    let refusal = ctx
        .rebuild(None, identity, &mut hook)
        .expect_err("the app at the place changed");
    assert!(
        refusal
            .message
            .contains("changed while it was being installed"),
        "{refusal:?}"
    );
    assert_eq!(std::fs::read(app.join("newcomer")).unwrap(), b"not ours");
    assert!(
        aside.join("Contents/MacOS/old").exists(),
        "the inspected app is untouched"
    );
    assert!(home.no_leftovers_beside_the_app_but("Aside.app"));
}

/// Cleanup beside the app removes only folders this module made, by their
/// exact names and contents, and puts back an app a killed rebuild left
/// aside before removing its staging folder: a similar-looking folder of
/// someone else's is never deleted, and the only copy of an app is never
/// deleted with the staging folder that holds it. A trash folder that holds
/// only version folders is what an install killed while it deleted old
/// versions leaves, and it goes: only the next install or an uninstall clears
/// it, and until then it keeps old programs on disk.
#[farhelm_testtrace::test]
fn cleanup_touches_only_this_modules_own_leftovers() {
    let home = Home::new();
    let applications = home.path().join("Applications");
    let hex = "0123456789abcdef0123456789abcdef";
    std::fs::create_dir_all(applications.join(".farhelm-trash.notes/keep")).unwrap();
    std::fs::create_dir_all(applications.join(format!(".farhelm-trash.{hex}/mine"))).unwrap();
    let trash = applications.join(".farhelm-trash.fedcba9876543210fedcba9876543210");
    std::fs::create_dir_all(trash.join("1.2.2")).unwrap();
    std::fs::write(trash.join("1.2.2/farhelm"), b"an old version").unwrap();
    let previous = applications.join(format!(".farhelm-stage.{hex}/previous/Contents"));
    std::fs::create_dir_all(&previous).unwrap();
    std::fs::write(
        previous.join("marker"),
        b"the app a killed rebuild moved aside",
    )
    .unwrap();
    // The restored app is not this layout's, so the run then refuses it;
    // what matters is what cleanup did first.
    home.install("1.2.3")
        .expect_err("the restored app is not this layout's");
    assert!(
        applications.join(".farhelm-trash.notes/keep").is_dir(),
        "not our name"
    );
    assert!(
        applications
            .join(format!(".farhelm-trash.{hex}/mine"))
            .is_dir(),
        "our name, but not our contents"
    );
    assert!(!trash.exists(), "our name and our contents");
    assert!(!applications.join(format!(".farhelm-stage.{hex}")).exists());
    assert_eq!(
        std::fs::read(home.app().join("Contents/marker")).unwrap(),
        b"the app a killed rebuild moved aside",
        "the moved-aside app is back at its place"
    );
}

/// A run started by an older app's updater never reinstalls a removed app,
/// never finishes into an interrupted uninstall, and never goes back over a
/// newer Installed version; it does finish an interrupted install.
#[farhelm_testtrace::test]
fn update_only_runs_refuse_what_an_old_updater_must_not_do() {
    let home = Home::new();
    let mut request = home.request("1.2.4");
    request.update_only = true;
    let refusal = install(&request, &mut |_| Ok(())).expect_err("no app");
    assert!(refusal.message.contains("not installed"), "{refusal:?}");
    assert!(!home.app().exists(), "nothing was created");

    home.install("1.2.5").unwrap();
    let refusal = install(&request, &mut |_| Ok(())).expect_err("Installed is newer");
    assert!(refusal.message.contains("newer than 1.2.4"), "{refusal:?}");

    let record_path = home.app().join("Contents").join(RECORD_FILE);
    let removing = home.record().advanced(InstallState::Removing);
    std::fs::write(&record_path, removing.render()).unwrap();
    let mut later = home.request("1.2.6");
    later.update_only = true;
    let refusal = install(&later, &mut |_| Ok(())).expect_err("an uninstall was interrupted");
    assert!(refusal.message.contains("uninstall"), "{refusal:?}");

    let installing = home.record().advanced(InstallState::Installing);
    std::fs::write(&record_path, installing.render()).unwrap();
    install(&later, &mut |_| Ok(())).expect("an interrupted install is finished");
    assert_eq!(home.record().state, InstallState::Complete);
}

/// An update this release's app decided goes ahead only if the
/// installation is still what the app read under the lock: same id (none
/// for a two-field record), generation and Installed version. Anything
/// else (an install or uninstall in between) changes nothing beyond clearing
/// an interrupted run's leftovers (none here) and reports the state change
/// with its own exit status, which the app treats as "look again later". A
/// two-field record matched by a "no id" expectation gets its id from this
/// run, never before the comparison.
#[farhelm_testtrace::test]
fn an_update_runs_only_if_the_installation_is_as_expected() {
    let home = Home::new();
    home.install("1.2.3").unwrap();
    let applications = home.path().join("Applications");
    let snapshot = crate::installation::snapshot(&applications, APP_NAME).expect("unlocked");
    let expect = snapshot.expectation().expect("an installation");
    assert_eq!(expect.installed.as_deref(), Some("1.2.3"));

    home.install("1.2.4").unwrap();
    let mut stale = home.request("1.2.5");
    stale.update_only = true;
    stale.expect = Some(expect);
    let refusal = install(&stale, &mut |_| Ok(())).expect_err("the installation changed");
    assert_eq!(refusal.status, STATE_CHANGED);
    assert_eq!(
        home.read("Contents/Versions/installed"),
        "1.2.4\n",
        "nothing changed"
    );

    let record_path = home.app().join("Contents").join(RECORD_FILE);
    std::fs::write(&record_path, b"farhelm-app-v2\0/old/.local/bin/farhelm\0").unwrap();
    let snapshot = crate::installation::snapshot(&applications, APP_NAME).unwrap();
    let expect = snapshot.expectation().unwrap();
    assert_eq!(
        (expect.id.as_deref(), expect.generation),
        (None, 0),
        "no id yet"
    );
    let mut current = home.request("1.2.5");
    current.update_only = true;
    current.expect = Some(crate::installation::Expectation::parse(&expect.render()).unwrap());
    install(&current, &mut |_| Ok(())).expect("the expectation still holds");
    assert!(home.record().id.is_some(), "the id is minted by the update");
    assert_eq!(home.read("Contents/Versions/installed"), "1.2.5\n");
}

/// The record today's installers write (two fields, no id) is accepted, and
/// the update gives the installation its id; a "moved here" record naming
/// another link is accepted and rewritten to this home's link.
#[farhelm_testtrace::test]
fn an_older_installers_record_is_accepted_and_extended() {
    let home = Home::new();
    home.install("1.2.3").unwrap();
    let record_path = home.app().join("Contents").join(RECORD_FILE);
    std::fs::write(
        &record_path,
        b"farhelm-app-v2\0/old/home/.local/bin/farhelm\0",
    )
    .unwrap();
    home.install("1.2.4")
        .expect("update over a two-field record");
    let record = home.record();
    assert!(record.id.is_some());
    assert_eq!(record.state, InstallState::Complete);
    assert_eq!(record.link_path(), home.path().join(".local/bin/farhelm"));
}

/// Another install or uninstall holding the installation lock, or an older
/// tool's lock folder, refuses before anything changes; a lock folder a
/// newer tool left behind when it died is cleared, and the install goes on.
///
/// Why the last part: only the next install or uninstall clears that folder.
/// Taken for an older tool's, it would stop both, and every update, until the
/// user deleted a hidden folder by hand.
#[farhelm_testtrace::test]
fn locks_held_by_others_refuse_before_anything_changes() {
    let home = Home::new();
    home.install("1.2.3").unwrap();
    let held =
        crate::installation::lock_installation(&home.path().join("Applications"), Duration::ZERO)
            .unwrap();
    let refusal = home.install("1.2.4").expect_err("busy");
    assert!(
        refusal
            .message
            .contains("another Farhelm install or uninstall"),
        "{refusal:?}"
    );
    drop(held);
    assert_eq!(home.read("Contents/Versions/installed"), "1.2.3\n");

    let folder = home.path().join("Applications").join(COMPAT_LOCK_FOLDER);
    std::fs::create_dir(&folder).unwrap();
    let refusal = home.install("1.2.4").expect_err("an older tool's folder");
    assert!(refusal.message.contains("remove"), "{refusal:?}");
    assert_eq!(home.read("Contents/Versions/installed"), "1.2.3\n");
    std::fs::remove_dir(&folder).unwrap();

    // What a killed install leaves: its folder, with neither the folder nor
    // the installation lock held by anyone. Dropping the value as already
    // released keeps the folder and still closes its descriptor. Forgetting
    // it would keep that descriptor open, and with it the installation lock,
    // whose descriptor it duplicates.
    let lock =
        crate::installation::lock_installation(&home.path().join("Applications"), Duration::ZERO)
            .unwrap();
    let mut abandoned = crate::installation::take_compat_lock_folder(&lock).unwrap();
    abandoned.released = true;
    drop(abandoned);
    assert_eq!(
        crate::installation::is_marked(lock.applications(), COMPAT_LOCK_FOLDER).unwrap(),
        Some(true),
        "a leftover lock folder must carry its mark; the volume that holds the test's temporary \
         folder must support extended attributes"
    );
    drop(lock);
    home.install("1.2.4").expect("a killed run's folder");
    assert_eq!(home.read("Contents/Versions/installed"), "1.2.4\n");
    assert!(!folder.exists(), "the leftover is gone");
}

/// Ownership approval does not bypass the floor for a known pre-versioned app.
/// Foreign apps retain their original ownership refusal; a vouched legacy app
/// gets the distinct reinstall remedy from either entry path without replacing
/// or deleting that app. In particular, update-only must not misreport an
/// existing recordless app as absent before the floor can explain recovery.
#[farhelm_testtrace::test]
fn a_foreign_app_and_a_vouched_legacy_app_are_both_preserved() {
    let home = Home::new();
    std::fs::create_dir_all(home.app().join("Contents/MacOS")).unwrap();
    std::fs::write(home.app().join("Contents/MacOS/other"), b"someone else's").unwrap();
    let refusal = home.install("1.2.3").expect_err("not ours");
    assert!(
        refusal
            .message
            .contains("not an app bundle this installer built")
    );
    assert!(home.app().join("Contents/MacOS/other").exists());

    for update_only in [false, true] {
        let mut request = home.request("1.2.3");
        request.update_only = update_only;
        request.replace_legacy_bundle = Some(inode(&home.app()));
        let refusal = install_with_floor(&request, "1.0.0", &mut |_| {
            panic!("a legacy update must not start rebuilding")
        })
        .expect_err("below the floor despite ownership approval");
        assert_eq!(refusal.status, UPGRADE_TOO_OLD);
        assert!(refusal.advice.join(" ").contains("farhelm uninstall"));
        assert!(home.app().join("Contents/MacOS/other").exists());
        assert!(home.no_leftovers_beside_the_app());
    }

    let home = Home::new();
    home.install("1.2.3").unwrap();
    std::fs::remove_dir_all(home.app().join("Contents/Versions")).unwrap();
    assert!(
        home.record().id.is_some(),
        "premise: an owned unversioned layout"
    );
    for update_only in [false, true] {
        let mut request = home.request("1.3.0");
        request.update_only = update_only;
        let refusal = install_with_floor(&request, "1.0.0", &mut |_| {
            panic!("owned legacy layout must not rebuild")
        })
        .unwrap_err();
        assert_eq!(refusal.status, UPGRADE_TOO_OLD);
    }
}

/// The script's approval to replace an older app holds only for the folder
/// it checked: an app put at the place after the check (a different
/// folder, so a different inode) is refused and left as it is, and a file
/// at the place is never replaced, whatever the approval says.
///
/// Why: the script checks before the installation lock is taken, so
/// without this binding Finder could swap anything in between the check
/// and the locked work, and the rebuild would move it aside and delete it
/// (design, section 3: the locked work checks it is the expected
/// installation).
#[farhelm_testtrace::test]
fn an_approval_for_one_older_app_does_not_cover_another() {
    let home = Home::new();
    std::fs::create_dir_all(home.app().join("Contents/MacOS")).unwrap();
    let checked = inode(&home.app());
    let aside = home.path().join("Applications/Aside.app");
    std::fs::rename(home.app(), &aside).unwrap();
    std::fs::create_dir_all(home.app().join("Contents/MacOS")).unwrap();
    std::fs::write(home.app().join("Contents/MacOS/other"), b"someone else's").unwrap();
    assert_ne!(
        inode(&home.app()),
        checked,
        "fixture: the newcomer is another folder"
    );
    let mut request = home.request("1.2.3");
    request.replace_legacy_bundle = Some(checked);
    let refusal = install(&request, &mut |_| Ok(())).expect_err("not the checked folder");
    assert!(
        refusal
            .message
            .contains("not an app bundle this installer built"),
        "{refusal:?}"
    );
    assert!(
        home.app().join("Contents/MacOS/other").exists(),
        "left as it is"
    );
    assert!(aside.join("Contents/MacOS").exists());

    std::fs::remove_dir_all(home.app()).unwrap();
    std::fs::write(home.app(), b"a file").unwrap();
    let mut request = home.request("1.2.3");
    request.replace_legacy_bundle = Some(inode(&home.app()));
    install(&request, &mut |_| Ok(())).expect_err("a file is never replaced");
    assert_eq!(std::fs::read(home.app()).unwrap(), b"a file");
}

/// What a killed older installer leaves is repaired as before: missing
/// `Resources/`, stray `.farhelm-new.*` files, and a version folder without
/// its program, which is completed rather than refused.
#[farhelm_testtrace::test]
fn an_older_installers_leftovers_are_repaired() {
    let home = Home::new();
    home.install("1.2.3").unwrap();
    std::fs::remove_dir_all(home.app().join("Contents/Resources")).unwrap();
    std::fs::write(
        home.app()
            .join("Contents/MacOS/.farhelm-new.4242.farhelm-desktop"),
        b"x",
    )
    .unwrap();
    std::fs::create_dir(home.app().join("Contents/Versions/1.2.4")).unwrap();
    home.install("1.2.4").expect("repairing update");
    assert!(home.launchable());
    assert!(home.app().join("Contents/Resources/Farhelm.icns").is_file());
    assert!(
        !home
            .app()
            .join("Contents/MacOS/.farhelm-new.4242.farhelm-desktop")
            .exists()
    );
    assert_eq!(
        home.read("Contents/Versions/1.2.4/farhelm"),
        "farhelm 1.2.4\n"
    );
}

/// Reinstalling the version already installed reuses its folder rather
/// than rewriting the program its users hold locks on.
#[farhelm_testtrace::test]
fn reinstalling_the_same_version_reuses_its_folder() {
    let home = Home::new();
    home.install("1.2.3").unwrap();
    assert_eq!(
        home.install("1.2.4").unwrap().previous.as_deref(),
        Some("1.2.3")
    );
    let program = home.app().join("Contents/Versions/1.2.4/farhelm");
    let before = std::fs::metadata(&program).unwrap();
    assert_eq!(
        home.install("1.2.4").unwrap().previous.as_deref(),
        Some("1.2.4")
    );
    use std::os::unix::fs::MetadataExt;
    assert_eq!(
        std::fs::metadata(&program).unwrap().ino(),
        before.ino(),
        "same file"
    );
}

/// Rerunning the same release over a damaged copy of its version (a
/// `farhelm` that is there but not the verified download, as an empty or
/// cut-short file from a power loss would be) replaces that folder, and a
/// damaged copy something still runs is refused rather than replaced.
///
/// Why: a rerun is how an installation is finished or repaired (R-T36TS),
/// and keeping the folder because a `farhelm` exists would report success
/// over a version that cannot start (#2662, ported into the locked work).
/// The refusal is the design's rule that a version is deleted only under
/// its exclusive lock: a holder keeps its file, and the record stays
/// unfinished so the next run finishes the job.
#[farhelm_testtrace::test]
fn a_damaged_copy_of_the_version_is_replaced_unless_it_is_in_use() {
    use std::os::unix::fs::MetadataExt;
    let home = Home::new();
    home.install("1.2.3").unwrap();
    let folder = home.app().join("Contents/Versions/1.2.3");
    std::fs::write(folder.join("farhelm"), b"").unwrap();
    let before = std::fs::metadata(&folder).unwrap().ino();
    assert_eq!(
        home.install("1.2.3")
            .expect("the rerun repairs it")
            .previous,
        None
    );
    assert_ne!(
        std::fs::metadata(&folder).unwrap().ino(),
        before,
        "the folder was replaced"
    );
    assert_eq!(
        home.read("Contents/Versions/1.2.3/farhelm"),
        "farhelm 1.2.3\n"
    );
    assert!(home.no_leftovers_beside_the_app());

    std::fs::write(folder.join("farhelm"), b"cut sh").unwrap();
    let holder = std::fs::File::open(folder.join("farhelm")).unwrap();
    holder
        .lock_shared()
        .expect("fixture: a running farhelm's shared lock");
    let refusal = home
        .install("1.2.3")
        .expect_err("a damaged copy in use is kept");
    assert!(
        refusal.message.contains("something still runs it"),
        "{refusal:?}"
    );
    assert_eq!(std::fs::read(folder.join("farhelm")).unwrap(), b"cut sh");
    drop(holder);
    home.install("1.2.3")
        .expect("once it is quit, a rerun repairs it");
    assert_eq!(
        home.read("Contents/Versions/1.2.3/farhelm"),
        "farhelm 1.2.3\n"
    );
    assert_eq!(home.record().state, InstallState::Complete);
}

/// Replacing a same-version folder never leaves the version's name empty:
/// a run stopped just before or just after the new folder takes the name
/// leaves a whole folder there (the old one, or the new one), so the app
/// still starts, and a rerun finishes with the new folder and nothing left
/// beside the app. A `farhelm` that is a link or a folder is replaced too,
/// rather than stopping every rerun on it.
///
/// Why: design section 5 promises that a stop anywhere leaves every name
/// pointing at complete contents. Moving the old folder out before moving
/// the new one in left `Versions/<v>` missing between the two renames, and
/// a non-file `farhelm` failed the open the lock needs on every rerun. The
/// old copy here is still runnable (it differs from the download, as a
/// different build of the same version would), so an empty name would be
/// a real outage, not a version that was broken anyway.
#[farhelm_testtrace::test]
fn a_same_version_replacement_never_leaves_the_name_empty() {
    for stop in [Step::VersionStaged, Step::VersionSwapped] {
        let home = Home::new();
        home.install("1.2.3").unwrap();
        let program = home.app().join("Contents/Versions/1.2.3/farhelm");
        std::fs::write(&program, b"farhelm 1.2.3, another build\n").unwrap();
        let mut emptied = false;
        let mut hook = |at: Step| {
            emptied |= at == Step::VersionNameEmpty;
            if at == stop {
                Err(io::Error::other("stopped"))
            } else {
                Ok(())
            }
        };
        install(&home.request("1.2.3"), &mut hook).expect_err("stopped");
        assert!(
            !emptied,
            "{stop:?}: the new folder took the name in one swap (this test's volume can swap)"
        );
        assert!(
            program.is_file(),
            "{stop:?}: the version's farhelm is there"
        );
        assert!(home.launchable(), "{stop:?}: the app still starts");
        home.install("1.2.3")
            .expect("a rerun finishes the replacement");
        assert_eq!(
            home.read("Contents/Versions/1.2.3/farhelm"),
            "farhelm 1.2.3\n"
        );
        assert_eq!(home.record().state, InstallState::Complete);
        assert!(
            home.no_leftovers_beside_the_app(),
            "{stop:?}: nothing left beside the app"
        );
    }

    for not_a_file in ["link", "folder"] {
        let home = Home::new();
        home.install("1.2.3").unwrap();
        let program = home.app().join("Contents/Versions/1.2.3/farhelm");
        std::fs::remove_file(&program).unwrap();
        if not_a_file == "link" {
            std::os::unix::fs::symlink("/nonexistent", &program).unwrap();
        } else {
            std::fs::create_dir(&program).unwrap();
        }
        home.install("1.2.3")
            .unwrap_or_else(|refusal| panic!("{not_a_file}: replaced, not refused: {refusal:?}"));
        assert_eq!(
            home.read("Contents/Versions/1.2.3/farhelm"),
            "farhelm 1.2.3\n"
        );
        assert!(home.no_leftovers_beside_the_app(), "{not_a_file}");
    }
}

/// The version-name rule pruning relies on, and release precedence for the
/// update-only "newer" refusal.
#[farhelm_testtrace::test]
fn version_names_and_precedence() {
    for good in ["1.2.3", "0.29.0-dev.0", "0.29.0-rc.12", "0.0.0-unreleased"] {
        assert!(is_version_folder_name(good), "{good}");
    }
    for bad in [
        "v1.2.3",
        "1.2",
        "01.2.3",
        "1.2.3-beta.1",
        "installed",
        "1.2.3-rc.01",
    ] {
        assert!(!is_version_folder_name(bad), "{bad}");
    }
    assert!(newer_than("0.29.0", "0.29.0-rc.1"));
    assert!(newer_than("0.29.0-rc.1", "0.29.0-dev.3"));
    assert!(!newer_than("0.28.2", "0.29.0-dev.0"));
    assert!(!newer_than("not-a-version", "1.0.0"));
}

/// When the installer cannot even open Applications, it has no evidence
/// about an existing app. Use a file so this also fails as root.
#[farhelm_testtrace::test]
fn inspection_cannot_promise_an_app_before_the_lock() {
    let home = Home::new();
    let request = home.request("1.2.3");
    std::fs::write(&request.applications, "occupied").unwrap();
    assert!(request.applications.is_file());
    let refusal =
        install(&request, &mut |_| panic!("no installation step should run")).unwrap_err();
    let detail = refusal.advice.join(" ");
    assert!(detail.contains("taking the installation lock"));
    assert!(detail.contains(&request.applications.display().to_string()));
    assert!(!refusal.message.contains("still does"));
    assert!(!refusal.message.contains("Farhelm is installed"));
}

/// A foreign command may already have moved when final cleanup fails.
/// The refusal must still locate it for the user.
#[farhelm_testtrace::test]
fn lock_cleanup_keeps_the_renamed_command_in_the_report() {
    let home = Home::new();
    let request = home.request("1.2.3");
    std::fs::write(&request.link, "foreign").unwrap();
    let refusal = install(&request, &mut |at| {
        if at == Step::Link {
            // A nonempty directory cannot be unlinked, even as root.
            std::fs::write(
                request.applications.join(COMPAT_LOCK_FOLDER).join("extra"),
                "keep",
            )?;
        }
        Ok(())
    })
    .unwrap_err();
    assert!(home.launchable());
    assert!(refusal.message.contains("Farhelm is installed"));
    assert!(
        refusal
            .advice
            .iter()
            .any(|line| line.contains("removing the lock folder")
                && line.contains(COMPAT_LOCK_FOLDER))
    );
    assert!(refusal.advice.last().unwrap().contains("farhelm.replaced-"));
}

/// A matching version number alone cannot distinguish a reinstall from
/// finishing an interrupted operation or replacing a damaged binary.
#[farhelm_testtrace::test]
fn repairs_never_promise_a_working_previous_version() {
    for state in [
        InstallState::Installing,
        InstallState::Removing,
        InstallState::Complete,
    ] {
        for stop in [true, false] {
            let home = Home::new();
            home.install("1.2.3").unwrap();
            if state == InstallState::Complete {
                std::fs::write(home.app().join("Contents/Versions/1.2.3/farhelm"), b"").unwrap();
            } else {
                std::fs::write(
                    home.app().join("Contents").join(RECORD_FILE),
                    home.record().advanced(state).render(),
                )
                .unwrap();
            }
            assert_eq!(home.record().state, state);
            if state == InstallState::Complete {
                assert!(home.read("Contents/Versions/1.2.3/farhelm").is_empty());
            }
            let result = install(&home.request("1.2.3"), &mut |at| {
                if stop && at == Step::VersionPlaced {
                    return Err(io::Error::other("stop here"));
                }
                Ok(())
            });
            if stop {
                let refusal = result.unwrap_err();
                assert!(
                    refusal.advice.join(" ").contains("stop here"),
                    "{refusal:?}"
                );
                assert!(!refusal.message.contains("still does"));
                assert!(!refusal.message.contains("Farhelm is installed"));
            } else {
                assert_eq!(result.unwrap().previous, None);
            }
        }
    }
}

/// The bundle rename commits a fresh install. Advice after a later
/// failure must acknowledge the installed application.
#[farhelm_testtrace::test]
fn fresh_install_advice_changes_at_bundle_placement() {
    for stop in [Step::BundleBuilt, Step::BundlePlaced, Step::Link] {
        let home = Home::new();
        let refusal = install(&home.request("1.2.3"), &mut |at| {
            if at == stop {
                return Err(io::ErrorKind::StorageFull.into());
            }
            Ok(())
        })
        .unwrap_err();
        assert_eq!(home.app().exists(), stop != Step::BundleBuilt);
        assert_eq!(
            refusal.message.contains("Farhelm is installed"),
            home.app().exists()
        );
        assert!(!refusal.message.contains("still does"));
        assert!(refusal.advice[0].contains("disk space"));
        assert!(refusal.advice[1].contains("Re-run"));
    }
}

/// App Management only helps with EPERM in Applications. A terminal
/// link failure has a different destination even for the same errno.
#[test]
fn failure_advice_uses_the_cause_and_destination() {
    let app = Path::new("/Applications/Farhelm.app");
    let bin = Path::new("/example/bin");
    for (folder, errno, management) in [
        (None, rustix::io::Errno::PERM, true),
        (None, rustix::io::Errno::ACCESS, false),
        (Some(bin), rustix::io::Errno::PERM, false),
    ] {
        let phase = if folder.is_some() {
            Phase::AfterCommit
        } else {
            Phase::BeforeCommit
        };
        let refusal = phase.failure(app, folder, "write", errno.into());
        let advice = refusal.advice.join(" ");
        assert_eq!(advice.contains("App Management"), management);
        assert!(advice.contains(&format!(
            "permission to write to {}",
            folder.unwrap_or(app.parent().unwrap()).display()
        )));
        assert!(advice.contains("Re-run the installer"));
        assert!(!refusal.message.contains("still does"));
    }
    let quota = Phase::BeforeCommit.failure(app, None, "lock", io::ErrorKind::QuotaExceeded.into());
    assert!(quota.advice[0].contains("disk space"));
    assert!(!quota.message.contains("still does"));
}
