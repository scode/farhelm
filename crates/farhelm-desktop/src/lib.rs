//! The desktop app's process: it owns one embedded helm and the local supervisor, and holds the credential the GUI
//! uses to reach that helm.
//!
//! The desktop app is not a remote-helm client. It owns one loopback helm for its lifetime and discovers or starts the
//! local supervisor against the same state directory, so the machine it runs on is itself a host. The helm serves this
//! app's GUI only. Its credential is minted in memory by the embedded helm and handed over at startup
//! ([`farhelm_helm::EmbeddedReady`]), never written to disk, and worthless once the process exits, so the window never
//! has to sign in (R-0RTR8, R-8EG9Z).
//!
//! This crate is the only place the GUI and the helm meet (R-9ET1B): GUI crates never depend
//! on the helm, and reach it through its API with the credential [`DesktopBootstrap`] holds. The bootstrap, the
//! startup refusal surface and the updater moved here unchanged from the old Dioxus UI crate when that UI was deleted
//! in the GPUI migration. [`run`] starts them and then hands the main thread to the GPUI app (`farhelm-gui`).
//!
//! This file holds the bootstrap of the helm and supervisor and the pre-window refusal path. The rest is split by
//! concern: `window_state` keeps the saved window frame's format and restore rules, `state` owns the app's private state
//! file and the atomic write both state files share, `bundle` finds the pieces installed beside the app, `updater`
//! keeps an installed app up to date (the words a window shows for its state are `farhelm_gui::update_readout`),
//! `sound` plays status sounds, `voice` captures microphone input, and `time_zone` reads the platform time zone for the
//! GUI clock times.

use anyhow::{Context, bail};
use farhelm_gui::update_readout::REINSTALL_COMMAND;
use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::ffi::OsStr;
use std::fs::File;
use std::io::{self, Read as _, Seek as _, Write};
use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::rc::Rc;
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
    mpsc,
};
use std::time::Duration;

use farhelm_supervisor::managed_supervisor::{
    ManagedSupervisor, ORDERLY_STOP_GRACE, Observation, ProgramFile, StopOutcome,
};
use farhelm_supervisor::service::STATE_DIR_CLAIM_WAIT;

#[cfg(feature = "agent")]
mod agent;
pub mod bundle;
mod local_host;
mod login_path;
mod second_launch;
mod sound;
pub mod state;
mod tab_reach;
mod time_zone;
pub mod updater;
mod voice;
mod whats_new;
pub mod window_state;

use bundle::{bundled_farhelm, desktop_state_dir, helm_payload_dir};
use state::{APP_STATE_FILE, update_state};
pub use updater::{UpdaterHandle, UpdaterState, readout};

const DESKTOP_STARTUP_TIMEOUT: Duration = Duration::from_secs(30);
/// The devbuild launcher's request to seed its own helm's initial remote-update choice.
const DEVBUILD_ENV: &str = "FARHELM_DESKTOP_DEVBUILD";
const ANNOUNCEMENTS_PATH_ENV: &str = "FARHELM_ANNOUNCEMENTS_PATH";
/// The brick checkpoint exercises the bell even when this feed arrives before the window opens.
const BRICK_ANNOUNCEMENTS_PATH: &str = "announcements-test.json";

/// Dispatch a file the embedded helm has just published to its default app.
/// This is separate from hardened webbrowser: local paths are admitted only
/// by the download handler's extension policy, never by the HTTP(S) opener.
/// Errors become the reason after `not opened:` in the save notice, so their
/// text starts with a clause before any advice on what to try next.
#[cfg(target_os = "macos")]
fn open_saved_file(path: &Path) -> Result<(), String> {
    let status = Command::new("/usr/bin/open")
        .arg(path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|error| format!("could not ask the default app to open the file: {error}"))?;
    if status.success() {
        Ok(())
    } else {
        // The status alone doesn't tell us why opening failed. Offer a way to try another app.
        Err(format!(
            "macOS couldn't open the file ({status}). In Finder, use Open With to choose an app."
        ))
    }
}

/// Hand the published file to the desktop's default application without
/// waiting for that application to exit. `xdg-open` may run a foreground
/// application synchronously; waiting for it in the helm's blocking pool
/// would leave the save response pending and could also block app shutdown.
/// GIO reports dispatch failure instead of the launched application's exit.
/// Its error is the lowercase continuation after `not opened:` in the save
/// notice, matching the other refusal reasons supplied by the helm.
#[cfg(target_os = "linux")]
fn open_saved_file(path: &Path) -> Result<(), String> {
    use gio::prelude::FileExt;

    let file = gio::File::for_path(path);
    gio::AppInfo::launch_default_for_uri(file.uri().as_str(), gio::AppLaunchContext::NONE)
        .map_err(|error| format!("could not ask the default app to open the file: {error}"))
}

/// The license notices of every third-party crate compiled into Farhelm's shipped binaries, generated from `Cargo.lock`
/// by `scripts/dependency-notices.py` and kept current by its `--check` in the ordinary checks (the maintainer decided on
/// 2026-11-13 that every shipped binary carries them). `farhelm` embeds the same file; one file covers both binaries,
/// so each over-covers rather than under-covers.
const DEPENDENCY_NOTICES: &str = include_str!("../../farhelm/notices/dependencies.txt");

/// The Unicode License V3 notice for the Unicode-derived property tables in the vendored terminal emulator
/// (`vendor/alacritty_terminal`, see `THIRD_PARTY_NOTICES.md`). This binary links that emulator through the supervisor
/// it embeds, just as `farhelm` does, so it carries the same notice `farhelm licenses` prints. The vendored tree changes
/// only through its patch files, so the notice is embedded by its users rather than beside the tables.
const UNICODE_NOTICE: &str = include_str!("../../../vendor/UNICODE-LICENSE.txt");

/// The SIL Open Font License text of the Inter font files the GUI crate embeds in this binary (`farhelm-gui`'s
/// `assets`), which the license requires to travel with the fonts.
const INTER_FONT_NOTICE: &str = include_str!("../../gui/farhelm-gui/assets/fonts/OFL-Inter.txt");

/// The SIL Open Font License text of the JetBrains Mono Nerd Font files the GUI crate embeds in this binary for the
/// terminal (`farhelm-gui`'s `assets`), which the license requires to travel with the fonts. One text covers all four
/// faces: it is the notice the old app shipped beside its regular and bold files, byte for byte the `OFL.txt` of the
/// Nerd Fonts release the italic faces come from (`THIRD_PARTY_NOTICES.md`, "JetBrains Mono terminal font").
const TERMINAL_FONT_NOTICE: &str =
    include_str!("../../gui/farhelm-gui/assets/fonts/OFL-JetBrainsMono.txt");

/// What `farhelm-desktop --licenses` prints: every notice that must travel with this binary. That is the notices of the
/// code Farhelm ported from other projects that this binary links (the GUI terminal crates' ports from xterm.js and VS
/// Code, and, through the embedded supervisor, its xterm.js-derived input encoding and the emulator's Unicode tables),
/// the MIT notices of the agent marks it draws, its crates.io and vendored dependencies' notices, and the license of
/// the fonts it embeds. Code ported later and linked into this binary adds its notice here in the change that first
/// links it (R-973H7).
///
/// The app's "Open-Source Notices" window shows this same text: the bootstrap's `Host::licenses` is this function,
/// which the window calls each time it opens. The maintainer decided on 2026-11-13 that the notices live in that
/// window, opened from the app menu, which is the user-facing surface; `--licenses` stays as the way to read them
/// without opening the app.
pub fn licenses_text() -> String {
    format!(
        "{}\n{}\n{UNICODE_NOTICE}\n{DEPENDENCY_NOTICES}\n{RULE}\nInter font (SIL Open Font License 1.1)\n\n{INTER_FONT_NOTICE}\n{RULE}\nJetBrains Mono Nerd Font (SIL Open Font License 1.1)\n\n{TERMINAL_FONT_NOTICE}",
        farhelm_gui::PORTED_CODE_NOTICES,
        farhelm_supervisor::grid_input::PORTED_CODE_NOTICES,
    )
}

/// The separator `scripts/dependency-notices.py` puts between notice sections, reused so the font's section reads like
/// the others.
const RULE: &str =
    "================================================================================";

/// Run the desktop app until it quits.
///
/// Starts the embedded helm and the local supervisor, then hands the main thread to the GPUI app, which owns it until
/// the app quits (GPUI's event loop has to run there, on macOS because AppKit requires it). The window connects to the
/// embedded helm over its UI channel and shows the connection's states; it shows no sessions yet.
///
/// On Linux, a launch while the app is already open on the same state directory hands its activation token to the open
/// app, which brings its window forward, and returns at once without starting anything (`second_launch`).
///
/// A bootstrap failure, and a window that fails to open, go through [`refuse_and_exit`], the pre-window refusal path:
/// there is no window in which to show an error, and a launcher launch still needs its native surface. SIGTERM and Ctrl+C quit the app the ordinary
/// way. Quitting asks the embedded helm to stop; the local supervisor keeps running, as it always has after a quit. On
/// Linux this function then waits for the helm to finish stopping. On macOS quitting ends the process from inside
/// GPUI's event loop, so the helm gets only GPUI's quit deadline to stop and this function never returns.
///
/// # Safety
///
/// Call once from the binary's main thread, with no other threads running
/// or able to start until the process PATH has been replaced. On success
/// the login shell's stderr reader is the first thread we start.
pub unsafe fn run() -> anyhow::Result<()> {
    init_tracing();
    // A second launch of the Linux app hands its activation token to the app already open and exits, before it takes
    // or waits for the app lock (`second_launch`). A state directory that cannot be resolved is left for startup to
    // report.
    if SECOND_LAUNCH_FORWARDS
        && let Ok(state_dir) = desktop_state_dir()
        && second_launch::forward_to_running(
            &state_dir.join(second_launch::SOCKET_FILE),
            std::env::var("XDG_ACTIVATION_TOKEN").ok().as_deref(),
        )
    {
        eprintln!("farhelm-desktop: Farhelm is already open; asked it to bring its window forward");
        return Ok(());
    }
    // Checked only now, after the hand-over above: a hand-over needs no display, so a launch from a shell that has no
    // Wayland session (an SSH login, a tmux server started before the graphical login) still brings the open window
    // forward. Before this point nothing has started, which is all the refusal needs.
    if let Some(refusal) = missing_wayland(|name| std::env::var_os(name)) {
        refuse_and_exit(CANNOT_START, &refusal);
    }
    let env_shell = std::env::var("SHELL")
        .ok()
        .filter(|shell| !shell.is_empty());
    let passwd_shell = env_shell
        .is_none()
        .then(farhelm_supervisor::launch::passwd_shell_for_euid)
        .flatten();
    let shell = farhelm_supervisor::launch::resolve_shell_from(env_shell, passwd_shell);
    let login = login_path::lookup(Path::new(&shell), login_path::TIMEOUT);
    let original = std::env::var_os("PATH");
    let announcements_path = std::env::var_os(ANNOUNCEMENTS_PATH_ENV);
    let announcements_from_bell =
        announcements_path.as_deref() == Some(OsStr::new(BRICK_ANNOUNCEMENTS_PATH));
    let mut desktop =
        match bootstrap_with_login_path(login, original.as_deref(), |login, session_path| {
            let _ = INHERITED_PATH.set(original.clone());
            login
                .apply(|path| {
                    // SAFETY: run starts single-threaded. Only a failed lookup
                    // can start a reaper, and apply starts its reader afterward.
                    unsafe { std::env::set_var("PATH", path) };
                })
                .context("could not keep reading login shell error output")?;
            DesktopBootstrap::start(session_path, announcements_path)
        }) {
            Ok(desktop) => desktop,
            Err(error) => refuse_and_exit(CANNOT_START, &format!("farhelm-desktop: {error:#}")),
        };
    #[cfg(feature = "agent")]
    agent::publish_helm(&desktop)?;
    let quit_requested = quit_on_signal()?;
    let helm_shutdown = desktop.shutdown_requester();
    let frame = Rc::new(RefCell::new(window_state::FrameKeeper::load(
        desktop.state_dir().join(window_state::WINDOW_STATE_FILE),
    )));
    let quit_frame = Rc::clone(&frame);
    // From here this launch owns the state directory, so it is the one later launches hand over to. A socket that
    // cannot be made only costs the forwarding: a later launch then refuses at the app lock, as it always did.
    let quit_socket = desktop.state_dir().join(second_launch::SOCKET_FILE);
    let activations = match SECOND_LAUNCH_FORWARDS.then(|| second_launch::listen(&quit_socket)) {
        Some(Ok(receiver)) => Some(second_launch::activations(receiver)),
        Some(Err(error)) => {
            tracing::warn!("second launches cannot reach this app: {error:#}");
            None
        }
        None => None,
    };
    farhelm_gui::bootstrap::run(farhelm_gui::bootstrap::Host {
        quit_requested: Box::pin(async move {
            // A sender dropped without sending means the signal thread failed, not that anyone asked to quit, so the
            // app keeps running and only its user can quit it.
            if quit_requested.await.is_err() {
                std::future::pending::<()>().await;
            }
        }),
        on_quit: desktop_on_quit(quit_socket, helm_shutdown, quit_frame),
        // Exits the process: no window opened, so the refusal is the only way the user hears why (a machine with no
        // usable graphics driver is the realistic case). The helm dies with the process, as on any other refusal.
        on_startup_failure: Box::new(|error| {
            let message = internal_startup_failure(
                "Farhelm couldn't open its window.",
                &error,
                cfg!(target_os = "macos"),
            );
            refuse_and_exit(CANNOT_START, &format!("farhelm-desktop: {message}"))
        }),
        tab_reach: Box::new(tab_reach::current),
        helm: Some(desktop.helm_endpoint()),
        announcements_from_bell,
        licenses: licenses_text,
        window_frame: Some(frame_host(frame)),
        // A moved release gets advice on the first frame, without a feed or any way to start a check (R-K1TMQ).
        updater: updater::start(desktop.state_dir().join(APP_STATE_FILE)),
        activations,
        // The platform's status-sound player (`sound`): AppKit on a Mac, PipeWire's `pw-play` on Linux.
        player: sound::player(),
        recorder: voice::recorder(),
        // Beside the app's other private state, so uninstalling leaves it like the rest. The GUI creates it.
        voice_recordings: Some(desktop.state_dir().join("voice-recordings")),
        // The C library's local time zone (`time_zone`), which every clock time the window shows is written in.
        time_zone: time_zone::platform(),
    });
    // Linux only: GPUI's event loop has returned. Dropping the bootstrap waits for the helm the quit asked to stop.
    tracing::info!("the app quit; waiting for the embedded helm to stop");
    drop(desktop);
    tracing::info!("the embedded helm stopped");
    Ok(())
}

/// Build the app's quit handler for the work that must finish before a hard exit (R-NVVVC).
/// GPUI runs it on the main thread. It must not panic (R-PYF94), and all quit handlers together
/// get only 200 ms (R-345Y1). Retire the socket first so no second launch hands over to an app
/// that's going away, then give the helm a head start on shutdown without waiting for it.
/// Both sides of a configuration transfer can have credentials on disk (R-TV26A, R-JVDBW, R-BX66A).
/// The last pending window frame costs one small write (R-345Y1).
fn desktop_on_quit(
    quit_socket: PathBuf,
    helm_shutdown: HelmShutdown,
    quit_frame: Rc<RefCell<window_state::FrameKeeper>>,
) -> Box<dyn FnOnce()> {
    Box::new(move || {
        if SECOND_LAUNCH_FORWARDS {
            second_launch::retire(&quit_socket);
        }
        helm_shutdown.request();
        farhelm_helm::cleanup_native_downloads();
        farhelm_helm::cleanup_config_bundle_scratch();
        farhelm_helm_client::cleanup_partial_exports();
        if let Ok(mut frame) = quit_frame.try_borrow_mut() {
            frame.flush();
        }
    })
}

/// The window's side of the running updater: its readouts as a feed and its commands as closures, so the GUI crate
/// needs none of the updater's types. Every command returns at once: a check only wakes the updater's worker, and the
/// automatic-updates setting is one small state file.
fn updater_host(handle: updater::UpdaterHandle) -> farhelm_gui::desktop::UpdaterHost {
    let (first_readout, next_readout) = readout_feed(handle.subscribe());
    let (check, restart, read, set) = (handle.clone(), handle.clone(), handle.clone(), handle);
    farhelm_gui::desktop::UpdaterHost {
        first_readout,
        next_readout,
        check_now: Box::new(move || check.check_now()),
        restart_to_update: Box::new(move || restart.start_relaunch()),
        automatic_updates: Box::new(move || read.automatic_updates()),
        set_automatic_updates: Box::new(move |on| set.set_automatic_updates(on)),
        upgrade_notes: whats_new::host(env!("CARGO_PKG_VERSION")),
    }
}

/// The readout for the updater's state now, and a feed of the readouts for its later states, latest wins: each call
/// waits for the next change and reads the state then, so changes made while the window was busy collapse into one.
/// The feed ends when the updater is gone (its sender dropped).
///
/// One receiver serves every call, kept between them: a clone made per call would start from the version the clone was
/// made at and report the same change again and again. It is taken out for the wait and put back after; a wait dropped
/// halfway (only at the app's end) takes it with it, and the feed then ends.
fn readout_feed(
    mut states: tokio::sync::watch::Receiver<updater::UpdaterState>,
) -> (
    farhelm_gui::update_readout::Readout,
    farhelm_gui::desktop::updates::NextReadout,
) {
    let first = updater::readout(&states.borrow_and_update());
    let kept = Rc::new(RefCell::new(Some(states)));
    let next: farhelm_gui::desktop::updates::NextReadout = Box::new(move || {
        let kept = Rc::clone(&kept);
        Box::pin(async move {
            let mut states = kept.borrow_mut().take()?;
            states.changed().await.ok()?;
            let readout = updater::readout(&states.borrow_and_update());
            *kept.borrow_mut() = Some(states);
            Some(readout)
        })
    });
    (first, next)
}

/// Only a successful lookup can start the desktop. Keep the two paths
/// distinct (R-C9ZH7) and leave the process-wide swap to the caller so
/// the startup decision is testable without changing the environment.
fn bootstrap_with_login_path<T>(
    login: Result<login_path::LoginPath, login_path::LookupError>,
    original: Option<&OsStr>,
    start: impl FnOnce(login_path::LoginPath, &OsStr) -> anyhow::Result<T>,
) -> anyhow::Result<T> {
    let path = login.map_err(|error| anyhow::anyhow!("{error}"))?;
    let session_path =
        original.unwrap_or_else(|| OsStr::new(farhelm_supervisor::service::DEFAULT_SESSION_PATH));
    start(path, session_path)
}

/// Why this launch must refuse for want of a Wayland session, or `None` when it has one (or is not on Linux).
///
/// The Linux app draws only through Wayland: shipped builds compile GPUI's Wayland backend alone, and without a
/// Wayland display GPUI starts headless, where opening the window succeeds and draws nothing. An X11-only session would
/// then get the embedded helm and the local supervisor started behind a window nobody can see, and no word of why. So
/// the app refuses before it starts anything, through the startup refusal path, with a line that says what it needs
/// (settled by the GPUI migration's coordinator on 2026-11-13: an X11 session without Wayland gets a clear message).
/// On Linux that path writes only to stderr, so the line reaches a terminal or the journal, not a launcher's user.
///
/// Only a non-empty `WAYLAND_DISPLAY` counts, because that is the only thing GPUI picks Wayland by (`select_backend`
/// in vendor/gpui_platform_linux/src/linux/display_connection.rs); an inherited `WAYLAND_SOCKET` alone is dropped
/// unused when GPUI starts headless. `env` reads an environment variable, passed in so tests never change the process's
/// environment.
fn missing_wayland(env: impl Fn(&str) -> Option<std::ffi::OsString>) -> Option<String> {
    if !cfg!(target_os = "linux") {
        return None;
    }
    let display = env("WAYLAND_DISPLAY").is_some_and(|value| !value.is_empty());
    (!display).then(|| {
        "farhelm-desktop: the desktop app needs a Wayland session, and this one has none (WAYLAND_DISPLAY is not \
         set or empty); an X11 session without Wayland is not supported"
            .to_string()
    })
}

/// Whether a second launch hands over to the app already open (`second_launch`): only on Linux. On the Mac, Launch
/// Services brings an installed app forward by itself, and a bare development binary keeps the app lock's refusal.
const SECOND_LAUNCH_FORWARDS: bool = cfg!(target_os = "linux");

/// The window's frame host over `keeper`: the window asks it where to open, tells it every change, and says when it
/// has settled, which is when the keeper writes the record (`window_state`; the quit handler flushes it too). The
/// callbacks run on the main thread, as the quit handler does, so the keeper is shared through a `RefCell`; a borrow
/// that is somehow busy skips that one call rather than panicking inside an AppKit callback.
fn frame_host(keeper: Rc<RefCell<window_state::FrameKeeper>>) -> farhelm_gui::desktop::FrameHost {
    use farhelm_gui::desktop::{FrameFacts, FrameRect, Placement};
    use window_state::WindowRect;
    let to_window = |rect: FrameRect| WindowRect {
        x: rect.x,
        y: rect.y,
        width: rect.width,
        height: rect.height,
    };
    let displays = move |facts: &FrameFacts| -> Vec<WindowRect> {
        facts
            .displays
            .iter()
            .map(|display| to_window(display.bounds))
            .collect()
    };
    let (restored, observed) = (Rc::clone(&keeper), Rc::clone(&keeper));
    farhelm_gui::desktop::FrameHost {
        restore: Box::new(move |facts| {
            let mut keeper = restored.try_borrow_mut().ok()?;
            let monitors: Vec<_> = facts
                .displays
                .iter()
                .map(|display| window_state::Monitor {
                    id: display.id.clone(),
                    bounds: to_window(display.bounds),
                })
                .collect();
            let (placement, maximized) =
                keeper.placement(&monitors, facts.positions_trusted, facts.default_size)?;
            let frame = placement.normal;
            Some(Placement {
                display: placement.display,
                frame: FrameRect {
                    x: frame.x,
                    y: frame.y,
                    width: frame.width,
                    height: frame.height,
                },
                maximized,
            })
        }),
        observe: Box::new(move |facts, seen| {
            if let Ok(mut keeper) = observed.try_borrow_mut() {
                let seen = window_state::Observed {
                    frame: to_window(seen.frame),
                    display: seen.display,
                    maximized: seen.maximized,
                    fullscreen: seen.fullscreen,
                };
                keeper.observe(seen, &displays(&facts), facts.positions_trusted);
            }
        }),
        settled: Box::new(move || {
            if let Ok(mut keeper) = keeper.try_borrow_mut() {
                keeper.flush();
            }
        }),
    }
}

/// Turn SIGTERM and SIGINT into one quit request for the GPUI app.
///
/// The handlers are installed before this returns, so a signal that arrives while the window is still opening is not
/// lost. They are installed for the life of the process: after the first signal, further ones are swallowed rather
/// than killing the app halfway through its quit (a caller that needs it gone sooner sends SIGKILL).
fn quit_on_signal() -> anyhow::Result<tokio::sync::oneshot::Receiver<()>> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .context("starting the signal runtime")?;
    let (mut terminate, mut interrupt) = runtime.block_on(async {
        use tokio::signal::unix::{SignalKind, signal};
        anyhow::Ok((
            signal(SignalKind::terminate()).context("installing the SIGTERM handler")?,
            signal(SignalKind::interrupt()).context("installing the SIGINT handler")?,
        ))
    })?;
    let (quit, requested) = tokio::sync::oneshot::channel();
    std::thread::Builder::new()
        .name("quit-signals".into())
        .spawn(move || {
            let name = runtime.block_on(async {
                tokio::select! {
                    _ = terminate.recv() => "SIGTERM",
                    _ = interrupt.recv() => "SIGINT",
                }
            });
            tracing::info!(signal = name, "quitting on a signal");
            let _ = quit.send(());
        })
        .context("starting the signal thread")?;
    Ok(requested)
}

/// Install this process's `tracing` subscriber.
///
/// Without a subscriber, every `tracing::error!`/`warn!` this binary emits, the
/// embedded helm's included, reaches the default no-op dispatcher and simply
/// vanishes.
/// `crates/farhelm`'s CLI installs its own subscriber (`init_tracing` there)
/// for `farhelm supervisor run` and `farhelm helm checkout-config`, but those
/// are that OTHER binary's, running in a spawned subprocess; this desktop app
/// embeds a helm directly in ITS OWN process ([`DesktopBootstrap::start`])
/// and never goes through that code path, so it needs the same setup
/// independently. The desktop log filter keeps the `RUST_LOG` setting and
/// sends diagnostics to stderr.
fn init_tracing() {
    use tracing_subscriber::prelude::*;

    let rust_log = std::env::var("RUST_LOG").ok();
    tracing_subscriber::registry()
        .with(desktop_log_filter(rust_log.as_deref()))
        .with(tracing_subscriber::fmt::layer().with_writer(std::io::stderr))
        .init();
}

const CLIENT_HANDSHAKE_LOG: &str = "tungstenite::handshake::client";

/// The handshake client logs sensitive request details. Tungstenite's protocol targets log frame bodies, including
/// SSH answers on the UI channel. Exclude these targets before formatting at every user-selected log level.
fn desktop_log_filter(
    rust_log: Option<&str>,
) -> impl tracing_subscriber::Layer<tracing_subscriber::Registry> {
    use tracing_subscriber::{EnvFilter, Layer, filter::filter_fn};

    // Build-sensitive default: debug builds (the development flow's default) keep debug-level events, release stays at
    // info. `RUST_LOG` overrides both defaults.
    let default_level = if cfg!(debug_assertions) {
        "debug"
    } else {
        "info"
    };
    let env_filter = rust_log
        .and_then(|value| EnvFilter::try_new(value).ok())
        .unwrap_or_else(|| EnvFilter::new(default_level));
    filter_fn(|metadata| {
        let target = metadata.target();
        target != CLIENT_HANDSHAKE_LOG
            && target != "tungstenite::protocol"
            && !target.starts_with("tungstenite::protocol::")
    })
    .and_then(env_filter)
}

/// The embedded helm's arguments: the app's own state directory, a kernel-chosen loopback port, the payload directory a
/// development launch hands in, and the hosts an agent build's staged run registers. The devbuild launcher also asks
/// for a saved opt-out when no remote update choice exists, before the helm connects to shared remote hosts.
///
/// `ensure_hosts` is `None` in every build but an agent build given `FARHELM_DESKTOP_AGENT_ENSURE_HOSTS`
/// (`agent::ENSURE_HOSTS_ENV`), so an installed app never registers a host the user did not add. Split out of
/// [`DesktopBootstrap::start`] so a test can start a helm from exactly the arguments the app passes.
fn embedded_helm_args(
    state_dir: PathBuf,
    ensure_hosts: Option<PathBuf>,
    ssh_askpass_program: Option<PathBuf>,
    devbuild: bool,
    announcements_path: Option<std::ffi::OsString>,
) -> farhelm_helm::HelmArgs {
    farhelm_helm::HelmArgs {
        // The embedded helm is an internal implementation detail of this
        // process. Port 0 lets the kernel choose a fresh loopback port for
        // each launch, so another local process cannot predict or reserve a
        // stable endpoint before the desktop starts.
        port: 0,
        state_dir,
        devbuild,
        // A failed lookup never reaches bootstrap (R-PH6ZJ).
        desktop_login_path_available: Some(true),
        ssh_askpass_program,
        ensure_hosts,
        payload_dir: helm_payload_dir(),
        announcements_path,
        // The installed app is the one launch that checks for announcements; tests that start a helm from these
        // arguments switch it off again.
        check_announcements: true,
        backstop_refresh_secs: None,
    }
}

/// The app-owned processes and authentication state kept alive by `main`.
pub struct DesktopBootstrap {
    /// Loopback origin of the embedded helm, e.g. `http://127.0.0.1:41233`.
    base: String,
    /// The address the embedded helm bound, kept as the helm reported it so the GPUI app's endpoint cannot fail to
    /// form.
    addr: std::net::SocketAddr,
    /// The GUI's in-memory credential for this launch, minted by the embedded
    /// helm ([`farhelm_helm::EmbeddedReady`]). Never persisted.
    native_device_secret: String,
    /// The state root was resolved and made private during bootstrap.
    state_dir: PathBuf,
    /// Owned as an option because `Drop` must move the handle out to join it.
    /// The monitor itself owns the helm handle and reports any unexpected
    /// completion before this orderly-shutdown join returns.
    helm_monitor: Option<std::thread::JoinHandle<()>>,
    /// The embedded server's graceful lifetime edge. Dropping this sender is
    /// also shutdown, which covers partial construction failures.
    helm_shutdown: Option<tokio::sync::oneshot::Sender<()>>,
    /// Separates expected teardown from a fatal post-readiness completion in
    /// the independent monitor thread.
    expected_helm_shutdown: Arc<AtomicBool>,
}

impl DesktopBootstrap {
    /// Discover, start or replace the local supervisor and own one embedded
    /// helm.
    ///
    /// An answering supervisor is reused unchanged unless it is the one an
    /// earlier launch of the app started (by its record) and runs another
    /// program than this launch would start; see [`plan_local_supervisor`].
    /// A supervisor this launch starts is detached and outlives the app; it
    /// is monitored only until startup is done.
    fn start(
        session_start_path: &OsStr,
        announcements_path: Option<std::ffi::OsString>,
    ) -> anyhow::Result<Self> {
        // Before the embedded helm, and before a supervisor this launch
        // starts, which inherits the limit (R-5EKAR).
        farhelm_supervisor::open_files::raise_soft_limit();
        let state_dir = desktop_state_dir()?;
        let devbuild = std::env::var_os(DEVBUILD_ENV).is_some_and(|value| value == "1");
        // The hosts a staged agent run registers before the helm serves (`agent::ENSURE_HOSTS_ENV`). Every other build
        // registers no hosts at startup.
        #[cfg(feature = "agent")]
        let ensure_hosts = std::env::var_os(agent::ENSURE_HOSTS_ENV).map(PathBuf::from);
        #[cfg(not(feature = "agent"))]
        let ensure_hosts = None;
        let runtime =
            tokio::runtime::Runtime::new().context("starting desktop bootstrap runtime")?;
        runtime.block_on(farhelm_supervisor::ensure_private_dir(&state_dir))?;

        // Also holds this app's own version for the rest of the process, so
        // it must come before discovery probes anything or a supervisor is
        // spawned from it (see `bundle::supervisor_farhelm`).
        let farhelm = bundled_farhelm()?;
        // The program this launch would start is read before anything is
        // spawned from it: the record of a supervisor started from it must
        // name the file it was started from, not one put at that path later
        // (see `farhelm_supervisor::managed_supervisor`).
        let absolute = std::path::absolute(&farhelm)
            .context("resolving the managed supervisor program path")?;
        let program = ProgramFile::read(&absolute).with_context(|| {
            format!(
                "reading the managed supervisor program {}",
                absolute.display()
            )
        })?;
        // The whole decision, and any stop or start, happens under the
        // helm's lock (what an open app's embedded helm holds), taken before
        // anything is read: an open app makes the launch refuse before it
        // touches anything, and two launches cannot act on what they saw
        // before the other changed it. Every writer and remover of the
        // supervisor record holds this lock (uninstall takes it too), so
        // what is read here stays true until it is released, just before
        // this launch's own embedded helm takes the same lock below. A
        // launch that slips in between makes a fresh decision of its own.
        let app_lock = refuse_if_app_open(&state_dir, LAUNCH_LOCK_WAIT)?;
        let own = own_supervisor(&state_dir);
        let found = discovered(
            runtime.block_on(farhelm_helm::discover_local_supervisor(
                &farhelm, &state_dir,
            )),
            own.is_some(),
        )?;
        let spawn = SpawnInputs {
            farhelm: &farhelm,
            absolute: &absolute,
            program: &program,
            state_dir: &state_dir,
            session_start_path,
        };
        let plan = plan_local_supervisor(
            own.map(|own| {
                let current = own.started_from(&program);
                (own, current)
            }),
            found,
        );
        // The child is held only while startup runs, so that a supervisor
        // this launch started that exits early is reported, with its reason.
        // It runs detached and outlives the app: the handle is dropped without
        // waiting for it, and nothing stops it when the app quits.
        let mut supervisor = match plan {
            SupervisorPlan::Reuse => None,
            SupervisorPlan::Spawn => {
                spawn.check_prerequisites()?;
                let log = spawn.open_log()?;
                Some(spawn.spawn(log)?)
            }
            SupervisorPlan::Replace { own, wait_first } => {
                // Everything that could refuse comes first: a launch that
                // would refuse anyway must not have stopped the supervisor
                // that was serving the user. That includes a new program
                // file that cannot run at all, which discovery cannot tell
                // apart from a predecessor that does not answer, and a log
                // that cannot be opened.
                spawn.check_prerequisites()?;
                spawn.check_program_runs()?;
                let log = spawn.open_log()?;
                let answered = wait_first
                    && runtime.block_on(await_own_supervisor_answering(
                        &own,
                        MANAGED_SUPERVISOR_SERVING_WAIT,
                        || local_supervisor_answers(&farhelm, &state_dir),
                    )) == OwnSupervisorWait::Answered;
                if answered {
                    None
                } else {
                    // Under the lock no other launch can have started one
                    // meanwhile. A supervisor started by hand in this window
                    // races the new one for the state directory; if it wins,
                    // this launch fails to start, and the next launch
                    // reuses it.
                    stop_own_supervisor(&own, &state_dir)?;
                    Some(spawn.spawn(log)?)
                }
            }
        };
        ensure_managed_supervisor_running(&mut supervisor)?;
        if let Some(supervisor) = &mut supervisor {
            runtime.block_on(await_managed_supervisor_serving(
                supervisor,
                MANAGED_SUPERVISOR_SERVING_WAIT,
                || local_supervisor_answers(&farhelm, &state_dir),
            ))?;
        }
        drop(app_lock);

        let (ready_tx, ready_rx) = mpsc::channel::<farhelm_helm::EmbeddedReady>();
        let (shutdown_tx, shutdown_rx) = tokio::sync::oneshot::channel();
        let helm_state = state_dir.clone();
        let helm = std::thread::Builder::new()
            .name("farhelm-embedded-helm".to_string())
            .spawn(move || {
                farhelm_helm::run_embedded(
                    embedded_helm_args(
                        helm_state,
                        ensure_hosts,
                        Some(farhelm),
                        devbuild,
                        announcements_path,
                    ),
                    Some(std::sync::Arc::new(|url: &str| {
                        webbrowser::open(url).map_err(|error| error.to_string())
                    })),
                    // Resolve on the native side. An unavailable Downloads
                    // folder refuses a save.
                    dirs::download_dir().map(|directory| farhelm_helm::NativeDownloads {
                        directory,
                        opener: std::sync::Arc::new(open_saved_file),
                    }),
                    ready_tx,
                    shutdown_rx,
                )
            })
            .context("starting embedded helm thread")?;
        let helm_deadline = std::time::Instant::now() + DESKTOP_STARTUP_TIMEOUT;
        let ready = loop {
            ensure_managed_supervisor_running(&mut supervisor)?;
            let remaining = helm_deadline.saturating_duration_since(std::time::Instant::now());
            if remaining.is_zero() {
                return Err(startup_error(
                    "the helm didn't finish starting within 30 seconds",
                ));
            }
            match ready_rx.recv_timeout(std::cmp::min(remaining, Duration::from_millis(100))) {
                Ok(ready) => break ready,
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    return Err(helm_ended_before_readiness(helm.join()));
                }
                Err(mpsc::RecvTimeoutError::Timeout) => continue,
            }
        };
        ensure_managed_supervisor_running(&mut supervisor)?;
        let expected_helm_shutdown = Arc::new(AtomicBool::new(false));
        let monitor_expected = Arc::clone(&expected_helm_shutdown);
        let helm_monitor = std::thread::Builder::new()
            .name("farhelm-embedded-helm-monitor".to_string())
            .spawn(move || {
                let completion = helm.join();
                if !monitor_expected.load(Ordering::Acquire) {
                    // Readiness comes well before the window (the rest of
                    // bootstrap still has to run), so this can fire while
                    // nothing is on screen yet; the common refusal path gives
                    // a launcher launch its native surface either way, and an
                    // alert after the window has vanished is still the right
                    // outcome for a helm that died under it.
                    refuse_and_exit(HELM_ENDED, &helm_ended_message(completion));
                }
            })
            .context("starting embedded helm monitor")?;
        // Every `?` below drops `shutdown_tx`, which stops the embedded helm
        // cleanly, and the monitor above would then refuse with "Farhelm
        // stopped unexpectedly", racing the real startup error through the
        // same refusal path (on macOS, two native alerts, or the wrong
        // one). Until startup succeeds and `Drop for DesktopBootstrap` takes
        // over, this guard marks that shutdown as expected. It is declared
        // after `shutdown_tx`, so it drops first and the flag is set before
        // the helm can observe the dropped sender.
        let mut startup_failure =
            ExpectHelmShutdownUnlessDisarmed(Some(Arc::clone(&expected_helm_shutdown)));
        let addr = ready.addr;
        let base = format!("http://{addr}");
        let native_secret = ready.native_device_secret;
        runtime.block_on(await_local_supervisor(
            &base,
            &state_dir,
            &native_secret,
            &mut supervisor,
        ))?;

        // Rewrite the state file once, before any window exists. A file from
        // an older build still holds that build's device secrets, and this
        // drops them at launch; a file that cannot be read or written fails
        // here, on the pre-window refusal path, instead of later inside the
        // window.
        let state_path = state_dir.join(APP_STATE_FILE);
        update_state(&state_path, |_| {})?;

        startup_failure.disarm();
        Ok(Self {
            base,
            addr,
            native_device_secret: native_secret,
            state_dir,
            helm_monitor: Some(helm_monitor),
            helm_shutdown: Some(shutdown_tx),
            expected_helm_shutdown,
        })
    }

    /// Loopback origin of this process's embedded helm.
    pub fn api_base(&self) -> &str {
        &self.base
    }

    /// Where the GPUI app's UI channel reaches the embedded helm, with this launch's device credential.
    pub fn helm_endpoint(&self) -> farhelm_helm_client::HelmEndpoint {
        farhelm_helm_client::HelmEndpoint::new(self.addr, self.native_device_secret.as_str())
    }

    /// The GUI's credential for the embedded helm: valid for this process only.
    pub fn native_device_secret(&self) -> &str {
        &self.native_device_secret
    }

    /// The private, already-created state directory this launch resolved.
    pub fn state_dir(&self) -> &Path {
        &self.state_dir
    }

    /// A handle that asks the embedded helm to stop without waiting for it, for the GUI's quit handler, which runs
    /// under GPUI's 200 ms quit deadline. Dropping the bootstrap afterwards still waits for the helm to finish. Only the
    /// first requester can stop the helm; a later one does nothing.
    pub fn shutdown_requester(&mut self) -> HelmShutdown {
        HelmShutdown {
            shutdown: self.helm_shutdown.take(),
            expected: Arc::clone(&self.expected_helm_shutdown),
        }
    }
}

/// Asks the embedded helm to stop; see [`DesktopBootstrap::shutdown_requester`].
///
/// Dropping it without [`Self::request`] also marks the helm's stop as expected: the dropped sender stops the helm, and
/// that must not read as the helm dying. GPUI can drop its quit handlers uncalled (when the app is torn down while the
/// quit callback cannot borrow it), and the helm's monitor would otherwise show a false "stopped unexpectedly" refusal.
pub struct HelmShutdown {
    shutdown: Option<tokio::sync::oneshot::Sender<()>>,
    expected: Arc<AtomicBool>,
}

impl HelmShutdown {
    /// Ask the helm to stop. Marks the stop as expected first, so the helm's monitor does not report it as the helm
    /// dying.
    pub fn request(mut self) {
        self.expected.store(true, Ordering::Release);
        if let Some(shutdown) = self.shutdown.take() {
            let _ = shutdown.send(());
        }
    }
}

impl Drop for HelmShutdown {
    fn drop(&mut self) {
        // Before the sender drops (fields drop after this body), so the monitor sees the flag first.
        self.expected.store(true, Ordering::Release);
    }
}

/// Marks the embedded helm's shutdown as expected when dropped, unless
/// disarmed: armed across the fallible tail of [`DesktopBootstrap::start`],
/// where an early return stops the helm on purpose and its monitor must not
/// report that as the helm dying.
struct ExpectHelmShutdownUnlessDisarmed(Option<Arc<AtomicBool>>);

impl ExpectHelmShutdownUnlessDisarmed {
    /// Startup succeeded; the returned bootstrap's own `Drop` owns the flag.
    fn disarm(&mut self) {
        self.0 = None;
    }
}

impl Drop for ExpectHelmShutdownUnlessDisarmed {
    fn drop(&mut self) {
        if let Some(expected) = self.0.take() {
            expected.store(true, Ordering::Release);
        }
    }
}

/// Stops the embedded helm and waits for it. The supervisor is left running:
/// it outlives the app by design. On Linux a quit reaches this `Drop` after
/// GPUI's event loop returns ([`run`]); on macOS GPUI ends the process from
/// inside its event loop first, so this never runs on a quit there.
impl Drop for DesktopBootstrap {
    fn drop(&mut self) {
        self.expected_helm_shutdown.store(true, Ordering::Release);
        if let Some(shutdown) = self.helm_shutdown.take() {
            let _ = shutdown.send(());
        }
        if let Some(monitor) = self.helm_monitor.take() {
            let _ = monitor.join();
        }
    }
}

/// What startup does about the local supervisor. `T` is the app's own
/// supervisor from an earlier launch, carried into the one plan that acts on
/// it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SupervisorPlan<T> {
    /// Use the supervisor that answers, as it is.
    Reuse,
    /// Start one: none answers and none of the app's own is running.
    Spawn,
    /// Stop the app's own supervisor the orderly way, then start one.
    /// `wait_first` when it runs the current program but does not answer:
    /// it may still be starting, so startup first gives it a while to
    /// answer and reuses it if it does.
    Replace { own: T, wait_first: bool },
}

/// Decide what startup does about the local supervisor.
///
/// A supervisor the app did not start (no matching record) is an ownership
/// boundary: reused if it answers, never stopped, and only absence permits
/// starting one. The app's own supervisor is replaced when it runs another
/// program than this launch would start (an update, or a development build
/// replacing the file), and when it does not answer at all (wedged, holding
/// the state directory without serving), and reused otherwise. Comparing
/// program files rather than versions matters: every untagged build reports
/// the same version, so a version comparison would leave each development
/// build after the first talking to the first one's supervisor.
///
/// A current-program supervisor that does not answer gets a wait first,
/// whether nothing is listening or its hello fails: it may still be
/// starting. Before it binds its socket it waits for the state directory or
/// migrates its database after an update; after binding it runs startup
/// sweeps (`Supervisor::serve`: the launch directory, the repository cache,
/// attachment reconciliation) before it accepts, so a probe in that window
/// connects but gets no hello. Only after the wait is it treated as wedged.
/// The extra wait costs only a supervisor that really is wedged, which is
/// rare; stopping a healthy slow one would interrupt its startup.
///
/// The record never proves that the answering supervisor is the recorded
/// process. When another program's supervisor of the app's own is stopped
/// while a supervisor started by hand answers, this launch's new supervisor
/// loses the state directory to it and this launch fails to start; the next
/// launch finds no supervisor of its own and reuses the hand-started one.
///
/// `own` is the app's own supervisor (its record matched a live process; see
/// [`own_supervisor`]) with whether it was started from the program file this
/// launch would start (same resolved path, same device and inode). A failed
/// discovery without one never reaches the planner ([`discovered`] refuses
/// it); it is mapped to `Reuse`, the plan that touches nothing.
fn plan_local_supervisor<T>(own: Option<(T, bool)>, found: Discovered) -> SupervisorPlan<T> {
    match (own, found) {
        (None, Discovered::Absent) => SupervisorPlan::Spawn,
        (None, Discovered::Answering | Discovered::Failed) => SupervisorPlan::Reuse,
        (Some((own, false)), _) => SupervisorPlan::Replace {
            own,
            wait_first: false,
        },
        (Some(_), Discovered::Answering) => SupervisorPlan::Reuse,
        (Some((own, true)), Discovered::Absent | Discovered::Failed) => SupervisorPlan::Replace {
            own,
            wait_first: true,
        },
    }
}

/// A version-skew reply to the hello still means a supervisor is answering.
/// Forward probe errors so each startup wait can apply its own error policy.
async fn local_supervisor_answers(farhelm: &Path, state_dir: &Path) -> anyhow::Result<bool> {
    Ok(
        farhelm_helm::discover_local_supervisor(farhelm, state_dir).await?
            == farhelm_helm::LocalSupervisorDiscovery::Answering,
    )
}

/// How waiting for the app's own non-answering supervisor ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OwnSupervisorWait {
    /// It answered: it was still starting, not wedged.
    Answered,
    /// It is gone, no longer the recorded process, or could not be read
    /// (the stop that follows re-reads it and refuses if it still cannot).
    Gone,
    /// It neither answered nor went within the wait.
    TimedOut,
}

/// Give the app's own supervisor that runs the current program but did not
/// answer up to `wait` to start answering, before startup treats it as
/// wedged.
///
/// A supervisor can be legitimately silent for a while: waiting for the
/// state directory a just-quit predecessor held (`STATE_DIR_CLAIM_WAIT`),
/// or a slow first start after an update (a database migration). Stopping it
/// then, and killing it if it does not stop within the grace, could
/// interrupt a migration, and a user who relaunches during that window
/// would loop. `answers` is the probe (startup passes the same
/// hello-based discovery); a probe error counts as not answering yet.
async fn await_own_supervisor_answering<P, F>(
    own: &ManagedSupervisor,
    wait: Duration,
    mut answers: P,
) -> OwnSupervisorWait
where
    P: FnMut() -> F,
    F: std::future::Future<Output = anyhow::Result<bool>>,
{
    let deadline = tokio::time::Instant::now() + wait;
    loop {
        if own.observe() != Ok(Observation::Matches) {
            return OwnSupervisorWait::Gone;
        }
        // Each probe is bounded by what is left of the wait, so one slow
        // probe cannot stretch it, and none starts once the wait is over.
        let left = deadline.saturating_duration_since(tokio::time::Instant::now());
        if left.is_zero() {
            return OwnSupervisorWait::TimedOut;
        }
        if matches!(tokio::time::timeout(left, answers()).await, Ok(Ok(true))) {
            return OwnSupervisorWait::Answered;
        }
        tokio::time::sleep(Duration::from_millis(500).min(left)).await;
    }
}

/// The launch lock: the helm's lock in `state_dir`, which every launch takes
/// before it reads the supervisor record, so the whole decision is made on a
/// snapshot no other launch or uninstall can change; or a refusal when an
/// open app (its embedded helm) or another launch holds it.
///
/// The open-app refusal is the second reason it is taken this early: a
/// second launch whose program differs (the Linux desktop app after a
/// rebuild, or `open -n` on the Mac) would otherwise stop the supervisor
/// serving the open app and only then refuse at the helm's own lock. The
/// file is created if missing (0600, the helm's mode); it is released before
/// this launch's own embedded helm takes it.
///
/// A brief holder (an offline `farhelm helm token show`, say) is waited out
/// for up to `wait`; startup passes [`LAUNCH_LOCK_WAIT`].
fn refuse_if_app_open(state_dir: &Path, wait: Duration) -> anyhow::Result<File> {
    use std::os::unix::fs::OpenOptionsExt as _;
    let path = state_dir.join(farhelm_helm::HELM_LOCK_FILE);
    let file = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .mode(0o600)
        .open(&path)
        .with_context(|| format!("opening {}", path.display()))?;
    let deadline = std::time::Instant::now() + wait;
    loop {
        match file.try_lock() {
            Ok(()) => return Ok(file),
            Err(std::fs::TryLockError::WouldBlock) if std::time::Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(100));
            }
            Err(std::fs::TryLockError::WouldBlock) => bail!(
                "Farhelm appears to be already open for {} (another process holds its launch lock); \
                 nothing was changed",
                state_dir.display()
            ),
            Err(std::fs::TryLockError::Error(error)) => {
                return Err(error).with_context(|| format!("locking {}", path.display()));
            }
        }
    }
}

/// What discovery found, for [`plan_local_supervisor`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Discovered {
    /// A supervisor completed the hello.
    Answering,
    /// Positively nothing listening.
    Absent,
    /// The discovery failed (the socket accepted but no hello came back
    /// within the probe timeout, say): only possible to act on for the app's
    /// own supervisor. Not proof of a wedge: a supervisor running its
    /// post-bind startup sweeps looks the same.
    Failed,
}

/// Classify a discovery result.
///
/// A discovery that failed outright (the socket accepted but the hello
/// never came back within the probe timeout, say) is fatal when no
/// supervisor of the app's own is running: the app cannot tell what holds
/// the state directory and must not start a rival. When the app's own
/// supervisor is running (`own`), the same failure means that supervisor is
/// not serving: still starting, or wedged and holding its socket and state
/// directory, which is the case the replacement exists for (the planner
/// waits before treating it as wedged). A failure that comes from
/// this launch's own program not running at all also lands here; the
/// replacement path checks that the program runs before it stops anything.
fn discovered(
    discovery: anyhow::Result<farhelm_helm::LocalSupervisorDiscovery>,
    own: bool,
) -> anyhow::Result<Discovered> {
    match discovery {
        Ok(farhelm_helm::LocalSupervisorDiscovery::Answering) => Ok(Discovered::Answering),
        Ok(farhelm_helm::LocalSupervisorDiscovery::Absent) => Ok(Discovered::Absent),
        Err(error) if own => {
            tracing::warn!(
                error = format!("{error:#}"),
                "the supervisor an earlier launch started does not answer"
            );
            Ok(Discovered::Failed)
        }
        Err(error) => Err(error),
    }
}

/// The record of the supervisor an earlier launch started in `state_dir`,
/// when it still describes a live process exactly (pid, start identity and
/// running program; see `ManagedSupervisor::observe`).
///
/// Anything less is "not ours": no record, a damaged one, a process that is
/// gone or runs something else, or one that could not be read (logged).
/// That is the safe direction, since a supervisor that is not ours is never
/// stopped.
///
/// A recorded supervisor that reads as gone is first given a few seconds to
/// finish exiting (`ManagedSupervisor::wait_exited`). One that died on its
/// own just before this launch can still hold the state directory's lock
/// and its socket while its last threads exit, and discovery would then
/// reach a dying listener and refuse the launch for a supervisor it cannot
/// identify. One still exiting after the wait is logged and treated as
/// gone, leaving discovery and the new supervisor's claim to deal with it.
fn own_supervisor(state_dir: &Path) -> Option<ManagedSupervisor> {
    let record = match ManagedSupervisor::read(state_dir) {
        Ok(record) => record?,
        Err(error) => {
            tracing::warn!(%error, "reading the desktop app's supervisor record");
            return None;
        }
    };
    match record.observe() {
        Ok(Observation::Matches) => Some(record),
        Ok(Observation::Gone) => {
            match record.wait_exited() {
                Ok(true) => {}
                Ok(false) => tracing::warn!(
                    pid = record.pid,
                    "the supervisor an earlier launch started is still exiting"
                ),
                Err(error) => tracing::warn!(
                    pid = record.pid,
                    %error,
                    "could not check whether the supervisor an earlier launch started has \
                     finished exiting"
                ),
            }
            None
        }
        Ok(Observation::RunsSomethingElse) => None,
        Err(error) => {
            tracing::warn!(
                pid = record.pid,
                %error,
                "could not check the supervisor an earlier launch started; leaving it alone"
            );
            None
        }
    }
}

/// Stop the app's own supervisor from an earlier launch, so this launch can
/// start the current one.
///
/// The orderly stop first (SIGTERM, which closes its terminal-output
/// clients in order), and a kill only after [`ORDERLY_STOP_GRACE`]: this is
/// the app's own supervisor, and a wedged one would otherwise keep the
/// state directory forever. Its record goes once it is confirmed gone,
/// which the stop reports only when no thread of it can run any more: an
/// exiting supervisor holds the state directory's lock and its socket until
/// its last thread has finished, and the supervisor this launch starts next
/// needs both. A stop that cannot be confirmed refuses startup, keeping the
/// record, and so does one whose supervisor is still exiting after the
/// stop's few seconds.
fn stop_own_supervisor(own: &ManagedSupervisor, state_dir: &Path) -> anyhow::Result<()> {
    tracing::info!(
        pid = own.pid,
        program = %own.program.display(),
        "replacing the supervisor an earlier launch started"
    );
    match own
        .stop(ORDERLY_STOP_GRACE, true)
        .map_err(|error| anyhow::anyhow!("stopping the previous local supervisor: {error}"))?
    {
        StopOutcome::AlreadyGone | StopOutcome::Stopped => {}
        StopOutcome::Killed => tracing::warn!(
            pid = own.pid,
            "the previous local supervisor ignored the orderly stop and was killed"
        ),
        StopOutcome::StillRunning => bail!(
            "the previous local supervisor (process {}) did not stop, even when killed",
            own.pid
        ),
        StopOutcome::StillExiting => bail!(
            "the previous local supervisor (process {}) had not finished exiting a few \
             seconds after it ended; open Farhelm again in a moment",
            own.pid
        ),
    }
    if let Err(error) = ManagedSupervisor::remove(state_dir) {
        tracing::warn!(%error, "removing the previous supervisor's record");
    }
    Ok(())
}

/// The supervisor's log file in its state directory: the supervisor writes
/// its diagnostics there because it outlives the app whose stderr it used to
/// share (and a long-lived process must not hold a stderr that can go away;
/// a closed stderr once panicked one).
const SUPERVISOR_LOG: &str = "supervisor.log";

/// The previous log, kept once when the log is rotated.
const SUPERVISOR_LOG_PREVIOUS: &str = "supervisor.log.1";

/// The size at which a launch that starts a supervisor rotates its log
/// first. The bound is per start: a supervisor that runs for weeks appends
/// to one file for that long.
const SUPERVISOR_LOG_ROTATE_AT: u64 = 16 * 1024 * 1024;

/// Open the supervisor's log for appending (private, created if missing).
fn open_supervisor_log(state_dir: &Path) -> io::Result<File> {
    use std::os::unix::fs::OpenOptionsExt as _;
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .mode(0o600)
        .open(state_dir.join(SUPERVISOR_LOG))
}

/// The log a supervisor about to start should write to: `kept` (an open
/// append handle on `supervisor.log`) unless the log has reached
/// [`SUPERVISOR_LOG_ROTATE_AT`], in which case it is moved aside as
/// [`SUPERVISOR_LOG_PREVIOUS`] (replacing an older one) and a fresh one
/// opened.
///
/// Best-effort by design: it runs after a predecessor may have been
/// stopped, so a rotation that fails must not refuse the start; it is
/// logged and `kept` is used. Called only when a supervisor is about to be
/// started under the launch lock, so no supervisor the app knows of is
/// writing the file.
fn rotated_supervisor_log(state_dir: &Path, kept: File) -> File {
    if kept
        .metadata()
        .map_or(true, |metadata| metadata.len() < SUPERVISOR_LOG_ROTATE_AT)
    {
        return kept;
    }
    let rotated = std::fs::rename(
        state_dir.join(SUPERVISOR_LOG),
        state_dir.join(SUPERVISOR_LOG_PREVIOUS),
    )
    .and_then(|()| open_supervisor_log(state_dir));
    match rotated {
        Ok(fresh) => fresh,
        Err(error) => {
            tracing::warn!(%error, "rotating the supervisor log; appending to it instead");
            kept
        }
    }
}

/// Set before [`run`] replaces PATH. An absent PATH must stay absent
/// on relaunch, even though sessions get a default in that case.
static INHERITED_PATH: std::sync::OnceLock<Option<std::ffi::OsString>> = std::sync::OnceLock::new();

/// Start the next app instance with the PATH this one was started with.
///
/// Restart to update and the missing-version reopen start the next instance
/// through `open -n`, and an app opened that way inherits the opener's
/// environment. Without this the next instance would take the login PATH as
/// the PATH it was started with and hand it to a supervisor it starts as the
/// sessions' starting PATH, so sessions' login shells would run their startup
/// files over another login shell's result (R-C9ZH7, on why that reorders
/// PATH).
fn restore_inherited_path(command: &mut Command) {
    apply_inherited_path(command, INHERITED_PATH.get());
}

/// [`restore_inherited_path`] with the recorded value passed in, so tests
/// need no process-wide state.
fn apply_inherited_path(command: &mut Command, inherited: Option<&Option<std::ffi::OsString>>) {
    match inherited {
        None => {}
        Some(Some(path)) => {
            command.env("PATH", path);
        }
        Some(None) => {
            command.env_remove("PATH");
        }
    }
}

/// Give an owned child its own session so it cannot take over the desktop's
/// launching terminal or receive signals aimed at that terminal.
fn detach_from_terminal(command: &mut Command) {
    // SAFETY: setsid is async-signal-safe and the closure captures nothing.
    unsafe {
        command.pre_exec(|| {
            if libc::setsid() == -1 {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        });
    }
}

/// What starting the managed supervisor needs, gathered once so both the
/// plain start and the replacement use the same checks and command.
struct SpawnInputs<'a> {
    /// The program as the app names it (possibly a relative developer
    /// override), used for the command itself.
    farhelm: &'a Path,
    /// `farhelm` resolved to an absolute path: what the session program
    /// check and `program` are about, whatever spelling the command uses.
    absolute: &'a Path,
    /// `absolute`'s file, read before the spawn, for the record.
    program: &'a ProgramFile,
    state_dir: &'a Path,
    /// The app's inherited PATH, or `DEFAULT_SESSION_PATH` if absent.
    /// Only session children start from it, since their login shells run again.
    session_start_path: &'a OsStr,
}

impl SpawnInputs<'_> {
    /// Refuse when the program this launch would start cannot run at all
    /// (not executable, a missing loader, a damaged file): checked before a
    /// replacement stops the supervisor that is running, since nothing else
    /// would notice until after the stop. Runs `<program> --version`, bounded
    /// in time.
    fn check_program_runs(&self) -> anyhow::Result<()> {
        let mut child = Command::new(self.farhelm)
            .arg("--version")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .with_context(|| format!("running {}", self.farhelm.display()))?;
        let deadline = std::time::Instant::now() + Duration::from_secs(10);
        loop {
            if let Some(status) = child.try_wait()? {
                if status.success() {
                    return Ok(());
                }
                bail!("{} --version failed with {status}", self.farhelm.display());
            }
            if std::time::Instant::now() >= deadline {
                let _ = child.kill();
                let _ = child.wait();
                bail!(
                    "{} --version did not finish within 10 seconds",
                    self.farhelm.display()
                );
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// Open the supervisor's log for appending. Called before anything is
    /// stopped, so a log that cannot be opened refuses the launch while the
    /// old supervisor still runs; rotation happens later, at the spawn, and
    /// falls back to this handle.
    fn open_log(&self) -> anyhow::Result<File> {
        open_supervisor_log(self.state_dir)
            .with_context(|| format!("opening the supervisor log in {}", self.state_dir.display()))
    }

    /// Refuse before anything is started or stopped when the supervisor
    /// could not run: a session program path the shell cannot use.
    fn check_prerequisites(&self) -> anyhow::Result<()> {
        // Resolve a relative developer override before checking the
        // session PATH folder: its working directory can supply a colon.
        // Returning the refusal here gives startup's existing alert the
        // same folder and reason as the child would report on stderr.
        let session_program = farhelm_supervisor::app_bundle::versioned_program(self.absolute)
            .map_or_else(|| self.absolute.to_path_buf(), |program| program.forwarder);
        farhelm_supervisor::launch::validate_session_program_path(&session_program)?;
        Ok(())
    }

    /// Start the supervisor detached, and record it as the app's own.
    ///
    /// Detached means its own session (`setsid`: no controlling terminal, so
    /// a terminal's Ctrl-C or hangup aimed at a terminal-launched app never
    /// reaches it), stdin and stdout on `/dev/null`, and stderr to its log
    /// in the state directory. It is no longer tethered on stdin
    /// (`--exit-on-stdin-close` stays a supervisor option for tests); it
    /// keeps running after the app quits, as a Linux supervisor runs under
    /// systemd.
    ///
    /// The record is written right after the spawn. A crash in between
    /// leaves a supervisor without a record, which later launches treat as
    /// not the app's own: reused while it answers, and not replaced on an
    /// update until it exits. A record that cannot be written is logged and
    /// has the same effect.
    fn spawn(&self, log: File) -> anyhow::Result<StartedSupervisor> {
        let log = rotated_supervisor_log(self.state_dir, log);
        // Of the log it writes to, so read only once a full one is moved aside.
        let log_start = log.metadata().ok().map(|metadata| metadata.len());
        let mut command = self.command(log);
        detach_from_terminal(&mut command);
        let child = command.spawn().with_context(|| {
            format!(
                "starting the managed supervisor child through the farhelm at {}",
                self.farhelm.display()
            )
        })?;
        // A child already gone gets no record; startup's liveness check
        // reports why it went.
        if let Some(record) = ManagedSupervisor::for_process(child.id(), self.program)
            && let Err(error) = record.write(self.state_dir)
        {
            tracing::warn!(
                %error,
                "recording the supervisor this launch started; later launches will treat it as not the app's own"
            );
        }
        Ok(StartedSupervisor {
            child,
            log: self.state_dir.join(SUPERVISOR_LOG),
            log_start,
        })
    }

    /// The supervisor's command: its arguments, its streams and what it does
    /// not inherit from the app (R-XRXV5). Everything it inherits also reaches
    /// every session it starts, long after this app has quit. Separate from
    /// [`spawn`](Self::spawn) so that a test can read the environment without
    /// starting anything.
    fn command(&self, log: File) -> Command {
        use farhelm_supervisor::service::SESSION_START_PATH_ENV;
        let mut command = Command::new(self.farhelm);
        command
            .args(["supervisor", "run", "--state-dir"])
            .arg(self.state_dir)
            // Its tool lookups use the app's login PATH. Pass the earlier
            // PATH separately so a session's login shell starts as before.
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(log)
            // The payload directory is this app's embedded helm's setting
            // alone. Inherited, it would reach every session shell the
            // supervisor starts, so a desktop binary started directly
            // from one would silently push this launch's payloads,
            // possibly long after the app that set it has quit.
            .env_remove("FARHELM_HELM_PAYLOAD_DIR")
            // A brick-test announcement feed belongs to this launch alone.
            .env_remove(ANNOUNCEMENTS_PATH_ENV)
            // The devbuild flag names this helm alone. A new app started from
            // one of its sessions must use its own update default.
            .env_remove(DEVBUILD_ENV)
            // The scripted provisioning backend's switch, which an agent
            // build's test runs pass (`scripts/gui-agent.py start
            // --scripted-hosts`), is this app's embedded helm's alone for the
            // same reason: inherited, it would reach every session shell, where
            // a debug helm started on this same state directory would fake its
            // hosts too (one with any other state directory refuses to start).
            .env_remove("FARHELM_E2E_PROVISIONING_BACKEND_DIR")
            // The reopen marker is for this one reopened app alone (design,
            // section 1: at most once). Inherited, it would reach every
            // session, where a Farhelm started from one would take it as its
            // own: refusing as "replaced by another installation", or never
            // reopening itself.
            .env_remove(bundle::REOPENED_ENV)
            .env(SESSION_START_PATH_ENV, self.session_start_path);
        // An app opened from inside a session has that session's variables.
        // With them, stopping the session could end the supervisor too.
        farhelm_supervisor::launch::scrub_session_identity(&mut command);
        command
    }
}

/// How much of the end of the supervisor's log is searched for the error it
/// ended with ([`StartedSupervisor::last_error`]). Many times what a refusal
/// shows of it, and small enough to read at once.
const SUPERVISOR_LOG_TAIL: u64 = 16 * 1024;

/// The supervisor this launch started, held while startup runs, and where to
/// find what it had to say if it exits meanwhile (R-WEQAE).
struct StartedSupervisor {
    child: Child,
    /// The log its stderr goes to.
    log: PathBuf,
    /// The log's length when it started: what comes before is about earlier
    /// supervisors. `None` when the length could not be read, and then nothing
    /// in the log can be told to be this one's.
    log_start: Option<u64>,
}

impl StartedSupervisor {
    /// Refuse startup if this supervisor has exited, with the error it wrote
    /// if there is one, and its log's place in any case. The app may have been
    /// opened without a terminal, and the log sits in a hidden folder, so a
    /// bare exit status would leave the user with nothing to go on.
    fn ensure_running(&mut self) -> anyhow::Result<()> {
        let Some(status) = self
            .child
            .try_wait()
            .context("monitoring the managed supervisor child during desktop startup")?
        else {
            return Ok(());
        };
        let exited = format!("the managed local supervisor exited during startup ({status})");
        let log = self.log.display();
        match self.last_error() {
            Some(error) => {
                // An error that already ends its sentence, or was cut, gets no second period.
                let end = if error.ends_with(['.', '…']) {
                    ""
                } else {
                    "."
                };
                bail!("{exited} — {error}{end} Log: {log}")
            }
            // A supervisor that gave its own reason may already have told
            // the user how to fix it. Only offer generic steps without one.
            None => Err(startup_error(&format!("{exited}. Log: {log}"))),
        }
    }

    /// The error this supervisor ended with, as one line fit for a refusal: the
    /// message, then its causes, each after a colon, as `{:#}` would print it.
    ///
    /// `farhelm supervisor run` ends by printing its error as `Error: ` and
    /// the causes on the lines after it (R-99TQH), so everything from the last
    /// such line on is the error. The log lines before it are progress with terminal
    /// color codes, and are not worth quoting: `None` then, and also when the
    /// error is empty or the log cannot be read. An earlier supervisor still closing down can write
    /// to the same file in the meantime; its error is quoted only if it comes
    /// last (accepted).
    fn last_error(&self) -> Option<String> {
        let log_start = self.log_start?;
        let mut log = File::open(&self.log).ok()?;
        let start = log
            .seek(io::SeekFrom::End(0))
            .ok()?
            .saturating_sub(SUPERVISOR_LOG_TAIL)
            .max(log_start);
        log.seek(io::SeekFrom::Start(start)).ok()?;
        let mut tail = Vec::new();
        log.take(SUPERVISOR_LOG_TAIL).read_to_end(&mut tail).ok()?;
        let tail = String::from_utf8_lossy(&tail);
        // A tail that starts later than this supervisor did starts inside
        // some line, whose rest could pass for the start of an error.
        let cut_line = usize::from(start > log_start);
        let lines: Vec<&str> = tail.lines().skip(cut_line).collect();
        let last = lines.iter().rposition(|line| line.starts_with("Error: "))?;
        let mut error = String::new();
        // The number the next listed cause has, once the causes have begun.
        // Several causes are numbered and a single one is not.
        let mut next_cause = None;
        let mut separator = "";
        for (index, line) in lines[last..].iter().enumerate() {
            let line = if index == 0 {
                &line["Error: ".len()..]
            } else {
                line
            }
            .trim();
            match line {
                "" => continue,
                // `RUST_BACKTRACE` in the app's environment adds one at the end.
                "Stack backtrace:" => break,
                "Caused by:" if next_cause.is_none() => {
                    next_cause = Some(0);
                    separator = ": ";
                    continue;
                }
                _ => {}
            }
            let numbered = next_cause.and_then(|number| line.strip_prefix(&format!("{number}: ")));
            if numbered.is_some() {
                next_cause = next_cause.map(|number| number + 1);
                separator = ": ";
            }
            if !error.is_empty() {
                error.push_str(separator);
            }
            error.push_str(numbered.unwrap_or(line));
            // Further lines of the same message or cause.
            separator = " ";
        }
        (!error.is_empty()).then(|| login_path::excerpt(&error))
    }
}

/// Fail startup if the supervisor child owned by this app has already exited.
///
/// A successful readiness probe must not accidentally bless a rival process
/// that won the local socket after our discovery-first spawn lost a race.
fn ensure_managed_supervisor_running(
    supervisor: &mut Option<StartedSupervisor>,
) -> anyhow::Result<()> {
    supervisor
        .as_mut()
        .map_or(Ok(()), StartedSupervisor::ensure_running)
}

/// How long startup waits for the supervisor child it just spawned to start
/// serving, before the embedded helm is started.
///
/// The child itself may spend up to [`STATE_DIR_CLAIM_WAIT`] waiting for a
/// Farhelm that was just quit to release the state directory, and then has
/// its own startup to do (opening its database). The margin covers that
/// startup on a slow machine; a child that is still not serving after it is
/// reported rather than waited for.
const MANAGED_SUPERVISOR_SERVING_WAIT: Duration =
    STATE_DIR_CLAIM_WAIT.saturating_add(Duration::from_secs(15));

/// How long a launch waits for the launch lock ([`refuse_if_app_open`]) before
/// refusing: the same wait the helm itself gives a brief holder of that lock.
const LAUNCH_LOCK_WAIT: Duration = farhelm_helm::HELM_LOCK_WAIT;

/// Wait until the supervisor child this app spawned answers, failing early if
/// the child exits. No other trouble ends the wait before `wait` is over.
///
/// Without this, the embedded helm starts dialing at once and backs off
/// (about 0, 1, 3, 7, 15 and 30 seconds) while a child that is waiting out a
/// just-quit predecessor is not serving yet. A child that starts serving
/// between two of those attempts sits unnoticed until the next one, which
/// can land after the 30 seconds [`await_local_supervisor`] allows, and the
/// app then refuses to open beside a supervisor that is running fine.
/// Starting the helm only once the child answers makes the helm's first
/// attempt the one that connects.
///
/// `answers` is the probe. Startup passes the same hello-based discovery it
/// ran before spawning, rather than a bare connect: a connection dropped
/// before its hello is logged by the supervisor as an error, which would put
/// a false alarm in every launch's log. Nothing here touches
/// `supervisor.lock`; taking that lock to test it is exactly what could make
/// the starting child find it held.
///
/// A probe that fails or does not finish counts as not answering yet: a child
/// still in its startup sweeps has bound its socket but accepts nothing, which
/// a probe reports as an error. The refusal at the deadline gives the last such
/// error, the only hint it has of what was wrong (R-CDH7S).
async fn await_managed_supervisor_serving<P, F>(
    supervisor: &mut StartedSupervisor,
    wait: Duration,
    mut answers: P,
) -> anyhow::Result<()>
where
    P: FnMut() -> F,
    F: std::future::Future<Output = anyhow::Result<bool>>,
{
    let deadline = tokio::time::Instant::now() + wait;
    let mut last_error = None;
    loop {
        // Cut off at the deadline, so one slow probe cannot stretch the wait.
        let answered = tokio::time::timeout_at(deadline, answers()).await;
        // The child comes before what the probe found: if it has exited, an
        // answer comes from another supervisor, and its exit is what to report.
        supervisor.ensure_running()?;
        match answered {
            Ok(Ok(true)) => return Ok(()),
            Ok(Ok(false)) => {}
            Ok(Err(error)) => last_error = Some(error),
            Err(_cut_off) => {}
        }
        let next = tokio::time::Instant::now() + Duration::from_millis(250);
        tokio::time::sleep_until(next.min(deadline)).await;
        if tokio::time::Instant::now() >= deadline {
            // It may have exited during the pause, which explains more than
            // the time that ran out.
            supervisor.ensure_running()?;
            let mut cause = String::new();
            if let Some(error) = last_error {
                cause = format!(
                    " The last error while checking it: {}",
                    format!("{error:#}").trim_end()
                );
                finish_sentence(&mut cause);
            }
            return Err(startup_error(&format!(
                "the managed local supervisor did not start serving within {} seconds.{cause} Log: {}",
                wait.as_secs(),
                supervisor.log.display()
            )));
        }
    }
}

/// What startup messages call the local supervisor: "managed" only when this
/// app spawned it. When a supervisor was already answering in the state
/// directory the app spawned nothing, and calling that one managed sent the
/// user looking for a process the app never started.
fn local_supervisor_label(spawned: bool) -> &'static str {
    if spawned {
        "managed local supervisor"
    } else {
        "local supervisor"
    }
}

/// Only this launch's own child is known to write to the app's log. An
/// existing supervisor may have been started by hand or by a service.
fn not_connected_in_time(supervisor: Option<&StartedSupervisor>) -> anyhow::Error {
    let mut detail = format!(
        "the {} did not connect within 30 seconds",
        local_supervisor_label(supervisor.is_some())
    );
    if let Some(started) = supervisor {
        detail.push_str(&format!(". Log: {}", started.log.display()));
    }
    startup_error(&detail)
}

/// Give manual steps only for an older supervisor the app found already
/// running. A lost launch record leaves no proof of origin (R-93MYF).
/// Check for a service first because its manager can restart the process.
/// The commands are fixed text: no peer or directory name enters a shell.
fn older_supervisor_steps(mac: bool) -> &'static str {
    if mac {
        "In a terminal on this Mac, check for a service installed over SSH with \
         “launchctl print user/$(id -u) >/dev/null && launchctl print user/$(id -u)/io.farhelm.supervisor”. \
         Only if the service shows a PID, the file ~/Library/LaunchAgents/io.farhelm.supervisor.plist \
         and farhelm supervisor run with --state-dir matching the folder above, run \
         “launchctl bootout user/$(id -u)/io.farhelm.supervisor”. \
         Allow about a minute. Repeat the check until “launchctl print user/$(id -u)” succeeds and launchctl \
         reports that it could not find the service. The service stays installed and may start again. \
         If no service was running for this folder and you started the supervisor by hand, stop it where you started it. \
         Farhelm may have lost track of a supervisor it started earlier. Check “ps -axww -o pid,command” \
         for farhelm supervisor run with that exact --state-dir. In Activity Monitor, select only \
         the matching PID, click Stop and choose Quit."
    } else {
        "In a terminal on this computer, check for a service installed over SSH with \
         “systemctl --user show -p MainPID -p FragmentPath -p ExecStart farhelm-supervisor.service”. \
         Only if FragmentPath points to your systemd user configuration, MainPID is nonzero, \
         and ExecStart shows farhelm supervisor run with --state-dir \
         matching the folder above, run “systemctl --user stop farhelm-supervisor.service”. \
         Allow up to 90 seconds for it to stop. It may start again at login or boot. \
         If no service was running for this folder and you started the supervisor by hand, stop it where you started it. \
         Farhelm may have lost track of a supervisor it started earlier. Check “ps -axww -o pid,command” \
         for farhelm supervisor run with that exact --state-dir. Stop only that process with SIGTERM."
    }
}

/// Why the local host can never connect as things stand, if the helm says
/// so: the supervisor answering in `state_dir` speaks another protocol
/// version, or reports an identity other than the one recorded, or none.
/// Returning None leaves readiness to the caller. A duplicate needs the
/// window, for example, while a connection attempt needs more time.
///
/// Each of those is a settled refusal, not a slow start, so waiting out the
/// startup deadline only delayed the same failure by 30 seconds and then
/// reported it as a timeout that named neither the cause nor the remedy.
/// The protocol numbers establish which side needs updating, even for
/// development builds. The helm's general remedy lacks the app's evidence
/// about who launched the process. Stopping a hand-started supervisor
/// cannot fix an identity refusal. The identity lives in the shared state directory, so the
/// app's own supervisor would report the same one on the next launch. The
/// message says so instead of sending the user round that loop.
///
/// On this path a mismatch has essentially one cause: the helm and the
/// supervisor share `state_dir`, so the identity the helm recorded and the
/// one the supervisor minted can only part ways when the two databases in
/// it stop being a pair — one restored from a backup, replaced, or deleted
/// (a deleted supervisor database mints a fresh identity) without the
/// other. The message names that cause and the files rather than the
/// abstract state. Adopting the reported identity is deliberately not
/// offered: it is in a window this startup path never opens, and the
/// maintainer chose a clear message over more machinery for a state that
/// takes manual file surgery to reach. The remedy says to stop every
/// supervisor for the directory first because one already running keeps the
/// database open and the identity it read at startup, so even after the
/// files are swapped it would keep reporting the old identity and the next
/// launch would be refused again. A supervisor that reports
/// no identity gets no remedy here: fixing it happens in a window this
/// startup path never opens.
///
/// Peer builds and identities need visible presentation here, before the
/// refusal reaches the native alert: AppleScript quoting only protects its
/// syntax. Identity evidence also spells out spaces and everything outside
/// printable ASCII so distinct installs cannot look alike. The app's own text and line breaks
/// keep their original spelling.
fn local_supervisor_refusal(
    hosts: &[farhelm_proto::ui_channel::HostView],
    state_dir: &Path,
    spawned: bool,
) -> Option<String> {
    let local = hosts
        .iter()
        .find(|host| crate::local_host::is_this_machine(host))?;
    let label = local_supervisor_label(spawned);
    let dir = state_dir.display();
    Some(match &local.state {
        farhelm_proto::ui_channel::HostStateView::VersionSkew {
            peer_protocol,
            peer_build,
            our_protocol,
            our_build,
            other_manager,
            ..
        } => {
            // The manager can retain the last owner's tag across failed
            // connections. It is evidence of past management only (R-X4HJ6).
            let peer_build = farhelm_proto::text::escaped_or_placeholder(peer_build);
            let mismatch = format!(
                "the {label} in {dir} speaks protocol {peer_protocol} (build {peer_build}), but \
                 this app speaks protocol {our_protocol} (build {our_build})."
            );
            let warning = match other_manager {
                Some(tag) => format!(
                    "Another Farhelm ({}) last managed this computer. Changing versions could disconnect it.",
                    crate::local_host::display_identity(tag)
                ),
                None => "If another Farhelm manages this computer, changing versions could disconnect it.".into(),
            };
            let remedy = if our_protocol < peer_protocol {
                // R-8QWNH rules out sending a Linux user to the installer. On a Mac the installer updates only the
                // copy in ~/Applications, so opening an old copy elsewhere again would bring this refusal back.
                let (update, reopen) = if cfg!(target_os = "macos") {
                    (
                        "Update Farhelm with the latest installer, or build a matching app from source.",
                        "Then open Farhelm from Applications in your home folder, or open the app you built.",
                    )
                } else {
                    (
                        "Build a matching app from source.",
                        "Then open the updated app.",
                    )
                };
                let override_check = if spawned {
                    " If you set FARHELM_DESKTOP_FARHELM, check that it matches the updated app."
                } else {
                    ""
                };
                // An override that still points to the old program would refuse again, so check it before reopening.
                format!("This app is older. {update}{override_check} {reopen}")
            } else if spawned {
                "The supervisor this app started is older. If FARHELM_DESKTOP_FARHELM is set, update or unset it. \
                 Otherwise, rebuild the app and supervisor together. For the released Mac app, reinstall it instead. \
                 Then open Farhelm again.".to_string()
            } else {
                // The app's own supervisor outlives a refused launch, and the next launch reuses it. An override
                // that still points to the old program would start it again after every stop.
                format!(
                    "This supervisor is older. If FARHELM_DESKTOP_FARHELM is set, update or unset it. If you built \
                     Farhelm from source, rebuild the app and supervisor together. If you did either, open Farhelm \
                     again. Otherwise, or if it still can't open, follow these steps. {} If you're unsure which process it is, don't stop anything. Check the service and process \
                     details with whoever set up Farhelm. Wait for the supervisor to exit before reopening \
                     Farhelm so the app can start its own.",
                    older_supervisor_steps(cfg!(target_os = "macos"))
                )
            };
            format!("{mismatch} {warning} {remedy}")
        }
        farhelm_proto::ui_channel::HostStateView::IdentityMismatch { recorded, reported } => {
            let recorded = crate::local_host::display_identity(recorded);
            let reported = crate::local_host::display_identity(reported);
            format!(
                "the {label} in {dir} reports identity {reported}, but this machine's host entry \
             recorded {recorded}. The supervisor's database (supervisor.db) and this app's own \
             (helm.db) in {dir} no longer describe the same install, which happens when one of \
             them is restored from a backup or replaced without the other, or when \
             supervisor.db is deleted. Restarting this app alone will not change it. To fix \
             it, quit Farhelm, stop the supervisor still running for {dir} (the app's own keeps \
             running after a quit; its process number is in desktop-supervisor.json there), and restore \
             both databases from the same backup, together with their -wal and -shm files \
             if the backup includes them. Before restoring, delete any current \
             supervisor.db-wal, supervisor.db-shm, helm.db-wal or helm.db-shm that the backup \
             does not include: a leftover journal could be applied to the restored database \
             and corrupt it."
            )
        }
        farhelm_proto::ui_channel::HostStateView::IdentityUnverified { recorded } => {
            let recorded = crate::local_host::display_identity(recorded);
            format!(
                "the {label} in {dir} reports no identity, but this machine's host entry recorded \
             {recorded}, so this app cannot tell whether it is the same supervisor."
            )
        }
        _ => return None,
    })
}

/// Wait for the reserved local row to reach the supervisor started above.
/// The manager intentionally starts actors without waiting for connections;
/// desktop startup is the consumer that needs the stronger readiness point.
/// A duplicate or compatible ownership refusal needs a decision in Hosts
/// (R-JWFRY, R-X4HJ6). Waiting would lock the user out of the remedy.
async fn await_local_supervisor(
    base: &str,
    state_dir: &Path,
    secret: &str,
    supervisor: &mut Option<StartedSupervisor>,
) -> anyhow::Result<()> {
    await_local_supervisor_until(
        base,
        state_dir,
        secret,
        supervisor,
        tokio::time::Instant::now() + Duration::from_secs(30),
    )
    .await
}

/// Poll the managed row under one deadline, reporting every HTTP failure.
///
/// A 401 is one of those failures, not something to recover from: `secret`
/// is an in-memory credential the embedded helm minted for this process, so
/// the helm refusing it means something is broken, not that it expired.
async fn await_local_supervisor_until(
    base: &str,
    state_dir: &Path,
    secret: &str,
    supervisor: &mut Option<StartedSupervisor>,
    deadline: tokio::time::Instant,
) -> anyhow::Result<()> {
    let client = loopback_client()?;
    // Whether this app started the supervisor it is waiting for, which only
    // changes the wording of what startup reports.
    let spawned = supervisor.is_some();
    loop {
        ensure_managed_supervisor_running(supervisor)?;
        let response = tokio::time::timeout_at(
            deadline,
            client
                .get(format!("{base}/api/hosts"))
                .bearer_auth(secret)
                .send(),
        )
        .await
        .map_err(|_| not_connected_in_time(supervisor.as_ref()))?
        .context("checking the local supervisor")?;
        let status = response.status();
        if status.is_success() {
            let hosts =
                tokio::time::timeout_at(deadline, crate::local_host::decode_hosts(response))
                    .await
                    .map_err(|_| not_connected_in_time(supervisor.as_ref()))?
                    .map_err(anyhow::Error::msg)?;
            if let Some(refusal) = local_supervisor_refusal(&hosts, state_dir, spawned) {
                bail!(refusal);
            }
            if hosts.iter().any(|host| {
                crate::local_host::is_this_machine(host)
                    && matches!(
                        host.state,
                        farhelm_proto::ui_channel::HostStateView::Connected { .. }
                            | farhelm_proto::ui_channel::HostStateView::OwnedElsewhere { .. }
                            | farhelm_proto::ui_channel::HostStateView::Duplicate { .. }
                    )
            }) {
                ensure_managed_supervisor_running(supervisor)?;
                return Ok(());
            }
        } else {
            let body = tokio::time::timeout_at(deadline, response.text())
                .await
                .map_err(|_| not_connected_in_time(supervisor.as_ref()))?
                .context("reading the local supervisor check's refusal")?;
            let detail = body.trim();
            bail!(
                "{} check failed with {status}{}",
                local_supervisor_label(spawned),
                if detail.is_empty() {
                    String::new()
                } else {
                    format!(": {detail}")
                }
            );
        }
        if tokio::time::Instant::now() >= deadline {
            return Err(not_connected_in_time(supervisor.as_ref()));
        }
        tokio::time::sleep_until(std::cmp::min(
            deadline,
            tokio::time::Instant::now() + Duration::from_millis(100),
        ))
        .await;
    }
}

/// Build an HTTP client that cannot forward loopback bearer credentials to
/// an ambient proxy configured for the desktop process.
fn loopback_client() -> anyhow::Result<reqwest::Client> {
    reqwest::Client::builder()
        .no_proxy()
        .build()
        .context("building proxy-free desktop HTTP client")
}

/// The startup alert names the app as it appears in Finder. Only stderr
/// and Console identify the executable (R-8A7GJ).
const CANNOT_START: &str = "Farhelm can't start";

/// A probe or window error can already end in punctuation. Separate it
/// from the log path or the next step without adding a second period.
fn finish_sentence(text: &mut String) {
    if !text.ends_with(['.', '…', '?', '!']) {
        text.push('.');
    }
}

/// Keep the technical cause on the same line as the remedy. The Mac
/// installer command comes last so copying it can't pick up punctuation
/// or another sentence. Omit the command on Linux (R-8QWNH).
fn internal_startup_failure(opening: &str, detail: &str, mac: bool) -> String {
    let flat = detail.trim_end().replace(['\r', '\n'], " ");
    let mut message = format!("{opening} Details: {flat}");
    finish_sentence(&mut message);
    message.push_str(" Open Farhelm again.");
    if mac {
        message.push_str(
            " If this keeps happening, install the latest version by running this in a terminal: ",
        );
        message.push_str(REINSTALL_COMMAND);
    }
    message
}

/// Opt in only where bootstrap has no more specific remedy (R-8A7GJ).
/// The refusal path also carries actionable errors such as a version mismatch.
fn startup_error(detail: &str) -> anyhow::Error {
    anyhow::Error::msg(internal_startup_failure(
        "Farhelm couldn't start.",
        detail,
        cfg!(target_os = "macos"),
    ))
}

/// Losing the helm before readiness is a failure to start. After readiness
/// the monitor tells the user their sessions keep running ([`helm_ended_message`]).
fn helm_ended_before_readiness(
    completion: std::thread::Result<anyhow::Result<()>>,
) -> anyhow::Error {
    match completion {
        Ok(Err(error)) => startup_error(&format!("the helm failed while starting — {error:#}")),
        Ok(Ok(())) => startup_error("the helm stopped while starting"),
        Err(_) => startup_error("the helm crashed while starting"),
    }
}

/// The alert title when the embedded helm ended after it was ready, with or without a window yet
/// ([`helm_ended_message`]).
const HELM_ENDED: &str = "Farhelm stopped unexpectedly";

/// What the app says when its embedded helm ended without being asked to (R-CK10S).
///
/// `completion` is the helm thread's join result. The message starts with what the user needs: the sessions belong to
/// the supervisor and keep running, and opening Farhelm again is the whole remedy. How the helm ended follows, since a
/// user without a terminal sees it nowhere else. Every word also has to hold in the moment after the helm is ready and
/// before a window exists, which the helm's monitor covers too.
fn helm_ended_message(completion: std::thread::Result<anyhow::Result<()>>) -> String {
    let detail = match completion {
        Ok(Err(error)) => format!("The helm stopped: {error:#}"),
        Ok(Ok(())) => "The helm stopped without reporting an error.".to_string(),
        Err(_) => "The helm crashed.".to_string(),
    };
    format!(
        "farhelm-desktop: Farhelm stopped unexpectedly. Your sessions keep running. Open Farhelm again to continue. \
         {detail}"
    )
}

/// Report a fatal refusal — a startup failure before any window exists, or the
/// embedded helm dying out from under one — then terminate with the historical
/// status and stderr contract (R-8A7GJ). Console keeps the program prefix
/// and the alert drops it. Only the alert gets a title, either
/// [`CANNOT_START`] or [`HELM_ENDED`].
///
/// Finder and Spotlight launches have no terminal, so stderr alone makes a
/// failed GUI launch look like nothing happened. On macOS this adds the two
/// native facilities already provided by the operating system — `osascript`
/// for a critical alert and `logger` for Console — without adding a crate or
/// changing the app's startup dependencies. Both children are deliberately
/// fire-and-forget: the alert must remain visible after this process exits,
/// and neither helper's completion can affect the refusal. Their standard
/// streams are null so helper diagnostics can never alter this process's
/// stderr. The stderr line (`farhelm-desktop: <error>`) and exit status 1
/// remain the primary contract.
fn refuse_and_exit(title: &str, message: &str) -> ! {
    eprintln!("{message}");

    if cfg!(target_os = "macos") {
        for argv in native_refusal_commands(title, message) {
            let mut command = Command::new(&argv[0]);
            command
                .args(&argv[1..])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null());
            let _ = command.spawn();
        }
    }

    std::process::exit(1)
}

/// Build the detached macOS helper invocations for a refusal, with `title` as the alert's bold first line. The title
/// is one of the app's own constants and is quoted as it is; the message can hold anything.
///
/// The logger gets one line including the program name. The alert already
/// names the app in its title, so drop just the leading program prefix.
/// Preserve literal newlines in the body and quote backslashes and double
/// quotes for AppleScript. Keeping this pure lets every host test the
/// exact macOS argv without requiring either macOS helper to be installed.
///
/// Both helpers are named by absolute path: a GUI launch's `PATH` is not the
/// shell's, and an ambient lookup could either miss `/usr/bin` entirely or
/// resolve to whatever a writable directory ahead of it happens to hold.
fn native_refusal_commands(title: &str, message: &str) -> Vec<Vec<String>> {
    let logger_message = message.replace('\n', " ");
    let alert_message = message
        .strip_prefix("farhelm-desktop: ")
        .unwrap_or(message)
        .replace('\\', "\\\\")
        .replace('"', "\\\"");
    let script = format!("display alert \"{title}\" message \"{alert_message}\" as critical");

    vec![
        vec![
            "/usr/bin/logger".to_string(),
            "-t".to_string(),
            "farhelm-desktop".to_string(),
            "--".to_string(),
            logger_message,
        ],
        vec!["/usr/bin/osascript".to_string(), "-e".to_string(), script],
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::net::TcpListener;
    use std::time::Instant;

    /// Even the failure paths that never started a shell must stop before
    /// bootstrap can replace a supervisor. Show the full OS error and
    /// remedy without echoing the inherited PATH. Only a real timeout should
    /// tell the user that Farhelm waited the full 30 seconds. A shell
    /// outside the supported pair needs a new login, even after a timeout.
    #[test]
    fn login_path_failures_refuse_before_bootstrap() {
        use login_path::{Failure, LookupError};
        assert_eq!(login_path::TIMEOUT, Duration::from_secs(30));
        for (shell, shown, supported) in [
            ("/bad\ndir/zsh", "/bad<U+000A>dir/zsh", true),
            ("bash", "bash", true),
            ("/bin/fish", "/bin/fish", false),
            ("nu", "nu", false),
        ] {
            for (failure, reason) in [
                (
                    Failure::Start(io::Error::other("missing\nfile")),
                    "missing<U+000A>file",
                ),
                (
                    Failure::Start(io::Error::from_raw_os_error(libc::ECHILD)),
                    "os error",
                ),
                (Failure::NoPath, "usable PATH"),
                (Failure::Timeout, "didn't return PATH"),
            ] {
                let timed_out = matches!(failure, Failure::Timeout);
                let error = LookupError {
                    failure,
                    shell: shell.into(),
                    status: None,
                    stderr: String::new(),
                };
                let message = bootstrap_with_login_path::<()>(
                    Err(error),
                    Some(OsStr::new("private")),
                    |_, _| panic!("bootstrap ran"),
                )
                .unwrap_err()
                .to_string();
                assert!(message.contains(reason), "{message}");
                assert!(message.contains(&format!("Shell: {shown}.")), "{message}");
                assert_eq!(
                    message.contains("log out and back in"),
                    !supported,
                    "{message}"
                );
                assert_eq!(
                    message.contains("wait for input"),
                    supported && timed_out,
                    "{message}"
                );
                assert_eq!(message.contains("30 seconds"), timed_out, "{message}");
                assert!(message.contains("reopen Farhelm"), "{message}");
                assert!(
                    !message.contains("private") && !message.contains('\n'),
                    "{message}"
                );
            }
        }
    }

    /// Sessions run their own login shells. Feeding them the desktop's
    /// resolved PATH would apply shell startup files twice (R-C9ZH7).
    #[test]
    fn login_path_is_for_tools_only() {
        for original in [Some("/initial"), Some(""), None] {
            let (tools, sessions) = bootstrap_with_login_path(
                Ok(login_path::LoginPath {
                    path: "/tools".into(),
                    stderr: std::os::unix::net::UnixStream::pair().unwrap().0,
                }),
                original.map(OsStr::new),
                |tools, sessions| Ok((tools.path, sessions.to_owned())),
            )
            .unwrap();
            assert_eq!(tools, "/tools");
            assert_eq!(
                sessions,
                original.unwrap_or(farhelm_supervisor::service::DEFAULT_SESSION_PATH)
            );
        }
    }

    /// Restart to update and the missing-version reopen start the next app
    /// instance with this one's environment, so both pass their command
    /// through [`restore_inherited_path`]; otherwise the next instance would
    /// hand the login PATH to a supervisor as the sessions' starting PATH
    /// (R-NGYT5). This checks only the mapping from the recorded value to the
    /// command's PATH, without touching the test process's environment.
    /// Before the swap the command needs no override. After it, even the
    /// absence of PATH has to be restored.
    #[test]
    fn a_relaunch_gets_the_path_this_instance_was_started_with() {
        let path_of = |command: &Command| {
            command
                .get_envs()
                .find(|(key, _)| *key == "PATH")
                .map(|(_, value)| value.map(OsStr::to_os_string))
        };
        let mut kept = Command::new("/bin/sh");
        apply_inherited_path(&mut kept, None);
        assert_eq!(path_of(&kept), None);

        let mut replaced = Command::new("/bin/sh");
        apply_inherited_path(&mut replaced, Some(&Some("/usr/bin:/bin".into())));
        assert_eq!(path_of(&replaced), Some(Some("/usr/bin:/bin".into())));

        let mut absent = Command::new("/bin/sh");
        apply_inherited_path(&mut absent, Some(&None));
        assert_eq!(path_of(&absent), Some(None));
    }

    /// The same process owns both WebSocket ends. Their frame dumps can contain an SSH answer, and the client's
    /// handshake includes a device credential. Exclude both even when the operator explicitly enables trace.
    #[test]
    fn desktop_filter_excludes_sensitive_websocket_diagnostics() {
        use tracing_subscriber::prelude::*;

        for rust_log in [
            None,
            Some("trace"),
            Some("trace,tungstenite::handshake::client=trace,tungstenite::protocol=trace"),
        ] {
            let subscriber = tracing_subscriber::registry()
                .with(desktop_log_filter(rust_log))
                .with(tracing_subscriber::fmt::layer().with_writer(std::io::sink));
            tracing::subscriber::with_default(subscriber, || {
                assert!(
                    !tracing::event_enabled!(target: CLIENT_HANDSHAKE_LOG, tracing::Level::TRACE)
                );
                assert!(
                    !tracing::event_enabled!(target: CLIENT_HANDSHAKE_LOG, tracing::Level::ERROR)
                );
                assert!(
                    !tracing::event_enabled!(target: "tungstenite::protocol", tracing::Level::TRACE)
                );
                assert!(
                    !tracing::event_enabled!(target: "tungstenite::protocol::frame", tracing::Level::ERROR)
                );
                assert!(tracing::event_enabled!(
                    target: "tungstenite::handshake::server", tracing::Level::ERROR
                ));
                assert_eq!(
                    tracing::event_enabled!(
                        target: "tungstenite::handshake::server", tracing::Level::TRACE
                    ),
                    rust_log.is_some()
                );
            });
        }
    }

    /// The README hero and the docs screenshots need the app's window to show several hosts, and an installed app's
    /// helm never registers any at startup; a staged agent run's ensure-hosts file is the only way it gets its fleet.
    /// Specified: a helm started from exactly the arguments the app builds ([`embedded_helm_args`]) with such a file
    /// lists every host the file names, under its destination and with the remote state directory the file gives,
    /// beside the local host. The file has the shape `scripts/gui-agent.py`'s `ensure_hosts_body` writes.
    ///
    /// Not covered here: that an agent build's `DesktopBootstrap::start` reads the variable and passes it on, which
    /// needs the variable in the test process's environment; the harness's end-to-end staged run shows that. The
    /// destinations are under `.invalid`, which never resolves, so the helm's dials fail at once and reach no machine;
    /// the listing does not depend on a host being reachable.
    #[farhelm_testtrace::test]
    fn a_helm_started_with_an_ensure_hosts_file_lists_its_hosts() {
        const STEP: Duration = Duration::from_secs(60);
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("ensure-hosts.json5");
        std::fs::write(
            &file,
            serde_json::json!({"hosts": [
                {"ssh": "build-box.invalid", "remote_farhelm": "/opt/fh/farhelm", "remote_state_dir": "/run/r0"},
                {"ssh": "gpu-1.invalid", "remote_farhelm": "/opt/fh/farhelm", "remote_state_dir": "/run/r1"},
            ]})
            .to_string(),
        )
        .unwrap();
        let mut args = embedded_helm_args(dir.path().join("state"), Some(file), None, false, None);
        assert_eq!(args.desktop_login_path_available, Some(true));
        // A test helm never reaches the release origin, even when this suite runs on a release-versioned build.
        args.check_announcements = false;
        let (ready_tx, ready) = mpsc::channel();
        let (shutdown, shutdown_rx) = tokio::sync::oneshot::channel();
        let helm = std::thread::spawn(move || {
            farhelm_helm::run_embedded(args, None, None, ready_tx, shutdown_rx)
        });
        let ready: farhelm_helm::EmbeddedReady = ready
            .recv_timeout(STEP)
            .expect("the embedded helm became ready");
        let listing = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(async {
                let reply = reqwest::Client::new()
                    .get(format!("http://{}/api/hosts", ready.addr))
                    .bearer_auth(&ready.native_device_secret)
                    .timeout(STEP)
                    .send()
                    .await
                    .unwrap();
                assert!(reply.status().is_success(), "{}", reply.status());
                reply.json::<serde_json::Value>().await.unwrap()
            });
        let _ = shutdown.send(());
        helm.join()
            .expect("the helm thread did not panic")
            .expect("the helm shut down cleanly");
        let hosts = listing["hosts"].as_array().cloned().unwrap_or_default();
        let remotes: Vec<_> = hosts
            .iter()
            .filter(|host| host["kind"] == "ssh")
            .map(|host| {
                (
                    host["destination"].as_str().unwrap_or_default(),
                    host["remote_state_dir"].as_str().unwrap_or_default(),
                )
            })
            .collect();
        assert_eq!(
            remotes,
            [
                ("build-box.invalid", "/run/r0"),
                ("gpu-1.invalid", "/run/r1")
            ],
            "{hosts:#?}"
        );
        assert!(
            hosts.iter().any(|host| host["kind"] == "local"),
            "{hosts:#?}"
        );
    }

    /// An X11-only Linux session must get a clear refusal rather than an app that starts its helm and supervisor behind
    /// a window that never shows. Specified: on Linux, without a non-empty `WAYLAND_DISPLAY` the launch refuses with a
    /// line naming Wayland and X11, also when only `WAYLAND_SOCKET` is set; with one it goes on; elsewhere it never
    /// refuses for this.
    #[farhelm_testtrace::test]
    fn a_linux_launch_without_wayland_refuses_with_a_clear_line() {
        let with = |pairs: &'static [(&'static str, &'static str)]| {
            move |name: &str| {
                pairs
                    .iter()
                    .find(|(key, _)| *key == name)
                    .map(|(_, value)| std::ffi::OsString::from(value))
            }
        };
        let none = missing_wayland(with(&[("DISPLAY", ":0")]));
        let empty = missing_wayland(with(&[("WAYLAND_DISPLAY", "")]));
        let display = missing_wayland(with(&[("WAYLAND_DISPLAY", "wayland-1")]));
        let socket = missing_wayland(with(&[("WAYLAND_SOCKET", "3")]));
        if cfg!(target_os = "linux") {
            let refusal = none.unwrap_or_default();
            assert!(refusal.starts_with("farhelm-desktop: "), "{refusal}");
            assert!(
                refusal.contains("Wayland") && refusal.contains("X11"),
                "{refusal}"
            );
            assert!(empty.is_some(), "an empty WAYLAND_DISPLAY is no display");
            // GPUI picks Wayland by `WAYLAND_DISPLAY` alone (`select_backend`) and starts headless without it, dropping
            // an inherited socket unused, so a socket alone is the same silent start the refusal exists to prevent.
            assert!(
                socket.is_some(),
                "WAYLAND_SOCKET alone does not make GPUI use Wayland"
            );
        } else {
            assert_eq!((none, empty, socket), (None, None, None));
        }
        assert_eq!(display, None);
    }

    /// The window shows the updater's latest readout through this feed, so a feed that re-reported one change forever
    /// would spin the window, and one that missed a change would hide an update. It is polled by GPUI's executor, with
    /// no tokio runtime, while the updater publishes from its own worker thread, so that is how this test drives it: by
    /// hand, with a waker that counts its wakes, and the change published from another thread. Specified: the first
    /// readout is the state at subscription; a wait with nothing new stays pending; a change published on another
    /// thread wakes it and resolves it with the readout for the state then; and once the updater is gone, the same wait
    /// ends the feed.
    #[farhelm_testtrace::test]
    fn the_updater_feed_reports_each_change_once_and_ends_with_the_updater() {
        use std::sync::Arc;
        use std::sync::atomic::{AtomicUsize, Ordering};
        use std::task::{Context, Poll, Wake, Waker};

        /// Counts its wakes, so the test sees that the publisher, not the test, made the wait ready.
        #[derive(Default)]
        struct Wakes(AtomicUsize);
        impl Wake for Wakes {
            fn wake(self: Arc<Self>) {
                self.0.fetch_add(1, Ordering::SeqCst);
            }
        }

        let wakes = Arc::new(Wakes::default());
        let waker = Waker::from(Arc::clone(&wakes));
        let mut context = Context::from_waker(&waker);
        let shared = Arc::new(updater::Shared::new("1.2.3"));
        let (first, mut next) = readout_feed(shared.subscribe());
        assert_eq!(first.notice_id, 0, "the premise: no check has run");

        let mut waiting = next();
        assert!(
            waiting.as_mut().poll(&mut context).is_pending(),
            "nothing new yet"
        );
        let publisher = Arc::clone(&shared);
        std::thread::spawn(move || publisher.check_now())
            .join()
            .unwrap();
        assert!(
            wakes.0.load(Ordering::SeqCst) >= 1,
            "the publish woke the wait"
        );
        match waiting.as_mut().poll(&mut context) {
            Poll::Ready(readout) => {
                assert_eq!(readout.map(|readout| readout.notice_id), Some(1));
            }
            Poll::Pending => panic!("a woken wait with a change must resolve"),
        }

        let mut nothing_new = next();
        assert!(
            nothing_new.as_mut().poll(&mut context).is_pending(),
            "a change already reported is not reported again"
        );
        // The same wait, not a new one: dropping a wait halfway takes the subscription with it and ends the feed by
        // itself, which would make the end below pass for the wrong reason.
        drop(shared);
        assert!(
            matches!(nothing_new.as_mut().poll(&mut context), Poll::Ready(None)),
            "the feed ends with the updater"
        );
    }

    /// The desktop binary ships on its own (its archive holds no `farhelm`), so it must carry the dependency notices
    /// itself (the maintainer decided on 2026-11-13 that every shipped binary carries them); losing them would ship
    /// crates without their required attribution. The same goes for the fonts the binary embeds: the OFL requires its
    /// text to travel with the font files.
    ///
    /// Spec: `licenses_text` holds the embedded supervisor's ported-code notices (xterm.js and the Unicode License), the
    /// OFL of both embedded fonts under their own headers (Inter, and the terminal's JetBrains Mono Nerd Font with its
    /// copyright line), the generated notices' header, a dependency only the desktop app links (taffy, through GPUI)
    /// with its own copyright line, and no SPDX template placeholder.
    #[farhelm_testtrace::test]
    fn the_desktop_binary_carries_the_dependency_notices() {
        let text = licenses_text();
        assert!(
            text.contains(
                "Copyright (c) 2017-2019, The xterm.js authors (https://github.com/xtermjs/xterm.js)"
            ),
            "the xterm.js notice for the supervisor's ported input encoding is missing"
        );
        assert!(
            text.contains("UNICODE LICENSE V3"),
            "the Unicode License notice for the emulator's tables is missing"
        );
        assert!(
            text.contains("SIL OPEN FONT LICENSE") && text.contains("Inter font"),
            "the embedded Inter font's license is missing"
        );
        assert!(
            text.contains("JetBrains Mono Nerd Font (SIL Open Font License 1.1)")
                && text.contains("Copyright 2020 The JetBrains Mono Project Authors"),
            "the embedded terminal font's license is missing"
        );
        assert!(
            text.contains(
                "Third-party license notices for Farhelm's farhelm and farhelm-desktop binaries"
            ),
            "the dependency notices are missing"
        );
        assert!(
            text.contains(" taffy 0."),
            "a desktop-only dependency (taffy) is not named"
        );
        assert!(
            text.contains("Copyright (c) 2018 Visly Inc."),
            "taffy's own copyright line is missing"
        );
        // Not a bare `<year>`: FreeType's license, shipped as its own notice, quotes a credit line with that
        // placeholder for users to fill in. The template's holder placeholder is what never belongs in the output.
        assert!(
            !text.contains("<copyright holders>") && !text.contains("<owner>"),
            "an SPDX template placeholder reached the notices"
        );
    }

    /// The desktop binary links the GUI terminal crates' ports of xterm.js and VS Code code, so MIT requires their
    /// notices to travel with it; this text is what `--licenses` prints and the "Open-Source Notices" window shows.
    /// Spec: the printed text names both crates and holds the xterm.js copyright line and the MIT permission text.
    #[farhelm_testtrace::test]
    fn licenses_carry_both_terminal_crates_ported_code_notices() {
        let text = licenses_text();
        assert!(
            text.contains("=== farhelm-grid-model ==="),
            "grid-model's notice is missing"
        );
        assert!(
            text.contains("=== farhelm-input-mapping ==="),
            "input-mapping's notice is missing"
        );
        assert!(
            text.contains("The xterm.js authors"),
            "the xterm.js copyright line is missing"
        );
        assert!(
            text.contains("Permission is hereby granted, free of charge"),
            "the MIT permission text is missing"
        );
    }

    /// The app ships the OpenCode, OMP and Muse marks, copied from MIT-licensed files, so their notices have to reach
    /// whoever has the app and not only whoever reads the repository (R-WTHDF, R-NHE74).
    /// Spec: the printed text, which the window shows too, holds the notices the GUI crate collects. The part under the
    /// marks' own header has each mark's copyright lines and the MIT permission text, which other notices contain as
    /// well and which would not cover the marks from there.
    #[farhelm_testtrace::test]
    fn licenses_carry_the_agent_marks_notices() {
        assert!(licenses_text().contains(farhelm_gui::PORTED_CODE_NOTICES));
        let (_, marks) = farhelm_gui::PORTED_CODE_NOTICES
            .split_once("=== agent marks ===")
            .expect("the marks' notices have a header of their own");
        for line in [
            "Copyright (c) 2025 opencode",
            "Copyright (c) 2025 Mario Zechner",
            "Copyright (c) 2025-2026 Can Bölük",
            "Copyright (c) 2026 Stencil Labs, Inc.",
            "Copyright (c) 2026 Muse Code for VS Code contributors",
            "Permission is hereby granted, free of charge",
        ] {
            assert!(marks.contains(line), "missing: {line}");
        }
    }

    const PROXY_CHILD_ENV: &str = "FARHELM_DESKTOP_PROXY_TEST_CHILD";
    const PROXY_TARGET_ENV: &str = "FARHELM_DESKTOP_PROXY_TEST_TARGET";

    /// Linux dispatch must finish while the opened application is still alive:
    /// waiting for its exit would hold the save response and the helm runtime's
    /// blocking-pool shutdown. A subprocess owns private MIME associations;
    /// this never changes the test runner's environment or the user's defaults.
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test]
    async fn native_file_dispatch_does_not_wait_for_the_opened_application() {
        use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};

        const CHILD_PATH: &str = "FARHELM_NATIVE_OPEN_FIXTURE";
        if let Some(path) = std::env::var_os(CHILD_PATH) {
            open_saved_file(Path::new(&path)).expect("dispatch fixture application");
            return;
        }

        let private = tempfile::tempdir().unwrap();
        let applications = private.path().join("applications");
        std::fs::create_dir(&applications).unwrap();
        let file = private.path().join("notes with spaces.txt");
        std::fs::write(&file, "saved document").unwrap();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let fixture = private.path().join("app.py");
        // The socket is both readiness and ownership: the app reports the
        // actual argv, answers a liveness probe, and exits on release or EOF.
        // Its timeout also bounds cleanup if the test process itself dies.
        std::fs::write(
            &fixture,
            "import json, socket, sys\n\
             with socket.create_connection(('127.0.0.1', int(sys.argv[1])), timeout=15) as peer:\n\
             \x20peer.sendall((json.dumps(sys.argv[2:]) + '\\n').encode())\n\
             \x20while peer.recv(1) == b'?':\n\
             \x20\x20peer.sendall(b'!')\n",
        )
        .unwrap();
        std::fs::write(
            applications.join("farhelm-fixture.desktop"),
            format!(
                "[Desktop Entry]\nType=Application\nName=fixture\nExec=/usr/bin/python3 {} {port} %f\nMimeType=text/plain;\nTerminal=false\n",
                fixture.display()
            ),
        )
        .unwrap();
        std::fs::write(
            private.path().join("mimeapps.list"),
            "[Default Applications]\ntext/plain=farhelm-fixture.desktop;\n",
        )
        .unwrap();
        let mut child = tokio::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "tests::native_file_dispatch_does_not_wait_for_the_opened_application",
                "--nocapture",
            ])
            .env_clear()
            .env("HOME", private.path())
            .env("XDG_DATA_HOME", private.path())
            .env("XDG_CONFIG_HOME", private.path())
            .env("XDG_DATA_DIRS", private.path())
            .env(CHILD_PATH, &file)
            .kill_on_drop(true)
            .spawn()
            .unwrap();
        let (peer, _) = tokio::time::timeout(Duration::from_secs(10), listener.accept())
            .await
            .expect("fixture app must connect after dispatch")
            .unwrap();
        let mut peer = BufReader::new(peer);
        let mut argv = String::new();
        tokio::time::timeout(Duration::from_secs(5), peer.read_line(&mut argv))
            .await
            .unwrap()
            .unwrap();
        assert_eq!(serde_json::from_str::<Vec<PathBuf>>(&argv).unwrap(), [file]);
        let status = tokio::time::timeout(Duration::from_secs(5), child.wait())
            .await
            .expect("dispatch must finish before fixture app exits")
            .unwrap();
        assert!(status.success(), "dispatch subprocess failed: {status}");
        peer.get_mut().write_all(b"?").await.unwrap();
        let mut reply = [0];
        tokio::time::timeout(Duration::from_secs(5), peer.read_exact(&mut reply))
            .await
            .expect("opened app must still be alive after dispatch returns")
            .unwrap();
        assert_eq!(reply, *b"!");
        peer.get_mut().write_all(b".").await.unwrap();
        assert_eq!(
            tokio::time::timeout(Duration::from_secs(5), peer.read(&mut reply))
                .await
                .expect("released app must close its owned socket")
                .unwrap(),
            0
        );
    }

    /// Check both sides of R-8QWNH on every host. Keep the Mac command
    /// last so the user can copy it as is, even after a multiline error.
    #[farhelm_testtrace::test]
    fn internal_startup_failures_offer_reinstall_only_on_mac() {
        let opening = "Farhelm couldn't open its window.";
        for (detail, expected) in [
            ("driver\nerror\rdetails", "driver error details."),
            ("driver failed.\n", "driver failed."),
            ("driver failed…", "driver failed…"),
        ] {
            let retry = format!("{opening} Details: {expected} Open Farhelm again.");
            assert_eq!(internal_startup_failure(opening, detail, false), retry);
            assert_eq!(
                internal_startup_failure(opening, detail, true),
                format!(
                    "{retry} If this keeps happening, install the latest version by running this in a terminal: {REINSTALL_COMMAND}"
                )
            );
        }
    }

    /// An exit before readiness never gets the running app's crash message.
    /// Preserve the full error chain when one exists, even across line breaks.
    #[farhelm_testtrace::test]
    fn an_early_helm_exit_reports_the_startup_failure() {
        for (completion, detail) in [
            (
                Ok(Err(anyhow::anyhow!("port\nbusy").context("binding"))),
                "the helm failed while starting — binding: port busy",
            ),
            (Ok(Ok(())), "the helm stopped while starting"),
            (
                Err(Box::new("panic") as Box<dyn std::any::Any + Send>),
                "the helm crashed while starting",
            ),
        ] {
            let message = helm_ended_before_readiness(completion).to_string();
            assert!(
                message.starts_with(&format!(
                    "Farhelm couldn't start. Details: {detail}. Open Farhelm again."
                )),
                "{message}"
            );
            assert_eq!(
                message.ends_with(REINSTALL_COMMAND),
                cfg!(target_os = "macos")
            );
        }
    }

    /// The macOS refusal surface must preserve the multiline diagnostic in
    /// its alert while making the Console record one line, and must quote
    /// shell-looking text without changing either command's fixed argv. The
    /// caller's title heads the alert, since a helm that ends in a running app
    /// is not an app that cannot start. Only Console gets the program prefix.
    #[farhelm_testtrace::test]
    fn native_refusal_commands_escape_each_surface_exactly() {
        let message = "farhelm-desktop: quote \"here\"\\path\nnext line";
        assert_eq!(
            native_refusal_commands(CANNOT_START, message),
            vec![
                vec![
                    "/usr/bin/logger".to_string(),
                    "-t".to_string(),
                    "farhelm-desktop".to_string(),
                    "--".to_string(),
                    "farhelm-desktop: quote \"here\"\\path next line".to_string(),
                ],
                vec![
                    "/usr/bin/osascript".to_string(),
                    "-e".to_string(),
                    "display alert \"Farhelm can't start\" message \"quote \\\"here\\\"\\\\path\nnext line\" as critical".to_string(),
                ],
            ]
        );
    }

    /// An embedded helm that ends in a running app is reported as that, however it ended.
    ///
    /// Why: this used to appear under the title of a startup failure and named only an internal part, which sent the
    /// user after a startup problem and left them to fear for their sessions. Spec: for a helm that returned an error,
    /// one that just returned and one that panicked, the message is one `farhelm-desktop: ` line that says Farhelm
    /// stopped unexpectedly, that sessions keep running and to open Farhelm again, followed by how the helm ended with
    /// its whole error chain; the alert's title says the same and does not claim that the app cannot start.
    #[farhelm_testtrace::test]
    fn an_ended_helm_says_farhelm_stopped_and_sessions_keep_running() {
        let failed = anyhow::anyhow!("the listener closed").context("serving the window");
        for (completion, detail) in [
            (
                Ok(Err(failed)),
                "The helm stopped: serving the window: the listener closed",
            ),
            (Ok(Ok(())), "The helm stopped without reporting an error."),
            (
                Err(Box::new("a panic payload") as Box<dyn std::any::Any + Send>),
                "The helm crashed.",
            ),
        ] {
            assert_eq!(
                helm_ended_message(completion),
                format!(
                    "farhelm-desktop: Farhelm stopped unexpectedly. Your sessions keep running. Open Farhelm again to \
                     continue. {detail}"
                )
            );
        }
        let alert = &native_refusal_commands(HELM_ENDED, "message")[1][2];
        assert!(
            alert.starts_with("display alert \"Farhelm stopped unexpectedly\" "),
            "{alert}"
        );
    }

    /// An unanswered request must consume the readiness deadline rather than
    /// parking desktop startup indefinitely. The listener never accepts or
    /// replies; the paused clock checks the budget independently of scheduler
    /// load, without claiming which socket phase timed out. Point to the
    /// child's log only when we started it and know where its stderr went.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn supervisor_readiness_deadline_bounds_a_server_that_never_answers() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let root = tempfile::tempdir().unwrap();
        for mut supervisor in [None, Some(stand_in_supervisor("exec sleep 60"))] {
            let started = tokio::time::Instant::now();
            let error = await_local_supervisor_until(
                &format!("http://{addr}"),
                root.path(),
                "device-secret",
                &mut supervisor,
                tokio::time::Instant::now() + Duration::from_millis(100),
            )
            .await
            .unwrap_err();

            assert!(started.elapsed() >= Duration::from_millis(100));
            assert!(started.elapsed() < Duration::from_secs(1));
            let message = error.to_string();
            let detail = if let Some(started) = supervisor {
                end(started.child);
                format!(
                    "the managed local supervisor did not connect within 30 seconds. Log: {}",
                    started.log.display()
                )
            } else {
                "the local supervisor did not connect within 30 seconds".into()
            };
            assert_eq!(message, startup_error(&detail).to_string());
        }
        drop(listener);
    }

    /// The startup wait stops at the first host list that shows the local
    /// supervisor refused, or this computer managed by another Farhelm, well
    /// before its deadline.
    ///
    /// Why it matters: neither state ends by waiting. Without the refusal
    /// check, a refused supervisor waited out the whole 30 s. A computer
    /// managed elsewhere did the same and was then refused on every launch,
    /// which locked the user out of the whole app, although Take over sits in
    /// its window. Specified: with a deadline an hour out, a fake helm that
    /// answers every host-list read with the local host in version skew ends
    /// the wait with the refusal message. A duplicate or another manager
    /// ends the wait successfully, whether the app found the supervisor or
    /// started it. Another host in that state does not end the wait while this
    /// computer is still connecting.
    #[farhelm_testtrace::test]
    async fn the_startup_wait_ends_once_the_local_state_is_settled() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        // The body the embedded helm would serve: the shared row type, serialized, as the real route does.
        let body = serde_json::json!({ "hosts": [crate::local_host::tests::host(
            "local",
            farhelm_proto::ui_channel::HostStateView::VersionSkew {
                peer_protocol: 9,
                peer_build: "old-build".into(),
                our_protocol: 10,
                our_build: "new-build".into(),
                remediation: "update the supervisor".into(),
                other_manager: None,
            },
        )]})
        .to_string();
        // A minimal helm: the first request, whatever it asks, gets the first host list, and every later one the second.
        let refused = body.clone();
        let served = Arc::new(Mutex::new([body.clone(), body]));
        let listing = Arc::clone(&served);
        let helm = tokio::spawn(async move {
            loop {
                let (mut socket, _) = listener.accept().await.unwrap();
                let [next, then] = &mut *listing.lock().unwrap();
                let body = std::mem::replace(next, then.clone());
                tokio::spawn(async move {
                    use tokio::io::{AsyncReadExt, AsyncWriteExt};
                    let mut request = Vec::new();
                    let mut buf = [0u8; 1024];
                    while !request.windows(4).any(|w| w == b"\r\n\r\n") {
                        let n = socket.read(&mut buf).await.unwrap();
                        if n == 0 {
                            return;
                        }
                        request.extend_from_slice(&buf[..n]);
                    }
                    let reply = format!(
                        "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: \
                         {}\r\nconnection: close\r\n\r\n{body}",
                        body.len()
                    );
                    socket.write_all(reply.as_bytes()).await.unwrap();
                });
            }
        });
        let root = tempfile::tempdir().unwrap();
        let mut supervisor = None;

        let error = tokio::time::timeout(
            Duration::from_secs(10),
            await_local_supervisor_until(
                &format!("http://{addr}"),
                root.path(),
                "device-secret",
                &mut supervisor,
                tokio::time::Instant::now() + Duration::from_secs(3600),
            ),
        )
        .await
        .expect("a refused local supervisor must end the wait without waiting out its deadline")
        .unwrap_err();
        assert!(
            error.to_string().contains("speaks protocol 9"),
            "the wait must end with the refusal, not a timeout: {error}"
        );

        let host = crate::local_host::tests::host;
        let elsewhere = farhelm_proto::ui_channel::HostStateView::OwnedElsewhere {
            host_identity: "id".into(),
            owner: farhelm_proto::HelmOwnerRefusal {
                tag: "laptop".into(),
                owner_revision: "revision".into(),
                connected: true,
                last_connected_at: 0,
            },
            suspending_observed_at: None,
        };
        let listed = |hosts: &[_]| serde_json::json!({ "hosts": hosts }).to_string();
        let wait = async |lists: [String; 2], started: &mut Option<StartedSupervisor>| {
            *served.lock().unwrap() = lists;
            let deadline = tokio::time::Instant::now() + Duration::from_secs(3600);
            let base = format!("http://{addr}");
            let ended = await_local_supervisor_until(&base, root.path(), "s", started, deadline);
            tokio::time::timeout(Duration::from_secs(10), ended)
                .await
                .expect("the wait must end long before its deadline")
        };
        let duplicate = farhelm_proto::ui_channel::HostStateView::Duplicate {
            twin: 2,
            identity: "shared".into(),
        };
        // The SSH entry claimed this identity before the built-in entry
        // recorded one. Hosts needs the window to let the user undo that.
        let mut holder = host(
            "ssh",
            farhelm_proto::ui_channel::HostStateView::Connected {
                identity: Some("shared".into()),
                build_version: "dev".into(),
                old_version: false,
                newer_version: false,
                refresh: farhelm_proto::ui_channel::RefreshView::Pending,
            },
        );
        holder.id = 2;
        holder.identity = Some("shared".into());
        let local_duplicate = listed(&[host("local", duplicate.clone()), holder.clone()]);
        for mut started in [None, Some(stand_in_supervisor("exec sleep 60"))] {
            let managed_elsewhere = listed(&[host("local", elsewhere.clone())]);
            wait([managed_elsewhere, refused.clone()], &mut started)
                .await
                .expect("a computer managed elsewhere ends the wait at once, unrefused");
            wait([local_duplicate.clone(), refused.clone()], &mut started)
                .await
                .expect("the first listing must open the window for Remove and Retry");
            if let Some(started) = started {
                end(started.child);
            }
        }
        let connecting = farhelm_proto::ui_channel::HostStateView::Connecting {
            attempt: 1,
            stage: farhelm_proto::ui_channel::ConnectionStage::WaitingForHello,
            last_error: None,
        };
        // An already exited child must fail even before we read the listing.
        let mut gone = Some(exited(exiting_supervisor(root.path(), "exit 3")));
        let error = wait([local_duplicate, refused.clone()], &mut gone)
            .await
            .unwrap_err();
        assert!(
            error.to_string().contains("exited during startup"),
            "{error}"
        );
        let mut remote_duplicate = host("ssh", duplicate);
        remote_duplicate.id = 3;
        let mut remote_owned = host("ssh", elsewhere);
        remote_owned.id = 4;
        let undecided = listed(&[
            remote_owned,
            remote_duplicate,
            holder,
            host("local", connecting),
        ]);
        let error = wait([undecided, refused], &mut None)
            .await
            .expect_err("another host's state must not end the wait before the next list");
        assert!(error.to_string().contains("speaks protocol 9"), "{error}");
        helm.abort();
    }

    /// Startup ends at once, with the state and the remedy, when the helm
    /// reports that the local supervisor can never connect: another protocol
    /// version, another identity, or none.
    ///
    /// Why it matters: a supervisor the user started by hand and left running
    /// across an upgrade answers in the app's state directory, so the app
    /// spawns nothing and used to wait out its 30 s deadline, then fail with
    /// "managed local supervisor did not connect", naming neither the cause
    /// nor what to do, on every launch. Specified: each refusing state yields
    /// a message carrying its details; when the app spawned nothing a version
    /// skew's message distinguishes a service from a manual start and a
    /// previous app launch whose record was lost. An
    /// identity mismatch names the two databases that disagree and says to
    /// restore both from one backup with no supervisor
    /// running. Backup sidecars must accompany them, and current sidecars absent
    /// from that backup must be removed so unrelated journal data cannot be replayed
    /// into the restored pair. Other local states and refusals on another
    /// host leave the readiness decision to the startup wait.
    #[farhelm_testtrace::test]
    fn a_refusing_local_supervisor_ends_startup_with_its_state_and_remedy() {
        let dir = Path::new("/home/someone/.local/state/farhelm");
        let host = crate::local_host::tests::host;
        let skew = farhelm_proto::ui_channel::HostStateView::VersionSkew {
            peer_protocol: 9,
            peer_build: "old-build".into(),
            our_protocol: 10,
            our_build: "new-build".into(),
            remediation: "update the supervisor".into(),
            other_manager: None,
        };

        let refusal = local_supervisor_refusal(&[host("local", skew.clone())], dir, false)
            .expect("a version skew is a refusal");
        for expected in [
            "protocol 9",
            "old-build",
            "protocol 10",
            "new-build",
            "This supervisor is older",
            "If another Farhelm manages this computer",
            "stop it where you started it",
            "FARHELM_DESKTOP_FARHELM",
            "lost track of a supervisor",
            "ps -axww -o pid,command",
            "Wait for the supervisor to exit",
            older_supervisor_steps(cfg!(target_os = "macos")),
            "/home/someone/.local/state/farhelm",
        ] {
            assert!(
                refusal.contains(expected),
                "{expected:?} missing from {refusal:?}"
            );
        }
        assert!(!refusal.contains("last managed"), "{refusal:?}");
        assert!(!refusal.contains("reboot"), "{refusal:?}");
        assert!(
            !refusal.contains("update the supervisor"),
            "the helm's update advice points at the wrong binary when the app spawned nothing: \
             {refusal:?}"
        );

        let mismatch = local_supervisor_refusal(
            &[host(
                "local",
                farhelm_proto::ui_channel::HostStateView::IdentityMismatch {
                    recorded: "id-recorded".into(),
                    reported: "id-reported".into(),
                },
            )],
            dir,
            false,
        )
        .expect("an identity mismatch is a refusal");
        assert!(mismatch.contains("id-recorded") && mismatch.contains("id-reported"));
        for expected in [
            "supervisor.db",
            "helm.db",
            "stop the supervisor still running",
            "desktop-supervisor.json",
            "both databases from the same backup",
            "their -wal and -shm files",
            "if the backup includes them",
            "Before restoring, delete any current",
            "supervisor.db-wal",
            "supervisor.db-shm",
            "helm.db-wal",
            "helm.db-shm",
            "that the backup does not include",
        ] {
            assert!(
                mismatch.contains(expected),
                "the mismatch must name its likely cause ({expected:?}): {mismatch:?}"
            );
        }
        assert!(
            !mismatch.contains("reboot this computer") && !mismatch.contains("managed"),
            "the mismatch remedy is restoring the pair, not the version-skew advice: {mismatch:?}"
        );
        let unverified = local_supervisor_refusal(
            &[host(
                "local",
                farhelm_proto::ui_channel::HostStateView::IdentityUnverified {
                    recorded: "id-recorded".into(),
                },
            )],
            dir,
            false,
        )
        .expect("an unverifiable identity is a refusal");
        assert!(unverified.contains("no identity") && unverified.contains("id-recorded"));
        assert!(!unverified.contains("reboot this computer") && !unverified.contains("managed"));

        let own = local_supervisor_refusal(&[host("local", skew.clone())], dir, true)
            .expect("a refusal of the app's own supervisor still ends startup");
        assert!(own.contains("managed local supervisor"), "{own:?}");
        assert!(!own.contains("If you started it"), "{own:?}");
        assert!(own.contains("FARHELM_DESKTOP_FARHELM"), "{own:?}");
        assert!(!own.contains("update the supervisor"), "{own:?}");

        assert_eq!(
            local_supervisor_refusal(&[host("ssh", skew)], dir, false),
            None,
            "another host's refusal is not the local supervisor's"
        );
        assert_eq!(
            local_supervisor_refusal(
                &[host(
                    "local",
                    farhelm_proto::ui_channel::HostStateView::Connecting {
                        attempt: 1,
                        stage: farhelm_proto::ui_channel::ConnectionStage::ConnectingToSupervisor,
                        last_error: None,
                    }
                )],
                dir,
                false
            ),
            None,
            "a local host still connecting keeps startup waiting"
        );
    }

    /// Owner tags can come from a previous connection. Neither the tag nor
    /// build names tell us which program to update or who started it.
    #[farhelm_testtrace::test]
    fn an_older_app_never_advises_stopping_the_newer_supervisor() {
        for spawned in [false, true] {
            for tag in [None, Some("AB12"), Some("C\u{202E}\u{200B}D")] {
                let row = crate::local_host::tests::host(
                    "local",
                    farhelm_proto::ui_channel::HostStateView::VersionSkew {
                        peer_protocol: 11,
                        peer_build: "dev".into(),
                        our_protocol: 10,
                        our_build: "dev".into(),
                        remediation: "reboot or choose Take over".into(),
                        other_manager: tag.map(str::to_owned),
                    },
                );
                let text = local_supervisor_refusal(&[row], Path::new("/state"), spawned).unwrap();
                for expected in [
                    "This app is older",
                    "from source",
                    "disconnect",
                    "protocol 11",
                    "protocol 10",
                ] {
                    assert!(text.contains(expected), "{text}");
                }
                for absent in ["stop", "launchctl", "systemctl", "reboot", "Take over"] {
                    assert!(!text.contains(absent), "{text}");
                }
                assert_eq!(text.contains("FARHELM_DESKTOP_FARHELM"), spawned);
                assert_eq!(text.contains("installer"), cfg!(target_os = "macos"));
                // The installer leaves a copy outside ~/Applications as old as it was.
                assert_eq!(
                    text.contains("open Farhelm from Applications in your home folder"),
                    cfg!(target_os = "macos")
                );
                match tag {
                    Some("AB12") => assert!(text.contains("(AB12) last managed"), "{text}"),
                    Some(_) => {
                        assert!(text.contains("(C<U+202E><U+200B>D) last managed"), "{text}")
                    }
                    None => assert!(!text.contains("last managed"), "{text}"),
                }
            }
        }
    }

    /// A bare launchd domain would stop unrelated jobs. Both platforms
    /// must identify the running service and state directory before a stop.
    #[farhelm_testtrace::test]
    fn recovery_checks_the_user_service_before_stopping_it() {
        for (mac, inspect, stop) in [
            (
                true,
                "launchctl print user/$(id -u) >/dev/null && launchctl print user/$(id -u)/io.farhelm.supervisor",
                "launchctl bootout user/$(id -u)/io.farhelm.supervisor",
            ),
            (
                false,
                "systemctl --user show -p MainPID -p FragmentPath -p ExecStart farhelm-supervisor.service",
                "systemctl --user stop farhelm-supervisor.service",
            ),
        ] {
            let steps = older_supervisor_steps(mac);
            let (_, after_check) = steps.split_once(inspect).unwrap();
            let (guard, _) = after_check.split_once(stop).unwrap();
            assert!(
                guard.contains("PID") && guard.contains("--state-dir"),
                "{steps}"
            );
        }
    }

    /// Native startup refusals must expose peer-controlled formatting without
    /// rewriting the app's diagnostic. AppleScript quoting alone leaves bidi
    /// and zero-width characters active; escaping the whole refusal would also
    /// destroy the app's structural newlines. Identity evidence has the stronger
    /// contract that spaces and characters outside printable ASCII cannot hide a
    /// difference.
    /// The real helper argv is inspected without launching either native helper.
    #[farhelm_testtrace::test]
    fn native_supervisor_refusals_escape_only_peer_fragments() {
        let dir = Path::new("/state/farhelm");
        let host = |state| crate::local_host::tests::host("local", state);

        // Builds use ordinary peer presentation: readable spaces survive, a
        // literal marker has its `<` escaped so it cannot pose as an escape, and
        // peer line breaks and format controls are escaped. Local values
        // deliberately include those same bytes to catch accidental escaping of
        // the whole app-authored message.
        for (peer_build, shown_build) in [
            ("old-build", "old-build"),
            (
                "old build<U+0020>\u{202E}\u{200B}\npeer line",
                "old build<U+003C>U+0020><U+202E><U+200B><U+000A>peer line",
            ),
        ] {
            let refusal = local_supervisor_refusal(
                &[host(
                    farhelm_proto::ui_channel::HostStateView::VersionSkew {
                        peer_protocol: 9,
                        peer_build: peer_build.into(),
                        our_protocol: 10,
                        our_build: "new build\u{200B}\nlocal build detail".into(),
                        remediation: "update the supervisor\nthen relaunch".into(),
                        other_manager: Some("AB12".into()),
                    },
                )],
                dir,
                true,
            )
            .expect("a local version skew is a refusal");
            let expected = format!(
                "the managed local supervisor in /state/farhelm speaks protocol 9 (build \
                 {shown_build}), but this app speaks protocol 10 (build new build\u{200B}\n\
                 local build detail). Another Farhelm (AB12) last managed this computer. Changing versions could disconnect it. \
                 The supervisor this app started is older. If FARHELM_DESKTOP_FARHELM is set, update or unset it. \
                 Otherwise, rebuild the app and supervisor together. For the released Mac app, reinstall it instead. \
                 Then open Farhelm again."
            );
            assert_eq!(refusal, expected);
            let argv = native_refusal_commands(CANNOT_START, &refusal);
            assert_eq!(argv[0][4], expected.replace('\n', " "));
            assert_eq!(
                argv[1][2],
                format!("display alert \"Farhelm can't start\" message \"{expected}\" as critical")
            );
        }

        // The long remedy has to survive both native surfaces and the
        // single-line stderr contract even with a remembered owner.
        let reused = local_supervisor_refusal(
            &[host(
                farhelm_proto::ui_channel::HostStateView::VersionSkew {
                    peer_protocol: 9,
                    peer_build: "dev".into(),
                    our_protocol: 10,
                    our_build: "dev".into(),
                    remediation: "choose Take over".into(),
                    other_manager: Some("AB12".into()),
                },
            )],
            dir,
            false,
        )
        .unwrap();
        assert!(reused.contains("(AB12) last managed"), "{reused}");
        assert!(reused.contains(older_supervisor_steps(cfg!(target_os = "macos"))));
        assert!(!reused.contains("Take over") && !reused.contains('\n'));
        let argv = native_refusal_commands(CANNOT_START, &reused);
        assert_eq!(argv[0][4], reused);
        assert_eq!(
            argv[1][2],
            format!("display alert \"Farhelm can't start\" message \"{reused}\" as critical")
        );

        // Identity evidence exposes spaces and keeps actual controls distinct
        // from literal marker text. Reversing the space pair also exercises a
        // literal marker in the recorded-only, unverifiable-identity message.
        for (recorded, reported, shown_recorded, shown_reported) in [
            ("id-recorded", "id-reported", "id-recorded", "id-reported"),
            (
                "install id",
                "install<U+0020>id",
                "install<U+0020>id",
                "install<U+003C>U+0020>id",
            ),
            (
                "install<U+0020>id",
                "install id",
                "install<U+003C>U+0020>id",
                "install<U+0020>id",
            ),
            (
                "install\u{202E}\u{200B}",
                "install<U+202E><U+200B>",
                "install<U+202E><U+200B>",
                "install<U+003C>U+202E><U+003C>U+200B>",
            ),
        ] {
            assert_ne!(shown_recorded, shown_reported);
            let mismatch = local_supervisor_refusal(
                &[host(
                    farhelm_proto::ui_channel::HostStateView::IdentityMismatch {
                        recorded: recorded.into(),
                        reported: reported.into(),
                    },
                )],
                dir,
                false,
            )
            .expect("a local identity mismatch is a refusal");
            let evidence = format!(
                "reports identity {shown_reported}, but this machine's host entry recorded \
                 {shown_recorded}."
            );
            let unverified = local_supervisor_refusal(
                &[host(
                    farhelm_proto::ui_channel::HostStateView::IdentityUnverified {
                        recorded: recorded.into(),
                    },
                )],
                dir,
                false,
            )
            .expect("an unverifiable local identity is a refusal");
            let missing_evidence = format!(
                "reports no identity, but this machine's host entry recorded {shown_recorded},"
            );
            for (refusal, expected_evidence) in
                [(mismatch, evidence), (unverified, missing_evidence)]
            {
                let argv = native_refusal_commands(CANNOT_START, &refusal);
                assert!(argv[0][4].contains(&expected_evidence), "{argv:?}");
                assert!(argv[1][2].contains(&expected_evidence), "{argv:?}");
                for raw_control in ['\u{202E}', '\u{200B}'] {
                    assert!(!argv[0][4].contains(raw_control), "{argv:?}");
                    assert!(!argv[1][2].contains(raw_control), "{argv:?}");
                }
            }
        }
    }

    /// Own the server thread until its protocol result and actual exit have been observed.
    ///
    /// Dropping this fixture requests cancellation even when an assertion unwinds. The
    /// result distinguishes cancellation from either a served request or an unused proxy.
    struct ProxyTestServer {
        owner: farhelm_teststate::thread::FixtureThread,
        result: std::sync::mpsc::Receiver<Result<bool, &'static str>>,
        /// First read evidence lets cleanup tests keep a partially read request alive.
        request_started: std::sync::mpsc::Receiver<()>,
    }

    /// Check cancellation and the shared transaction deadline between nonblocking operations.
    ///
    /// Waiting is reserved for WouldBlock: successful reads and writes must also revisit
    /// the deadline, so a continuously active peer cannot extend the fixture lifetime.
    fn proxy_fixture_checkpoint(
        stop: &std::sync::mpsc::Receiver<()>,
        deadline: Instant,
        wait: bool,
    ) -> Result<(), &'static str> {
        use std::sync::mpsc::{RecvTimeoutError, TryRecvError};
        match stop.try_recv() {
            Ok(()) | Err(TryRecvError::Disconnected) => return Err("fixture cancelled"),
            Err(TryRecvError::Empty) => {}
        }
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err("fixture deadline");
        }
        if wait {
            match stop.recv_timeout(remaining.min(Duration::from_millis(10))) {
                Ok(()) | Err(RecvTimeoutError::Disconnected) => return Err("fixture cancelled"),
                Err(RecvTimeoutError::Timeout) => {}
            }
        }
        Ok(())
    }

    /// Serve one bounded request, or observe whether a supposed proxy receives a connection.
    ///
    /// Both roles retain their listener until completion. The proxy's ordinary path observes
    /// its whole three-second window; cancelling it as soon as the child exits could miss a
    /// connection already queued by that child. Cancellation is only the unwind fallback.
    fn spawn_proxy_test_server(listener: TcpListener, serve: bool) -> ProxyTestServer {
        listener.set_nonblocking(true).unwrap();
        let context = farhelm_testtrace::current_thread_context().expect("test trace context");
        let (stop_tx, stop_rx) = std::sync::mpsc::channel();
        let (result_tx, result) = std::sync::mpsc::channel();
        let (request_tx, request_started) = std::sync::mpsc::channel();
        let worker = std::thread::spawn(move || {
            context.enter(|| {
                let role = if serve { "target" } else { "proxy" };
                // Kind and errno preserve the underlying failure without retaining arbitrary
                // error strings. Record here: a child assertion can discard the result channel.
                let io_failure = |stage: &'static str, error: std::io::Error| {
                    tracing::error!(role, stage, kind = ?error.kind(), errno = ?error.raw_os_error(),
                        "desktop proxy fixture I/O failed");
                    stage
                };
                let deadline = Instant::now() + Duration::from_secs(3);
                let transaction = || -> Result<bool, &'static str> {
                    let mut stream = loop {
                        proxy_fixture_checkpoint(&stop_rx, deadline, false)?;
                        match listener.accept() {
                            Ok((stream, _)) => break stream,
                            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                                proxy_fixture_checkpoint(&stop_rx, deadline, true)?;
                            }
                            Err(error) => return Err(io_failure("fixture accept failed", error)),
                        }
                    };
                    if !serve {
                        return Ok(true);
                    }
                    // Linux and BSD differ in whether accepted sockets inherit O_NONBLOCK.
                    // Set it explicitly and handle WouldBlock throughout, including writes.
                    stream
                        .set_nonblocking(true)
                        .map_err(|error| io_failure("fixture nonblocking failed", error))?;
                    let mut request = Vec::new();
                    let mut chunk = [0_u8; 1024];
                    while !request.windows(4).any(|w| w == b"\r\n\r\n") {
                        proxy_fixture_checkpoint(&stop_rx, deadline, false)?;
                        if request.len() == 16 * 1024 {
                            return Err("fixture request head too large");
                        }
                        let available = chunk.len().min(16 * 1024 - request.len());
                        match stream.read(&mut chunk[..available]) {
                            Ok(0) => return Err("fixture request ended before headers"),
                            Ok(n) => {
                                if request.is_empty() {
                                    let _ = request_tx.send(());
                                }
                                request.extend_from_slice(&chunk[..n]);
                            }
                            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                                proxy_fixture_checkpoint(&stop_rx, deadline, true)?;
                            }
                            Err(error) => return Err(io_failure("fixture read failed", error)),
                        }
                    }
                    // A response before the complete request head can make hyper reject it
                    // as UnexpectedMessage. EOF and oversized headers never earn a 200.
                    let response =
                        b"HTTP/1.1 200 OK\r\nContent-Length: 6\r\nConnection: close\r\n\r\ndirect";
                    let mut written = 0;
                    while written < response.len() {
                        proxy_fixture_checkpoint(&stop_rx, deadline, false)?;
                        match stream.write(&response[written..]) {
                            Ok(0) => return Err("fixture write made no progress"),
                            Ok(n) => written += n,
                            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                                proxy_fixture_checkpoint(&stop_rx, deadline, true)?;
                            }
                            Err(error) => return Err(io_failure("fixture write failed", error)),
                        }
                    }
                    Ok(true)
                };
                let outcome = match transaction() {
                    // The observation window ending without an accepted connection is
                    // the proxy's normal result, including expiry during an accept poll.
                    Err("fixture deadline") if !serve => Ok(false),
                    outcome => outcome,
                };
                // Release the listening socket inside the captured context, before publishing
                // the result. Actual thread completion is still observed by the owner.
                drop(listener);
                tracing::info!(role, outcome = ?outcome, "desktop proxy fixture finished");
                let _ = result_tx.send(outcome);
            });
        });
        let owner = farhelm_teststate::thread::FixtureThread::new(
            "desktop-proxy-fixture",
            worker,
            move || {
                let _ = stop_tx.send(());
            },
        )
        .expect("start fixture join observer");
        ProxyTestServer {
            owner,
            result,
            request_started,
        }
    }

    /// A child failure can discard the result receiver; the fixture error must survive in capture.
    #[farhelm_testtrace::test]
    fn proxy_fixture_records_an_error_without_a_result_receiver() {
        let capture = farhelm_testtrace::current_capture().unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let ProxyTestServer { owner, result, .. } = spawn_proxy_test_server(listener, true);
        drop(result);
        let peer = std::net::TcpStream::connect_timeout(&addr, Duration::from_secs(1)).unwrap();
        peer.shutdown(std::net::Shutdown::Write).unwrap();
        owner.finish(Duration::from_secs(4)).unwrap();
        let events = capture.matching("desktop proxy fixture finished").unwrap();
        assert!(
            events.iter().any(|event| event
                .fields
                .get("role")
                .is_some_and(|role| role == "target")
                && event.fields.get("outcome").is_some_and(
                    |outcome| outcome.contains("fixture request ended before headers")
                )),
            "fixture failure missing from capture: {events:?}"
        );
    }

    /// Neither server role may retain its listener after an assertion unwinds before accept.
    #[farhelm_testtrace::test]
    fn proxy_fixture_cancels_before_accept_on_unwind() {
        for serve in [false, true] {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let addr = listener.local_addr().unwrap();
            let ProxyTestServer { owner, result, .. } = spawn_proxy_test_server(listener, serve);
            let unwind = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let _owner = owner;
                panic!("exercise pre-accept cleanup");
            }));
            assert!(unwind.is_err());
            assert_eq!(
                result.recv_timeout(Duration::from_secs(1)).unwrap(),
                Err("fixture cancelled")
            );
            assert!(std::net::TcpStream::connect_timeout(&addr, Duration::from_secs(1)).is_err());
        }
    }

    /// A peer that sends only part of its headers must not trap unwind cleanup in a read.
    #[farhelm_testtrace::test]
    fn proxy_fixture_cancels_a_partial_request_on_unwind() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let ProxyTestServer {
            owner,
            result,
            request_started,
        } = spawn_proxy_test_server(listener, true);
        let mut peer = std::net::TcpStream::connect_timeout(&addr, Duration::from_secs(1)).unwrap();
        peer.set_write_timeout(Some(Duration::from_secs(1)))
            .unwrap();
        peer.set_read_timeout(Some(Duration::from_secs(1))).unwrap();
        peer.write_all(b"GET / HTTP/1.1\r\n").unwrap();
        request_started
            .recv_timeout(Duration::from_secs(1))
            .unwrap();
        let unwind = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _owner = owner;
            panic!("exercise incomplete request cleanup");
        }));
        assert!(unwind.is_err());
        assert_eq!(
            result.recv_timeout(Duration::from_secs(1)).unwrap(),
            Err("fixture cancelled")
        );
        assert_eq!(peer.read(&mut [0; 1]).unwrap(), 0);
    }

    /// Spawn a stand-in for the managed supervisor: `script` under `sh`,
    /// and confirm it is running before the test acts on it. It has no log;
    /// [`exiting_supervisor`] is for tests about that.
    fn stand_in_supervisor(script: &str) -> StartedSupervisor {
        let mut child = Command::new("sh")
            .args(["-c", script])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .spawn()
            .expect("spawn the stand-in supervisor");
        assert!(
            child.try_wait().expect("poll the stand-in").is_none(),
            "fixture: the stand-in must still be running before the test acts on it"
        );
        StartedSupervisor {
            child,
            log: PathBuf::from("/nonexistent/supervisor.log"),
            log_start: None,
        }
    }

    /// Spawn a stand-in supervisor that runs `script` under `sh`, with its
    /// stderr on the log in `state`, and then exits with status 3. What the log
    /// already holds counts as from before this start, as with
    /// [`SpawnInputs::spawn`].
    fn exiting_supervisor(state: &Path, script: &str) -> StartedSupervisor {
        let log = open_supervisor_log(state).expect("fixture: the log opens");
        let log_start = Some(log.metadata().expect("fixture: the log's length").len());
        let child = Command::new("sh")
            .args(["-c", &format!("{script}\nexit 3")])
            .stdin(Stdio::null())
            .stderr(log)
            .spawn()
            .expect("fixture: spawning the stand-in");
        StartedSupervisor {
            child,
            log: state.join(SUPERVISOR_LOG),
            log_start,
        }
    }

    /// Wait until a supervisor that exits with status 3 has done so.
    fn exited(mut supervisor: StartedSupervisor) -> StartedSupervisor {
        let status = supervisor.child.wait().expect("fixture: the stand-in ends");
        assert_eq!(status.code(), Some(3), "fixture: the script ran to its end");
        supervisor
    }

    /// End a stand-in a test is done with.
    fn end(mut child: Child) {
        let _ = child.kill();
        let _ = child.wait();
    }

    /// The replacement rule, case by case.
    ///
    /// Why: this decides whether startup stops a running supervisor, and so
    /// whether the user's sessions lose their supervisor for a moment, or a
    /// supervisor that is not the app's is ever touched. Spec: without the
    /// app's own record, an answering supervisor is reused and absence
    /// starts one (never a replacement); the app's own supervisor is
    /// replaced when it runs another program, answering or not, and when it
    /// does not answer at all, after a wait whether its hello fails or
    /// nothing listens (it may still be starting, before or after binding
    /// its socket); it is reused when it answers and runs the current
    /// program. A failed discovery without a record of
    /// the app's own never reaches the planner; it maps to the plan that
    /// touches nothing.
    #[farhelm_testtrace::test]
    fn the_app_replaces_only_its_own_supervisor_and_only_when_it_must() {
        use Discovered::{Absent, Answering, Failed};
        use SupervisorPlan::{Replace, Reuse, Spawn};
        let current = Some(((), true));
        let other = Some(((), false));
        let replace = |wait_first| Replace {
            own: (),
            wait_first,
        };
        for (own, found, expected) in [
            (None, Answering, Reuse),
            (None, Absent, Spawn),
            (None, Failed, Reuse),
            (current, Answering, Reuse),
            (current, Absent, replace(true)),
            (current, Failed, replace(true)),
            (other, Answering, replace(false)),
            (other, Absent, replace(false)),
            (other, Failed, replace(false)),
        ] {
            assert_eq!(
                plan_local_supervisor(own, found),
                expected,
                "own {own:?}, found {found:?}"
            );
        }
    }

    /// The record of a live `sleep` started as a stand-in for the app's own
    /// supervisor, with the child to end afterwards.
    fn own_stand_in() -> (Child, ManagedSupervisor) {
        let program = ProgramFile::read(Path::new("/bin/sleep")).expect("fixture: /bin/sleep");
        let child = Command::new(&program.path)
            .arg("60")
            .stdin(Stdio::null())
            .spawn()
            .expect("fixture: spawning the stand-in");
        let record = ManagedSupervisor::for_process(child.id(), &program)
            .expect("fixture: the stand-in is alive");
        (child, record)
    }

    /// Waiting for the app's own silent supervisor ends as soon as it
    /// answers, ends at once when it is gone, and otherwise ends at the
    /// deadline.
    ///
    /// Why: a supervisor that is merely still starting (waiting for the
    /// state directory, or migrating its database after an update) must not
    /// be stopped and possibly killed; but a gone or truly wedged one must
    /// not hold startup longer than the wait. Spec: a probe that answers on
    /// its third try ends the wait as answered; a stand-in that has exited
    /// ends it as gone without waiting; a probe that never answers (or
    /// errors) ends it as timed out, after the wait; a probe slower than the
    /// whole wait is cut off, so the wait ends near its deadline.
    #[farhelm_testtrace::test]
    fn waiting_for_the_apps_own_silent_supervisor_ends_on_answer_exit_or_deadline() {
        let runtime = tokio::runtime::Runtime::new().expect("runtime");
        let (child, own) = own_stand_in();
        let probes = std::cell::Cell::new(0);
        let outcome = runtime.block_on(await_own_supervisor_answering(
            &own,
            Duration::from_secs(60),
            || {
                probes.set(probes.get() + 1);
                let answered = probes.get() >= 3;
                async move { Ok(answered) }
            },
        ));
        assert_eq!(outcome, OwnSupervisorWait::Answered);
        assert_eq!(probes.get(), 3);

        let started = std::time::Instant::now();
        let outcome = runtime.block_on(await_own_supervisor_answering(
            &own,
            Duration::from_millis(300),
            || async { Err(anyhow::anyhow!("hello timed out")) },
        ));
        assert_eq!(outcome, OwnSupervisorWait::TimedOut);
        assert!(started.elapsed() >= Duration::from_millis(300));

        // A probe that never finishes is cut off at the deadline rather than
        // stretching the wait.
        let started = std::time::Instant::now();
        let outcome = runtime.block_on(await_own_supervisor_answering(
            &own,
            Duration::from_millis(300),
            std::future::pending::<anyhow::Result<bool>>,
        ));
        assert_eq!(outcome, OwnSupervisorWait::TimedOut);
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "a slow probe stretched the wait to {:?}",
            started.elapsed()
        );

        end(child);
        let outcome = runtime.block_on(await_own_supervisor_answering(
            &own,
            Duration::from_secs(60),
            || async { Ok(false) },
        ));
        assert_eq!(outcome, OwnSupervisorWait::Gone);
    }

    /// The launch lock refuses while an open app (or another launch) holds
    /// it, waits out a brief holder, and is handed back when free.
    ///
    /// Why: every launch decides about its supervisor under this lock; a
    /// launch beside an open app must refuse before it reads or stops
    /// anything, and a CLI that holds the lock for a moment must not make a
    /// launch refuse. Spec: with `helm-token.lock` held for longer than the
    /// wait, `refuse_if_app_open` refuses saying Farhelm appears to be open and
    /// nothing was changed; a holder that lets go partway through the wait
    /// is waited out; without a holder it returns the held lock, which
    /// blocks a third party until dropped.
    #[farhelm_testtrace::test]
    fn the_launch_lock_refuses_beside_an_open_app_and_waits_out_a_brief_holder() {
        let state = tempfile::tempdir().expect("state");
        let wait = Duration::from_millis(300);
        let held = refuse_if_app_open(state.path(), wait).expect("a free lock is taken");
        let error = refuse_if_app_open(state.path(), wait).expect_err("a held lock refuses");
        let text = format!("{error:#}");
        assert!(
            text.contains("appears to be already open") && text.contains("nothing was changed"),
            "{text}"
        );
        let (released_tx, released_rx) = mpsc::channel();
        let holder = std::thread::spawn(move || {
            // sleep-ok: the brief holder's hold is the behavior under test.
            std::thread::sleep(Duration::from_millis(200));
            // Publish while still holding the lock: acquiring it must imply
            // that this signal is already observable, regardless of scheduling.
            released_tx.send(()).unwrap();
            drop(held);
        });
        refuse_if_app_open(state.path(), Duration::from_secs(10))
            .expect("a holder that lets go within the wait is waited out");
        released_rx
            .try_recv()
            .expect("the lock was taken only after the holder let go");
        holder.join().unwrap();
    }

    /// The replacement's check that its program runs at all.
    ///
    /// Why: a program file that cannot run looks to discovery like a
    /// predecessor that does not answer, so without this check a launch
    /// would stop a working supervisor and then fail to start one. Spec:
    /// a program whose `--version` succeeds passes; one that exits non-zero
    /// and one that is not executable refuse, naming the program.
    #[farhelm_testtrace::test]
    fn a_replacement_refuses_a_program_that_does_not_run() {
        use std::os::unix::fs::PermissionsExt as _;

        let dir = tempfile::tempdir().expect("dir");
        // Own the program fixtures: system utility paths differ between
        // macOS and Linux, and this check cares only whether --version succeeds.
        let runnable = dir.path().join("runnable");
        let failing = dir.path().join("failing");
        for (path, script) in [
            (&runnable, "#!/bin/sh\nexit 0\n"),
            (&failing, "#!/bin/sh\nexit 1\n"),
        ] {
            std::fs::write(path, script).unwrap();
            std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o700)).unwrap();
        }
        let program = ProgramFile::read(&runnable).expect("runnable fixture");
        let not_executable = dir.path().join("farhelm");
        std::fs::write(&not_executable, b"#!/bin/sh\nexit 0\n").unwrap();
        let state = dir.path().join("state");
        let check = |farhelm: &Path| {
            SpawnInputs {
                farhelm,
                absolute: farhelm,
                program: &program,
                state_dir: &state,
                session_start_path: OsStr::new("/bin"),
            }
            .check_program_runs()
        };
        check(&runnable).expect("a program that runs passes");
        let error = check(&failing).expect_err("a failing program refuses");
        assert!(
            format!("{error:#}").contains(&failing.display().to_string()),
            "{error:#}"
        );
        let error = check(&not_executable).expect_err("a non-executable file refuses");
        assert!(
            format!("{error:#}").contains(&not_executable.display().to_string()),
            "{error:#}"
        );
    }

    /// The desktop's own prerequisite check on the program folder: the folder becomes one entry of every session's
    /// PATH, and a `:` in it would split that entry, so a launch must refuse before it starts a supervisor and, for a
    /// replacement, before it stops the one serving the user (the old native smoke test's "a replacement that would
    /// fail its prerequisites stops nothing" leg, which only an end-to-end run covered). Spec: a program in a folder
    /// named `replace:refused` refuses, naming that folder and saying it cannot be one PATH entry; the same program in
    /// a plain folder passes, as does one whose own file name holds the colon; and in the versioned Mac layout the
    /// folder checked is the app forwarder's (`Contents/MacOS`), so a colon in the bundle's path refuses naming it
    /// while one only in the version's folder passes. The ordering against the stop is `run`'s (this check comes first
    /// in both plans), not shown here. Retrying or reinstalling in the
    /// same folder cannot fix it, so neither suggestion belongs here.
    #[farhelm_testtrace::test]
    fn a_program_folder_holding_a_colon_fails_the_desktops_prerequisites() {
        let dir = tempfile::tempdir().expect("dir");
        let file = dir.path().join("farhelm");
        std::fs::write(&file, b"").unwrap();
        let program = ProgramFile::read(&file).expect("program fixture");
        let state = dir.path().join("state");
        let check = |absolute: &Path| {
            SpawnInputs {
                farhelm: absolute,
                absolute,
                program: &program,
                state_dir: &state,
                session_start_path: OsStr::new("/bin"),
            }
            .check_prerequisites()
        };
        let refused = |absolute: &Path, folder: &Path| {
            let text = format!("{:#}", check(absolute).expect_err("a colon folder refuses"));
            let named = format!("the Farhelm program folder, {},", folder.display());
            assert!(text.contains(&named), "{text}");
            assert!(text.contains("cannot be used as one PATH entry"), "{text}");
            assert!(
                !text.contains("Open Farhelm again") && !text.contains(REINSTALL_COMMAND),
                "{text}"
            );
            assert!(!text.contains(['\n', '\r']), "{text}");
        };
        let folder = dir.path().join("replace:refused");
        refused(&folder.join("farhelm"), &folder);
        check(&dir.path().join("plain").join("farhelm")).expect("a plain folder passes");
        check(&dir.path().join("plain").join("far:helm")).expect("a colon in the file name passes");
        let bundle = dir.path().join("Far:helm.app").join("Contents");
        refused(
            &bundle.join("Versions").join("1.0").join("farhelm"),
            &bundle.join("MacOS"),
        );
        let bundle = dir.path().join("Farhelm.app").join("Contents");
        check(&bundle.join("Versions").join("1:0").join("farhelm"))
            .expect("only the forwarder's folder counts in the versioned layout");
    }

    /// The supervisor the app starts inherits neither a session's identity nor
    /// the settings meant for this one launch of the app (R-XRXV5).
    ///
    /// Why it matters: the app can be opened from inside a session, and the
    /// supervisor passes its environment on to every session it starts. With a
    /// session's markers it also counted as part of that session, and stopping
    /// the session could end or freeze it. Specified: the composed command
    /// removes each of these variables, whatever this test process has.
    #[test]
    fn the_started_supervisor_inherits_no_session_or_launch_variables() {
        use farhelm_supervisor::launch;
        let dir = tempfile::tempdir().unwrap();
        let farhelm = dir.path().join("farhelm");
        std::fs::write(&farhelm, "").unwrap();
        let command = SpawnInputs {
            farhelm: &farhelm,
            absolute: &farhelm,
            program: &ProgramFile::read(&farhelm).expect("the fixture program"),
            state_dir: dir.path(),
            session_start_path: OsStr::new("/bin"),
        }
        .command(File::create(dir.path().join("log")).unwrap());
        for removed in [
            launch::SESSION_ID_ENV_VAR,
            launch::AGENT_ID_ENV_VAR,
            launch::TAB_ID_ENV_VAR,
            launch::SESSION_TOKEN_ENV_VAR,
            launch::SUPERVISOR_SOCK_ENV_VAR,
            launch::GOOSE_REPORTER_ENABLED_ENV_VAR,
            launch::GOOSE_INSTRUCTIONS_ENV_VAR,
            launch::GOOSE_EXTRA_INSTRUCTIONS_ENV_VAR,
            launch::GOOSE_REPORTER_EXE_ENV_VAR,
            launch::PI_REPORTER_EXE_ENV_VAR,
            launch::OMP_REPORTER_EXE_ENV_VAR,
            "FARHELM_HELM_PAYLOAD_DIR",
            ANNOUNCEMENTS_PATH_ENV,
            DEVBUILD_ENV,
            "FARHELM_E2E_PROVISIONING_BACKEND_DIR",
            bundle::REOPENED_ENV,
        ] {
            assert!(
                command
                    .get_envs()
                    .any(|(key, value)| key == removed && value.is_none()),
                "{removed} is removed"
            );
        }
    }

    /// A discovery that fails outright means "not answering" only for the
    /// app's own supervisor, and stays fatal otherwise.
    ///
    /// Why: the app's own supervisor can be wedged in a way that keeps its
    /// socket accepting while the hello never comes back, and refusing to
    /// start then would leave the user stuck with it until they found and
    /// killed it by hand; but for a supervisor the app did not start, the
    /// same failure says nothing about who holds the state directory, and
    /// starting a rival there must not happen. Spec: an answer and an
    /// absence pass through as they are; a failure becomes "not answering"
    /// with a matching record of the app's own, and stays an error without.
    #[farhelm_testtrace::test]
    fn a_failed_discovery_counts_as_not_answering_only_for_the_apps_own_supervisor() {
        use farhelm_helm::LocalSupervisorDiscovery::{Absent, Answering};
        for own in [false, true] {
            assert_eq!(
                discovered(Ok(Answering), own).unwrap(),
                Discovered::Answering
            );
            assert_eq!(discovered(Ok(Absent), own).unwrap(), Discovered::Absent);
        }
        assert_eq!(
            discovered(Err(anyhow::anyhow!("hello timed out")), true).unwrap(),
            Discovered::Failed
        );
        assert!(discovered(Err(anyhow::anyhow!("hello timed out")), false).is_err());
    }

    /// The supervisor's log is appended to across starts, and moved aside
    /// once it reaches the rotation size.
    ///
    /// Why: the detached supervisor's diagnostics now live only in this
    /// file, so a restart must not lose the previous run's lines, and a log
    /// that grows across many starts must stay bounded. Spec: a small log is
    /// appended to; a log at the rotation size becomes `supervisor.log.1`
    /// (replacing an older one) and a fresh log starts; the log is private.
    #[farhelm_testtrace::test]
    fn the_supervisor_log_is_appended_to_and_rotated_at_its_size() {
        use std::os::unix::fs::PermissionsExt as _;
        let state = tempfile::tempdir().expect("state");
        let log = state.path().join(SUPERVISOR_LOG);
        writeln!(open_supervisor_log(state.path()).unwrap(), "first run").unwrap();
        writeln!(open_supervisor_log(state.path()).unwrap(), "second run").unwrap();
        assert_eq!(
            std::fs::read_to_string(&log).unwrap(),
            "first run\nsecond run\n"
        );
        assert_eq!(
            std::fs::metadata(&log).unwrap().permissions().mode() & 0o777,
            0o600
        );
        // Below the size, the kept handle is used as it is.
        let kept = rotated_supervisor_log(state.path(), open_supervisor_log(state.path()).unwrap());
        drop(kept);
        assert!(!state.path().join(SUPERVISOR_LOG_PREVIOUS).exists());
        // At the size, the log moves aside (replacing an older one) and a
        // fresh one is used.
        std::fs::write(state.path().join(SUPERVISOR_LOG_PREVIOUS), b"older").unwrap();
        File::options()
            .append(true)
            .open(&log)
            .unwrap()
            .set_len(SUPERVISOR_LOG_ROTATE_AT)
            .unwrap();
        let mut fresh =
            rotated_supervisor_log(state.path(), open_supervisor_log(state.path()).unwrap());
        writeln!(fresh, "third run").unwrap();
        assert_eq!(std::fs::read_to_string(&log).unwrap(), "third run\n");
        assert_eq!(
            std::fs::metadata(state.path().join(SUPERVISOR_LOG_PREVIOUS))
                .unwrap()
                .len(),
            SUPERVISOR_LOG_ROTATE_AT,
            "the full log replaced the older one"
        );
    }

    /// A rotation that fails falls back to the kept handle instead of
    /// refusing the start.
    ///
    /// Why: rotation runs after a predecessor may already have been
    /// stopped; refusing then would leave the user with no supervisor at
    /// all. Spec: with the log at the rotation size and a directory where
    /// the previous log would go, the kept handle is returned and still
    /// appends to `supervisor.log`, which keeps its earlier content (it is
    /// neither truncated nor replaced), and the directory is left alone.
    #[farhelm_testtrace::test]
    fn a_failed_rotation_appends_to_the_kept_log() {
        let state = tempfile::tempdir().expect("state");
        let log = state.path().join(SUPERVISOR_LOG);
        std::fs::create_dir(state.path().join(SUPERVISOR_LOG_PREVIOUS)).unwrap();
        std::fs::write(&log, b"x").unwrap();
        File::options()
            .append(true)
            .open(&log)
            .unwrap()
            .set_len(SUPERVISOR_LOG_ROTATE_AT)
            .unwrap();
        let mut kept =
            rotated_supervisor_log(state.path(), open_supervisor_log(state.path()).unwrap());
        writeln!(kept, "still here").unwrap();
        let tail = b"still here\n";
        assert_eq!(
            std::fs::metadata(&log).unwrap().len(),
            SUPERVISOR_LOG_ROTATE_AT + tail.len() as u64,
            "the kept log was appended to, not truncated or replaced"
        );
        use std::io::Seek as _;
        let mut end = vec![0u8; tail.len()];
        let mut file = File::open(&log).unwrap();
        file.seek(std::io::SeekFrom::End(-(tail.len() as i64)))
            .unwrap();
        file.read_exact(&mut end).unwrap();
        assert_eq!(end, tail);
        assert!(state.path().join(SUPERVISOR_LOG_PREVIOUS).is_dir());
    }

    /// Startup must hand over to the embedded helm as soon as the child it
    /// spawned answers, so the helm's first connection attempt is the one
    /// that succeeds. Pinned: the wait keeps probing while the child does not
    /// answer and returns on the first answer, with the child still running.
    #[farhelm_testtrace::test]
    fn waiting_for_the_managed_supervisor_returns_once_it_answers() {
        let mut supervisor = stand_in_supervisor("exec sleep 60");
        let runtime = tokio::runtime::Runtime::new().expect("runtime");
        let probes = std::cell::Cell::new(0);
        runtime
            .block_on(await_managed_supervisor_serving(
                &mut supervisor,
                Duration::from_secs(60),
                || {
                    probes.set(probes.get() + 1);
                    let answered = probes.get() >= 3;
                    async move { Ok(answered) }
                },
            ))
            .expect("an answering supervisor ends the wait");
        assert_eq!(probes.get(), 3, "the wait ends on the first answer");
        assert!(
            supervisor
                .child
                .try_wait()
                .expect("poll the stand-in")
                .is_none(),
            "the child is still running"
        );
        end(supervisor.child);
    }

    /// A child that dies while startup waits for it must be reported as the
    /// failure it is, not waited out to the deadline. Pinned: a child that was
    /// still running at the first check and exits after the second ends the
    /// wait, with an error that names its exit and its reason, while nothing
    /// ever answers.
    #[farhelm_testtrace::test]
    fn waiting_for_the_managed_supervisor_reports_its_exit() {
        let state = tempfile::tempdir().expect("state");
        let go = state.path().join("go");
        // Bounded, so that a failed test leaves nothing running for long.
        let mut supervisor = exiting_supervisor(
            state.path(),
            &format!(
                "n=0; while [ ! -e '{}' ] && [ $n -lt 600 ]; do sleep 0.1; n=$((n+1)); done\n\
                 echo 'Error: out of luck' >&2",
                go.display()
            ),
        );
        let probes = std::cell::Cell::new(0);
        let runtime = tokio::runtime::Runtime::new().expect("runtime");
        let error = runtime
            .block_on(await_managed_supervisor_serving(
                &mut supervisor,
                Duration::from_secs(60),
                || {
                    probes.set(probes.get() + 1);
                    if probes.get() == 2 {
                        std::fs::write(&go, "").expect("fixture: telling the stand-in to exit");
                    }
                    async { Ok(false) }
                },
            ))
            .expect_err("an exited child must fail startup");
        assert!(
            probes.get() >= 2,
            "a running child does not end the wait at the first check"
        );
        let text = format!("{error:#}");
        assert!(
            text.contains("exited during startup (exit status: 3) — out of luck. Log: "),
            "{text}"
        );
    }

    /// A supervisor that exits during startup is reported with the reason it
    /// wrote and with its log.
    ///
    /// Why: its stderr goes to a file in a hidden folder, so the refusal used
    /// to give an exit status and nothing else, on every launch, while the log
    /// held the whole explanation (a database from a newer release, say).
    /// Spec: the refusal names the status and the log file, and quotes the
    /// error the supervisor ended with: the last line that begins with
    /// `Error: ` and all that follows it, on one line, with its causes after
    /// colons and without the numbers and heading they are printed with, control
    /// characters spelled out, and with one period at its end. Without such a line
    /// in what this start wrote, or with nothing after the marker, it gives
    /// the log and generic recovery steps. An error of an earlier start is
    /// never quoted, nor is a line that merely contains the marker.
    /// A backtrace after the error is left
    /// out, a long error is shortened, and one that starts further back than is
    /// read is left out. A log moved aside at this start does not hide what the
    /// supervisor writes to the new one.
    #[farhelm_testtrace::test]
    fn an_exited_supervisor_is_reported_with_its_error_and_its_log() {
        use std::os::unix::fs::PermissionsExt as _;
        let state = tempfile::tempdir().expect("state");
        let refusal = |script: &str| {
            let supervisor = exited(exiting_supervisor(state.path(), script));
            ensure_managed_supervisor_running(&mut Some(supervisor))
                .expect_err("an exited supervisor refuses startup")
                .to_string()
        };
        let log_path = state.path().join(SUPERVISOR_LOG);
        let quoting = |error: &str| {
            format!(
                "the managed local supervisor exited during startup (exit status: 3) — {error} \
                 Log: {}",
                log_path.display()
            )
        };
        let named = startup_error(&format!(
            "the managed local supervisor exited during startup (exit status: 3). Log: {}",
            log_path.display()
        ))
        .to_string();
        assert!(named.contains("Open Farhelm again."), "{named}");

        assert_eq!(
            refusal(
                "printf 'INFO starting\\nError: not this one\\nError: first\\n\\nCaused by:\\n    a \\033[31mcause\\n\\nStack backtrace:\\n   0: main\\n' >&2"
            ),
            quoting("first: a <U+001B>[31mcause.")
        );
        assert_eq!(
            refusal(
                "printf 'Error: first\\n  2: more of it\\n\\nCaused by:\\n    0: second\\n       and more\\n    1: third.\\n' >&2"
            ),
            quoting("first 2: more of it: second and more: third.")
        );
        assert_eq!(refusal("printf 'Error: \\n' >&2"), named);
        // The error above is in the log now, from before the next starts.
        assert_eq!(
            refusal("printf 'INFO no Error: here\\n  Error: nor here\\n' >&2"),
            named
        );
        assert_eq!(refusal(":"), named);

        let long = refusal("printf 'Error: %02000d\\n' 7 >&2");
        let (before, after) = long.split_once("000").expect("a long error is quoted");
        assert!(
            before.ends_with(" — ")
                && after.len() < 1100 + log_path.as_os_str().len()
                && after.contains("0… Log: "),
            "{long}"
        );

        // One line so long that the part that is read starts inside it, right
        // at its second marker (the line break counts as read, too).
        let read = SUPERVISOR_LOG_TAIL as usize;
        let marker = "Error: ";
        let line = format!("{marker}{marker}{}", "x".repeat(read - 1 - marker.len()));
        assert!(
            line[line.len() + 1 - read..].starts_with(marker),
            "fixture: the part that is read starts at a marker"
        );
        assert_eq!(refusal(&format!("echo '{line}' >&2")), named);

        // Through the real start, which moves a full log aside.
        let log = open_supervisor_log(state.path()).expect("fixture: the log opens");
        log.set_len(SUPERVISOR_LOG_ROTATE_AT)
            .expect("fixture: a full log");
        let farhelm = state.path().join("farhelm");
        std::fs::write(
            &farhelm,
            "#!/bin/sh\necho 'Error: in the new log' >&2\nexit 3\n",
        )
        .unwrap();
        std::fs::set_permissions(&farhelm, std::fs::Permissions::from_mode(0o700)).unwrap();
        let started = SpawnInputs {
            farhelm: &farhelm,
            absolute: &farhelm,
            program: &ProgramFile::read(&farhelm).expect("the fixture program"),
            state_dir: state.path(),
            session_start_path: OsStr::new("/bin"),
        }
        .spawn(log)
        .expect("the fixture program starts");
        assert_eq!(
            ensure_managed_supervisor_running(&mut Some(exited(started)))
                .expect_err("an exited supervisor refuses startup")
                .to_string(),
            quoting("in the new log.")
        );
    }

    /// A check that fails does not end the wait for the supervisor this
    /// launch started.
    ///
    /// Why: a supervisor binds its socket before its startup sweeps and
    /// accepts connections only after them, so a check in between fails. That
    /// failure used to refuse the launch at once, beside a supervisor that was
    /// about to serve. Spec: with a running child, a check that fails twice and
    /// then answers ends the wait successfully on the third check.
    #[farhelm_testtrace::test]
    fn waiting_for_the_managed_supervisor_goes_on_after_a_failed_check() {
        let mut supervisor = stand_in_supervisor("exec sleep 60");
        let runtime = tokio::runtime::Runtime::new().expect("runtime");
        let probes = std::cell::Cell::new(0);
        runtime
            .block_on(await_managed_supervisor_serving(
                &mut supervisor,
                Duration::from_secs(60),
                || {
                    probes.set(probes.get() + 1);
                    let answer = match probes.get() {
                        1 | 2 => Err(anyhow::anyhow!("hello timed out")),
                        _ => Ok(true),
                    };
                    async move { answer }
                },
            ))
            .expect("a failed check is followed by another");
        assert_eq!(probes.get(), 3);
        end(supervisor.child);
    }

    /// A child that neither serves nor exits must not hold startup forever,
    /// whatever the checks run into.
    ///
    /// Why: the refusal at the deadline is all the user learns, and a failed
    /// check no longer ends the wait, so its error has to be in it. Pinned: the
    /// wait ends with an error that says the supervisor never started serving,
    /// which gives the last failed check's whole error, also when a later check
    /// only found nothing listening, and nothing about checks when none failed;
    /// a check that never finishes is cut off, so the wait still ends near its
    /// deadline. Each refusal names the child's log, the only diagnostic
    /// left if no probe failed. The paused clock fixes how many checks fit.
    #[farhelm_testtrace::test]
    fn waiting_for_the_managed_supervisor_gives_up_after_the_wait() {
        let mut supervisor = stand_in_supervisor("exec sleep 60");
        let expected = |cause: &str| {
            startup_error(&format!(
                "the managed local supervisor did not start serving within 0 seconds{cause}. Log: {}",
                supervisor.log.display()
            )).to_string()
        };
        let no_cause = expected("");
        let failed_check = expected(". The last error while checking it: check 2: no hello");
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .start_paused(true)
            .build()
            .expect("runtime");
        let error = runtime
            .block_on(await_managed_supervisor_serving(
                &mut supervisor,
                Duration::from_millis(200),
                || async { Ok(false) },
            ))
            .expect_err("a child that never serves must fail startup");
        assert_eq!(format!("{error:#}"), no_cause);

        let probes = std::cell::Cell::new(0);
        let error = runtime
            .block_on(await_managed_supervisor_serving(
                &mut supervisor,
                Duration::from_millis(600),
                || {
                    probes.set(probes.get() + 1);
                    let answer = match probes.get() {
                        3 => Ok(false),
                        // The log path must follow the probe's own period without adding another.
                        nth => Err(anyhow::anyhow!("no hello.").context(format!("check {nth}"))),
                    };
                    async move { answer }
                },
            ))
            .expect_err("a child whose checks all fail must fail startup");
        assert_eq!(probes.get(), 3, "a failure did not end the wait");
        assert_eq!(format!("{error:#}"), failed_check);

        let now = || runtime.block_on(async { tokio::time::Instant::now() });
        let started = now();
        let error = runtime
            .block_on(await_managed_supervisor_serving(
                &mut supervisor,
                Duration::from_millis(300),
                std::future::pending::<anyhow::Result<bool>>,
            ))
            .expect_err("a check that never finishes must fail startup");
        assert_eq!(format!("{error:#}"), no_cause);
        assert!(
            now() - started < Duration::from_secs(1),
            "a check that never finishes stretched the wait"
        );
        assert!(
            supervisor
                .child
                .try_wait()
                .expect("poll the stand-in")
                .is_none(),
            "the child is still running"
        );
        end(supervisor.child);
    }

    /// A lost UUID in either direction silently sends the window back to the primary display.
    /// Use equal-sized displays so only the callback wiring can distinguish them.
    #[test]
    fn frame_host_round_trips_the_display_across_a_move() {
        use farhelm_gui::desktop::{DisplayFrame, FrameFacts, FrameRect, Observed};
        use window_state::{FrameKeeper, LoadedWindowState, WindowRect, WindowState};
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(window_state::WINDOW_STATE_FILE);
        let saved = WindowState {
            version: window_state::WINDOW_STATE_VERSION,
            normal: WindowRect {
                x: 10,
                y: 20,
                width: 900,
                height: 650,
            },
            display: Some("two".into()),
            maximized: false,
        };
        window_state::save_window_state(&path, &saved).unwrap();
        let mut host = frame_host(Rc::new(RefCell::new(FrameKeeper::load(path.clone()))));
        let facts = FrameFacts {
            displays: ["one", "two"]
                .map(|id| DisplayFrame {
                    id: Some(id.into()),
                    bounds: FrameRect {
                        x: 0,
                        y: 0,
                        width: 1920,
                        height: 1080,
                    },
                })
                .into(),
            positions_trusted: true,
            default_size: (1100, 760),
        };
        let placement = (host.restore)(facts.clone()).unwrap();
        assert_eq!(placement.display.as_deref(), Some("two"));
        let mut report = Observed {
            display: placement.display,
            frame: placement.frame,
            maximized: false,
            fullscreen: false,
        };
        (host.observe)(facts.clone(), report.clone());
        report.display = Some("one".into());
        (host.observe)(facts, report);
        (host.settled)();
        let LoadedWindowState::Valid(after) = window_state::load_window_state(&path) else {
            panic!("missing moved frame")
        };
        assert_eq!(
            after,
            WindowState {
                display: Some("one".into()),
                ..saved
            }
        );
    }

    /// Quit must close the helm's private bundle directories even when the process skips destructors.
    /// Prove the actual callback reaches that registry by repeating two successful transfers against a
    /// still-serving helm. Closing admission lasts for the process, so run this in its own child even
    /// when the test runner shares one process among tests.
    #[farhelm_testtrace::test]
    async fn desktop_quit_closes_configuration_bundle_scratch() {
        use window_state::{
            FrameKeeper, LoadedWindowState, Observed, WindowRect, load_window_state,
        };

        const CHILD: &str = "FARHELM_TEST_BUNDLE_QUIT_CHILD";
        const STEP: Duration = Duration::from_secs(60);
        if std::env::var_os(CHILD).is_none() {
            let mut child = Command::new(std::env::current_exe().unwrap());
            child
                .args([
                    "--exact",
                    "tests::desktop_quit_closes_configuration_bundle_scratch",
                    "--nocapture",
                ])
                .env(CHILD, "1");
            let limits = farhelm_teststate::process::CommandRunLimits::new(
                STEP * 2,
                Duration::from_secs(1),
                16 * 1024,
                16 * 1024,
                32 * 1024,
            )
            .unwrap();
            let output = farhelm_teststate::process::run_bounded(&mut child, &limits).unwrap();
            assert!(
                output.direct_child_reaped
                    && !output.timed_out
                    && output.status.is_some_and(|status| status.success())
                    && output.errors.is_empty()
                    && String::from_utf8_lossy(&output.stdout.prefix).contains("1 passed"),
                "the child must run and pass the quit test: {output:?}"
            );
            return;
        }

        let dir = tempfile::tempdir().unwrap();
        let mut args = embedded_helm_args(dir.path().join("state"), None, None, false, None);
        args.check_announcements = false;
        let (ready_tx, ready) = mpsc::channel();
        let (shutdown, shutdown_rx) = tokio::sync::oneshot::channel();
        let helm = std::thread::spawn(move || {
            farhelm_helm::run_embedded(args, None, None, ready_tx, shutdown_rx)
        });
        let ready = ready
            .recv_timeout(STEP)
            .expect("the embedded helm became ready");
        let client = loopback_client().unwrap();
        let request = |method, path: &str| {
            client
                .request(method, format!("http://{}/api/{path}", ready.addr))
                .bearer_auth(&ready.native_device_secret)
                .timeout(STEP)
        };
        let export = || {
            request(reqwest::Method::POST, "config/export")
                .json(&farhelm_proto::gui_api::config_bundle::ExportConfigRequest::default())
        };
        let reply = export().send().await.unwrap();
        assert_eq!(reply.status(), reqwest::StatusCode::OK);
        let bundle = reply.bytes().await.unwrap();
        let inspect =
            || request(reqwest::Method::POST, "config/import/inspect").body(bundle.clone());
        assert_eq!(
            inspect().send().await.unwrap().status(),
            reqwest::StatusCode::OK
        );

        // Send the quit request to a separate receiver. Losing the real server would hide whether
        // cleanup ran, as would checking only that the transfer failed.
        let (sender, mut receiver) = tokio::sync::oneshot::channel();
        let stop = HelmShutdown {
            shutdown: Some(sender),
            expected: Arc::new(AtomicBool::new(false)),
        };
        let path = dir.path().join(window_state::WINDOW_STATE_FILE);
        let mut keeper = FrameKeeper::load(path.clone());
        let frame = WindowRect {
            x: 0,
            y: 0,
            width: 900,
            height: 650,
        };
        keeper.observe(
            Observed {
                frame,
                display: Some("external".into()),
                maximized: false,
                fullscreen: false,
            },
            &[frame],
            true,
        );
        assert!(!path.try_exists().unwrap());
        let quit = desktop_on_quit(
            dir.path().join(second_launch::SOCKET_FILE),
            stop,
            Rc::new(RefCell::new(keeper)),
        );
        quit();
        assert_eq!(receiver.try_recv(), Ok(()));
        assert!(
            matches!(load_window_state(&path), LoadedWindowState::Valid(state) if state.normal == frame && state.display.as_deref() == Some("external"))
        );
        assert_eq!(
            request(reqwest::Method::GET, "hosts")
                .send()
                .await
                .unwrap()
                .status(),
            reqwest::StatusCode::OK
        );
        for (request, message) in [
            (export(), "the configuration could not be exported"),
            (inspect(), "the configuration could not be read or written"),
        ] {
            let reply = request.send().await.unwrap();
            assert_eq!(reply.status(), reqwest::StatusCode::INTERNAL_SERVER_ERROR);
            assert_eq!(reply.text().await.unwrap(), message);
        }
        drop(client);
        shutdown.send(()).unwrap();
        helm.join().unwrap().expect("the helm shut down cleanly");
    }

    /// A helm stop requester dropped without `request` still marks the stop
    /// as expected, before its sender closes; `request` marks it and sends.
    ///
    /// Why: GPUI can drop its quit handlers uncalled, and the dropped sender
    /// stops the helm. Without the flag the helm's monitor would show the
    /// "Farhelm stopped unexpectedly" alert on an ordinary quit.
    /// Spec: after either path the flag is set and the helm's receiver sees
    /// its stop (a closed channel for the drop, a value for `request`).
    #[farhelm_testtrace::test]
    fn a_dropped_helm_stop_requester_still_expects_the_stop() {
        let expected = Arc::new(AtomicBool::new(false));
        let (sender, mut receiver) = tokio::sync::oneshot::channel();
        drop(HelmShutdown {
            shutdown: Some(sender),
            expected: Arc::clone(&expected),
        });
        assert!(
            expected.load(Ordering::Acquire),
            "a dropped requester expects the stop"
        );
        assert_eq!(
            receiver.try_recv(),
            Err(tokio::sync::oneshot::error::TryRecvError::Closed),
            "the dropped sender stops the helm"
        );

        let expected = Arc::new(AtomicBool::new(false));
        let (sender, mut receiver) = tokio::sync::oneshot::channel();
        HelmShutdown {
            shutdown: Some(sender),
            expected: Arc::clone(&expected),
        }
        .request();
        assert!(
            expected.load(Ordering::Acquire),
            "a requested stop is expected"
        );
        assert_eq!(receiver.try_recv(), Ok(()), "request sends the stop");
    }

    /// The startup guard marks the embedded helm's shutdown as expected when
    /// startup fails, and leaves it alone once startup succeeds.
    ///
    /// Why: a startup error after the helm is ready stops the helm on purpose,
    /// and without the flag the helm's monitor showed the "Farhelm stopped
    /// unexpectedly" alert, racing the real error (on macOS, a second or
    /// wrong native alert). Spec: dropping the armed guard sets the flag;
    /// dropping a disarmed one does not, so the bootstrap's own `Drop` stays
    /// the only thing that expects a shutdown after success.
    #[farhelm_testtrace::test]
    fn the_startup_guard_expects_the_helm_shutdown_only_on_failure() {
        let expected = Arc::new(AtomicBool::new(false));
        drop(ExpectHelmShutdownUnlessDisarmed(Some(Arc::clone(
            &expected,
        ))));
        assert!(
            expected.load(Ordering::Acquire),
            "a failed startup expects the shutdown"
        );

        let expected = Arc::new(AtomicBool::new(false));
        let mut guard = ExpectHelmShutdownUnlessDisarmed(Some(Arc::clone(&expected)));
        guard.disarm();
        drop(guard);
        assert!(
            !expected.load(Ordering::Acquire),
            "a successful startup leaves it alone"
        );
    }

    /// EOF and an overlarge header cannot earn the success response used by the proxy test.
    #[farhelm_testtrace::test]
    fn proxy_fixture_rejects_incomplete_and_oversized_headers() {
        for (request, expected) in [
            (
                b"GET / HTTP/1.1\r\n".to_vec(),
                "fixture request ended before headers",
            ),
            (vec![b'x'; 16 * 1024], "fixture request head too large"),
        ] {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let addr = listener.local_addr().unwrap();
            let server = spawn_proxy_test_server(listener, true);
            let mut peer =
                std::net::TcpStream::connect_timeout(&addr, Duration::from_secs(1)).unwrap();
            peer.set_write_timeout(Some(Duration::from_secs(1)))
                .unwrap();
            peer.set_read_timeout(Some(Duration::from_secs(1))).unwrap();
            peer.write_all(&request).unwrap();
            peer.shutdown(std::net::Shutdown::Write).unwrap();
            assert_eq!(
                server.result.recv_timeout(Duration::from_secs(4)).unwrap(),
                Err(expected)
            );
            server.owner.finish(Duration::from_secs(1)).unwrap();
            assert_eq!(peer.read(&mut [0; 1]).unwrap(), 0);
        }
    }

    /// A completed request receives the full response, and a contacted proxy reports that contact.
    #[farhelm_testtrace::test]
    fn proxy_fixture_reports_served_requests_and_proxy_connections() {
        for serve in [false, true] {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let addr = listener.local_addr().unwrap();
            let server = spawn_proxy_test_server(listener, serve);
            let mut peer =
                std::net::TcpStream::connect_timeout(&addr, Duration::from_secs(1)).unwrap();
            if serve {
                peer.set_write_timeout(Some(Duration::from_secs(1)))
                    .unwrap();
                peer.set_read_timeout(Some(Duration::from_secs(1))).unwrap();
                peer.write_all(b"GET / HTTP/1.1\r\nHost: localhost\r\n\r\n")
                    .unwrap();
                let mut response = String::new();
                peer.read_to_string(&mut response).unwrap();
                assert_eq!(
                    response,
                    "HTTP/1.1 200 OK\r\nContent-Length: 6\r\nConnection: close\r\n\r\ndirect"
                );
            }
            assert_eq!(
                server.result.recv_timeout(Duration::from_secs(4)).unwrap(),
                Ok(true)
            );
            server.owner.finish(Duration::from_secs(1)).unwrap();
        }
    }

    /// Ambient proxy variables belong only to the child. The parent owns both
    /// listeners so it can prove the loopback request reached its destination
    /// and never opened a connection to the proxy.
    #[farhelm_testtrace::test]
    fn desktop_loopback_client_ignores_an_ambient_proxy() {
        if std::env::var_os(PROXY_CHILD_ENV).is_some() {
            let target = std::env::var(PROXY_TARGET_ENV).unwrap();
            // The child is a fresh test-process invocation, so it needs this
            // test's capture to own the fixture runtime through the assertion.
            let context = farhelm_testtrace::current_thread_context()
                .expect("the test wrapper installs a thread context");
            context
                .with_runtime(
                    farhelm_testtrace::RuntimeConfig {
                        flavor: farhelm_testtrace::RuntimeFlavor::MultiThread,
                        worker_threads: None,
                        start_paused: false,
                    },
                    |runtime| {
                        let body = runtime.block_on(async {
                            loopback_client()
                                .unwrap()
                                .get(target)
                                .timeout(Duration::from_secs(2))
                                .send()
                                .await
                                .unwrap()
                                .text()
                                .await
                                .unwrap()
                        });
                        assert_eq!(body, "direct");
                    },
                )
                .unwrap();
            return;
        }

        let target = TcpListener::bind("127.0.0.1:0").unwrap();
        let target_addr = target.local_addr().unwrap();
        let target_server = spawn_proxy_test_server(target, true);
        let proxy = TcpListener::bind("127.0.0.1:0").unwrap();
        let proxy_addr = proxy.local_addr().unwrap();
        let proxy_server = spawn_proxy_test_server(proxy, false);

        let mut child = std::process::Command::new(std::env::current_exe().unwrap());
        child
            .args([
                "--exact",
                "tests::desktop_loopback_client_ignores_an_ambient_proxy",
                "--nocapture",
            ])
            .env(PROXY_CHILD_ENV, "1")
            .env(PROXY_TARGET_ENV, format!("http://{target_addr}/"))
            .env("HTTP_PROXY", format!("http://{proxy_addr}"))
            .env("HTTPS_PROXY", format!("http://{proxy_addr}"))
            .env("ALL_PROXY", format!("http://{proxy_addr}"))
            .env("NO_PROXY", "");
        let limits = farhelm_teststate::process::CommandRunLimits::new(
            Duration::from_secs(10),
            Duration::from_secs(1),
            16 * 1024,
            16 * 1024,
            32 * 1024,
        )
        .unwrap();
        let output = farhelm_teststate::process::run_bounded(&mut child, &limits).unwrap();
        assert!(
            output.direct_child_reaped
                && !output.timed_out
                && output.status.is_some_and(|status| status.success())
                && output.errors.is_empty(),
            "proxy child failed: {output:?}"
        );
        assert!(
            String::from_utf8_lossy(&output.stdout.prefix).contains("1 passed"),
            "the selected child test must actually run: {output:?}"
        );
        assert_eq!(
            target_server
                .result
                .recv_timeout(Duration::from_secs(4))
                .unwrap(),
            Ok(true)
        );
        target_server.owner.finish(Duration::from_secs(1)).unwrap();
        assert_eq!(
            proxy_server
                .result
                .recv_timeout(Duration::from_secs(4))
                .unwrap(),
            Ok(false)
        );
        proxy_server.owner.finish(Duration::from_secs(1)).unwrap();
    }
}
