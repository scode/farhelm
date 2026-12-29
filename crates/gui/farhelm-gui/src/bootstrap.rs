//! The bootstrap: install every piece of app-wide state, then open the main window.
//!
//! R-TNE41: one sequence installs all app-wide state before anything runs,
//! because GPUI panics when code reads a global that is not installed yet, and startup callbacks can fire earlier than
//! one expects (another GPUI app aborted 176 ms after launch that way). Order matters here. In [`run`], before any of
//! it, an agent build starts the test-automation bridge (so a run whose window fails to open can still be inspected),
//! and the host's quit wiring is installed (so a quit requested while the window is still opening is not lost). Then
//! [`install`]: in an agent build, the startup overrides a screenshot batch passes and a staged run's session values
//! (`agent_startup`), so the theme, the first window and the first snapshot's store see them; then Kit's own init (it
//! installs its theme and the text input's actions), then the bundled fonts, then Farhelm's theme, which re-projects
//! Kit's theme from Farhelm's tokens, then Farhelm's key bindings (after Kit's, so a deeper Farhelm context wins where
//! both bind a key), the focus coordinator's and the layer manager's registries, the ticker, the local time zone (UTC
//! until the host's arrives), the notice center, the selected session, waiting download results and, in test builds,
//! the render counter. Last come the desktop integration's menus, after every key binding exists, because a Mac menu reads
//! the shortcuts it shows once, when it is set. Then the coordinator starts following the host's answer for which
//! controls Tab reaches, and in an agent build the ticker counts every window as active so a run under headless Mutter
//! still animates. Kit owns the motion preference, which the ticker follows live. The app's
//! clock times follow the host's time zone if it hands one in (so the window's first frame already writes local times),
//! the desktop integration keeps the host's source of the license notices and its updater or location warning for
//! the first frame, the host's status-sound player is installed if it has one (before any
//! window exists to decide a sound), and the microphone backend is installed without opening any input. Dictated
//! recordings an earlier run left are read in the background and offered at their sessions. The UI channel
//! to the helm opens so the first frame already reflects where the connection stands. Only then does a window open
//! at the frame the host restored if it restored one. Once
//! it is open, the window is handed to the desktop integration, which makes its close quit the app, tells the host
//! about every change to its frame, and follows the host's reports of a second launch, which bring it forward.
//! Everything from [`install`] on is `start`, which a test runs on GPUI's test platform.
//!
//! GPUI opens a window from a foreground task rather than inside the call that asks for it, so [`run`]'s callback
//! returns before the main window exists. What must follow the opening (the quit on close, the saved frame, second
//! launches) therefore runs from that task, all in one update, and a window that fails to open is reported from there.
//!
//! The desktop integration ([`crate::desktop`]) is area code. The bootstrap only calls into it at those points and
//! passes the host's values through untouched, reading no field of the desktop module's types, so the area fills in
//! menus, quitting on close, the saved frame, the title band, the notices, the updater and second launches without
//! changing this file.
//!
//! Nothing here may panic: on macOS this runs inside an AppKit callback, where a panic aborts the process. Failures are
//! returned, and [`run`] hands them to the host's [`Host::on_startup_failure`], which owns how the process reports them.

use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;
use std::rc::Rc;

use gpui::{
    AnyWindowHandle, App, AppContext as _, Global, Size, Subscription, Task, WindowBounds,
    WindowOptions, px, size,
};
use gpui_component::Root;

use crate::assets::{self, Assets};
use crate::main_view::MainView;
use crate::render_count;
use crate::theme::{self, Preference};
use crate::{
    actions, desktop, focus, layers, local_state, local_time, notices, session, sounds, ticker,
    voice,
};

/// The smallest window the app supports, in logical pixels.
///
/// The old app set no minimum; its reference screenshots show 716 by 560 as the smallest size at which the sidebar at
/// its default width and the main pane's 320-pixel floor still fit side by side. 720 by 560 rounds that up. R-A373P
/// states the minimum.
pub const MIN_WINDOW_SIZE: Size<gpui::Pixels> = size(px(720.), px(560.));

/// The window's size on a first launch, before any saved frame exists, fitted to the display: the old app's safe
/// fallback (`safe_fallback` in the desktop app's window state, 1100 by 760), which fits a 1440 by 900 display with room
/// to spare. R-PQG7D: a first launch opens at a safe size centered on a current display.
pub const DEFAULT_WINDOW_SIZE: Size<gpui::Pixels> = size(px(1100.), px(760.));

/// The window's title as the system shows it (window lists, the dock's window menu).
pub const WINDOW_TITLE: &str = "Farhelm";

/// The app's identity on Linux: the Wayland app id and the X11 window class. It matches the bundle identifier
/// `scripts/install.sh` writes into the macOS app's Info.plist, so the app has one name everywhere. On macOS GPUI
/// ignores it (its `set_app_id` does nothing); the app's identity there, and anything keyed by it, comes from that
/// Info.plist.
pub const APP_ID: &str = "org.scode.farhelm.desktop";

/// Install all app-wide state. Call once, inside the GPUI app, before opening any window.
pub fn install(cx: &mut App) -> anyhow::Result<()> {
    #[cfg(feature = "agent")]
    crate::agent_startup::install_from_env(cx)?;
    install_app_state(cx)
}

/// Everything [`install`] does after an agent build has read its startup overrides. Split out so a test can install
/// overrides of its own (tests never set the process environment) and then run exactly what a launch runs.
pub(crate) fn install_app_state(cx: &mut App) -> anyhow::Result<()> {
    // Farhelm's interface runs left to right only. Kit would otherwise pick a direction from the system's language, and
    // on an Arabic or Hebrew system mirror its own fields, and the arrow keys in them, inside a window that is not
    // mirrored. It leaves a direction that is already set alone, so this comes before its `init`.
    gpui_base::LayoutDirection::Ltr.set_global(cx);
    // Before Kit's `init` too: it would look for fonts of its own on the machine, which can panic.
    theme::install_kit(cx);
    gpui_component::init(cx);
    crate::desktop::title_band::install_activation_filter(cx);
    cx.text_system().add_fonts(assets::ui_fonts())?;
    cx.text_system().add_fonts(assets::terminal_fonts())?;
    // Every launch starts at System, the old app's default, until the first snapshot brings the choice stored in the
    // helm's preferences, which the main view then follows (`settings::follow_stored_appearance`). An agent run may
    // force light or dark instead, and then keeps it for the whole run (see `starting_preference`).
    theme::install(starting_preference(cx), cx.window_appearance(), cx);
    actions::install(cx);
    focus::install(cx);
    layers::install(cx);
    ticker::install(cx);
    local_time::install(cx);
    notices::install(cx);
    local_state::install(cx);
    crate::store::downloads::install(cx);
    cx.set_global(voice::Recorder::default());
    voice::recordings::install(cx);
    crate::terminal::install_carried(cx);
    render_count::install(cx);
    // Last: see the module docs.
    desktop::install_menus(cx);
    Ok(())
}

// ---- Reading what the bootstrap installed ----------------------------------------------------------------------------

/// The app-wide state [`install`] put in place as `T`, for a foundation reading its own global: `None` only when the
/// bootstrap did not install it, which is a bug in the bootstrap or in a test's setup, never a state the app runs in.
///
/// GPUI's own `global` panics on a missing global, and on macOS that panic would abort the app inside an AppKit
/// callback, so a foundation never calls it on its own state. This is the one place that decides what a missing global
/// does instead: a debug build (every test, and every agent build) fails at once with an assertion naming the global,
/// so an omission fails the first test that reaches it rather than quietly turning a feature into one that does
/// nothing; a release build logs an error and the caller carries on without the global, doing what its doc says it
/// does then.
///
/// Not for state that is optional by design (the helm connection, which some tests never start; agent startup
/// overrides, which only agent builds install; state a module creates on first use): those keep their own lookups.
pub(crate) fn installed<T: Global>(cx: &App) -> Option<&T> {
    let global = cx.try_global::<T>();
    report_if_missing::<T>(global.is_some());
    global
}

/// [`installed`], for a foundation that changes its own global.
pub(crate) fn installed_mut<T: Global>(cx: &mut App) -> Option<&mut T> {
    let present = cx.has_global::<T>();
    report_if_missing::<T>(present);
    if present {
        Some(cx.global_mut::<T>())
    } else {
        None
    }
}

/// Report a global the bootstrap should have installed, unless it is `present`: an error in the log always, and a
/// failed assertion in a debug build.
fn report_if_missing<T>(present: bool) {
    let name = std::any::type_name::<T>();
    if !present {
        tracing::error!("{name} is missing: the bootstrap did not install it before it was read");
    }
    debug_assert!(
        present,
        "{name} is missing: the bootstrap did not install it before it was read"
    );
}

/// The appearance preference a launch starts with: System, the old app's default, unless an agent run forced one
/// ([`crate::agent_startup`]). Only agent builds install overrides from the environment, so every other launch starts
/// at System until the first snapshot brings the stored choice; a test may install overrides of its own.
fn starting_preference(cx: &App) -> Preference {
    crate::agent_startup::current(cx)
        .preference
        .unwrap_or(Preference::System)
}

/// The size a first launch asks for before fitting it to the display: [`DEFAULT_WINDOW_SIZE`], unless an agent run
/// asked for another ([`crate::agent_startup`]), as with `starting_preference`.
fn first_launch_size(cx: &App) -> Size<gpui::Pixels> {
    crate::agent_startup::current(cx)
        .window_size
        .unwrap_or(DEFAULT_WINDOW_SIZE)
}

/// The main window's options when no saved frame was restored: a first launch, and every launch of a host that keeps
/// no frame. See [`window_options_at`].
pub fn window_options(cx: &App) -> WindowOptions {
    window_options_at(None, cx)
}

/// The main window's options: title, app identity, minimum size, the desktop integration's chrome, and where it opens.
///
/// It opens at `restored`, the frame the host restored ([`desktop::restore_frame`]), maximized or not as that says.
/// Without one it opens at the first-launch size centered on the display. An agent run's window size wins over a
/// restored frame: a screenshot batch labels each capture with the size it asked for, and the machine's saved frame
/// must not change that.
pub fn window_options_at(
    restored: Option<(WindowBounds, Option<gpui::DisplayId>)>,
    cx: &App,
) -> WindowOptions {
    let agent_size = crate::agent_startup::current(cx).window_size;
    let (window_bounds, display_id) = match restored {
        Some(restored) if agent_size.is_none() => restored,
        _ => (
            WindowBounds::centered(None, first_launch_fitted_size(cx), cx),
            None,
        ),
    };
    let mut options = WindowOptions {
        window_bounds: Some(window_bounds),
        display_id,
        window_min_size: Some(MIN_WINDOW_SIZE),
        app_id: Some(APP_ID.into()),
        titlebar: Some(gpui::TitlebarOptions {
            title: Some(WINDOW_TITLE.into()),
            ..Default::default()
        }),
        // Inactive windows draw at full rate, as the old app's did, instead of GPUI's 30 frames a second (the
        // maintainer decided this on 2026-11-13); TODO.md revisits the cost to battery while a background window shows
        // long agent output.
        inactive_frame_interval: None,
        ..Default::default()
    };
    desktop::dress_window(&mut options, cx);
    options
}

/// The first-launch size fitted to the primary display: never larger than the display, so a first launch on a small
/// screen gets the whole screen, not an overflowing frame.
fn first_launch_fitted_size(cx: &App) -> Size<gpui::Pixels> {
    let wanted = first_launch_size(cx);
    match cx.primary_display() {
        Some(display) => {
            let screen = display.bounds().size;
            size(
                wanted.width.min(screen.width),
                wanted.height.min(screen.height),
            )
        }
        None => wanted,
    }
}

/// Open the main window, at `restored` if the host restored a frame ([`window_options_at`]): Kit's `Root` around
/// Farhelm's main view. The task answers with the window once it is open and `opened` has run, or with why it could
/// not open. Dropping the task before then cancels the opening.
///
/// The builder closure only builds views. Anything that changes app state or redraws (matching the theme to the
/// window's appearance, and the caller's `opened`) runs once the window exists: work inside `open_window`'s builder is
/// a cookbook trap. It all runs in one update, so nothing sees it partly done. GPUI hands the window over one turn of the
/// event loop after it opened, though, so for that turn the window is open with none of it done, its close not yet
/// quitting the app. A window already gone by then is an error here, like one that never opened.
fn open_main_window(
    restored: Option<(WindowBounds, Option<gpui::DisplayId>)>,
    opened: impl FnOnce(AnyWindowHandle, &mut App) + 'static,
    cx: &mut App,
) -> Task<anyhow::Result<AnyWindowHandle>> {
    let opening = cx.open_window(window_options_at(restored, cx), |window, cx| {
        let main = cx.new(|cx| MainView::new(window, cx));
        cx.new(|cx| Root::new(main, window, cx))
    });
    cx.spawn(async move |cx| {
        let handle = opening.await?;
        cx.update(|cx| {
            handle.update(cx, |_, window, cx| {
                theme::follow_system(window.appearance(), cx)
            })?;
            opened(handle.into(), cx);
            Ok(handle.into())
        })
    })
}

/// What the process that embeds the GUI hands it: how the process asks the app to quit, and what to do while it does.
///
/// The GUI does not own the process. The desktop binary started the helm the GUI talks to and owns its shutdown, and it
/// turns operating-system requests (SIGTERM, Ctrl+C) into a quit; the GUI only runs the event loop in between.
pub struct Host {
    /// Resolves when the process wants the app to quit. The app then quits the ordinary way, running [`Self::on_quit`].
    /// A future that never resolves is fine: the app then quits only when its user quits it.
    pub quit_requested: Pin<Box<dyn Future<Output = ()>>>,
    /// Runs once while the app quits, on the main thread, inside GPUI's quit deadline (`gpui::SHUTDOWN_TIMEOUT`,
    /// 200 ms), so it may only start slow work, never wait for it. On macOS the process exits right after the quit
    /// handlers, so anything still running then dies with it; on Linux [`run`] returns and the caller can finish the
    /// work.
    pub on_quit: Box<dyn FnOnce()>,
    /// Runs, on the main thread, when the app cannot start: installing app-wide state or opening the main window
    /// failed, so there is no window to show the error in. It receives the error's full description. The host decides
    /// how a windowless failure reaches the user (the desktop binary shows its native refusal and exits); if it
    /// returns, the app quits.
    pub on_startup_failure: Box<dyn FnOnce(String)>,
    /// Which controls a plain Tab reaches on this platform: the system's Keyboard navigation setting on macOS, every
    /// control elsewhere (decided on 2026-11-13 for the GPUI migration: the Mac keeps the old app's behavior, and the
    /// Linux app follows the GTK/Qt convention because Linux has no such setting). Asked on every Tab and Shift+Tab
    /// press, on the main thread; it must answer quickly and never fail (a setting it cannot read answers the
    /// platform's default).
    pub tab_reach: Box<dyn Fn() -> focus::TabReach>,
    /// The helm this window talks to: the embedded helm's address and the device credential it minted for this
    /// process. `None` opens no channel, so the window stays at "Connecting to the helm…" (useful only in tests).
    pub helm: Option<farhelm_helm_client::HelmEndpoint>,
    /// The standing signed-feed brick fixture reserves its first announcement presentation for the bell.
    pub announcements_from_bell: bool,
    /// Builds the license notices that must travel with the binary, as the "Open-Source Notices" window shows them. A
    /// function, not the text, because the text is close to a megabyte and is needed only while that window is open.
    /// Handed to the desktop integration before the window opens.
    pub licenses: fn() -> String,
    /// How the main window's frame is restored at launch and remembered while it changes. `None` opens the window at
    /// the default frame centered on the display every time (tests, and any host with nowhere to save a frame).
    pub window_frame: Option<desktop::FrameHost>,
    /// The host supplies either an updater or a passive location warning before the window opens.
    /// A host with neither (including a development build) supplies `None`.
    pub updater: Option<desktop::UpdateSource>,
    /// How the host reports that the app was launched again while it runs. `None` means no second launch is reported
    /// (tests, and a host that listens for none). Handed to the desktop integration with the main window once it is
    /// open.
    pub activations: Option<desktop::Activations>,
    /// What plays the status sounds ([`sounds::Player`]). `None` plays nothing (tests, and a host with no platform
    /// player): the GUI still decides every sound, and the switches in Settings still change, but nothing is heard.
    /// Installed before the main window opens, so the player is already in place for the first sound the window
    /// decides.
    pub player: Option<Rc<dyn sounds::Player>>,
    /// Installed before any window opens and asked to stop before `on_quit`, even when the platform skips destructors.
    pub recorder: Rc<dyn voice::VoiceRecorder>,
    /// Where dictated speech is saved until it's delivered, private to the user. The GUI creates the folder with the
    /// first recording. `None` keeps recordings in memory only, and the bar of a kept one says so.
    pub voice_recordings: Option<PathBuf>,
    /// The platform's time zone, which every clock time the app shows is written in ([`local_time`]). `None` writes
    /// them in UTC (tests, and a host that cannot read one). Followed before the main window opens, so its first frame
    /// already shows local times.
    pub time_zone: Option<&'static dyn local_time::TimeZone>,
}

/// The part of the [`Host`] that [`start`] uses: everything but the quit wiring, which [`run`] installs before it, and
/// the startup failure handler, which [`start_or_refuse`] calls when `start` fails.
struct Startup {
    tab_reach: focus::TabReachSource,
    helm: Option<farhelm_helm_client::HelmEndpoint>,
    announcements_from_bell: bool,
    licenses: fn() -> String,
    window_frame: Option<desktop::FrameHost>,
    updater: Option<desktop::UpdateSource>,
    activations: Option<desktop::Activations>,
    player: Option<Rc<dyn sounds::Player>>,
    recorder: Option<Rc<dyn voice::VoiceRecorder>>,
    voice_recordings: Option<PathBuf>,
    time_zone: Option<&'static dyn local_time::TimeZone>,
}

/// Install all app-wide state, then open the main window and hand it to the desktop integration: the startup order the
/// module docs give, from [`install`] on. An error means the state could not be installed and no window was asked for.
/// The task answers with the window once it is open and handed over. Split out of [`run`], which needs the real
/// platform, so a test can run the same sequence on GPUI's test platform and see what it calls when.
fn start(startup: Startup, cx: &mut App) -> anyhow::Result<Task<anyhow::Result<AnyWindowHandle>>> {
    let Startup {
        tab_reach,
        helm,
        announcements_from_bell,
        licenses,
        window_frame,
        updater,
        activations,
        player,
        recorder,
        voice_recordings,
        time_zone,
    } = startup;
    install(cx)?;
    if announcements_from_bell {
        cx.set_global(crate::welcome::AnnouncementsFromBell);
    }
    focus::follow_tab_reach(tab_reach, cx);
    if let Some(time_zone) = time_zone {
        local_time::follow_platform(time_zone, cx);
    }
    // Headless Mutter reports every window inactive forever, and the bridge's runs are where an agent watches the app
    // animate, so agent builds count windows as active (R-ARD2Y).
    #[cfg(feature = "agent")]
    ticker::set_active_override(Some(true), cx);
    desktop::keep_licenses(licenses, cx);
    desktop::keep_updater(updater, cx);
    if let Some(recorder) = recorder {
        voice::install(recorder, cx);
    }
    if let Some(folder) = voice_recordings {
        voice::recordings::open(folder, cx);
    }
    if let Some(player) = player {
        sounds::install_player(player, cx);
    }
    if let Some(endpoint) = helm {
        session::connect(endpoint, cx)?;
    }
    let (restored, follow) = desktop::restore_frame(window_frame, cx);
    Ok(open_main_window(
        restored,
        move |main, cx| {
            desktop::quit_when_closed(main, cx);
            desktop::follow_frame(main, follow, cx);
            desktop::follow_activations(main, activations, cx);
        },
        cx,
    ))
}

/// The startup still under way, held as a global because dropping the task would cancel the window it is opening. It
/// stays after the window is open, when it holds nothing but a finished task.
struct Opening {
    _task: Task<()>,
}

impl Global for Opening {}

/// What keeps the app's quit wiring alive for the life of the app: the task waiting on [`Host::quit_requested`] and the
/// quit handler's registration. Dropping either would silently cancel it, so the app holds both as a global.
struct QuitWiring {
    _requested: Task<()>,
    _on_quit: Subscription,
}

impl Global for QuitWiring {}

/// The microphone must stop even when macOS exits without running Drop.
/// Hold the recorder directly so startup failures can quit before the GUI
/// has installed its globals. Tell the holder before cleanup that no upload
/// may start. Only the local writer can still have work to finish afterwards.
fn quit_handler(
    recorder: Rc<dyn voice::VoiceRecorder>,
    on_quit: Box<dyn FnOnce()>,
    cx: &App,
) -> Subscription {
    let mut on_quit = Some(on_quit);
    cx.on_app_quit(move |cx| {
        // GPUI releases the windows' views right after this.
        voice::recordings::quit(cx);
        if let Some(on_quit) = on_quit.take() {
            recorder.quit();
            on_quit();
        }
        voice::recordings::finish_deletions_on_quit(cx)
    })
}

/// Run the desktop GUI until it quits. The desktop binary calls this after it has started the helm it embeds.
///
/// On Linux this returns once the app has quit (when its main window closes, among other ways). On macOS it never
/// returns: quitting ends the process.
pub fn run(host: Host) {
    let Host {
        quit_requested,
        on_quit,
        on_startup_failure,
        tab_reach,
        helm,
        announcements_from_bell,
        licenses,
        window_frame,
        updater,
        activations,
        player,
        recorder,
        voice_recordings,
        time_zone,
    } = host;
    let startup = Startup {
        tab_reach: Rc::from(tab_reach),
        helm,
        announcements_from_bell,
        licenses,
        window_frame,
        updater,
        activations,
        player,
        recorder: Some(recorder.clone()),
        voice_recordings,
        time_zone,
    };
    gpui_platform::application()
        .with_assets(Assets)
        .run(move |cx: &mut App| {
            // First, so a run under the bridge can still be inspected when the window fails to open. A no-op unless
            // the app was launched by the bridge's command line (it reads `GPUI_AGENT_SOCKET`).
            #[cfg(feature = "agent")]
            gpui_agent::init(cx);
            let on_quit = quit_handler(recorder, on_quit, cx);
            let requested = cx.spawn(async move |cx| {
                quit_requested.await;
                cx.update(|cx| cx.quit());
            });
            cx.set_global(QuitWiring {
                _requested: requested,
                _on_quit: on_quit,
            });
            start_or_refuse(startup, on_startup_failure, cx);
        });
}

/// [`start`], with a failure handed to the host's [`Host::on_startup_failure`] and the app quit: a startup that failed
/// has no window to say why in, so the host's refusal is the only report the user gets. Split out of [`run`] so a test
/// can make the window fail to open on GPUI's test platform and see the failure reach the host. Returns before the
/// window is open, so the failure is reported from a task ([`Opening`]), on the main thread as before.
fn start_or_refuse(startup: Startup, on_startup_failure: Box<dyn FnOnce(String)>, cx: &mut App) {
    let started = start(startup, cx);
    let task = cx.spawn(async move |cx| {
        let opened = match started {
            Ok(opening) => opening.await,
            Err(error) => Err(error),
        };
        if let Err(error) = opened {
            tracing::error!("the window could not open: {error:#}");
            on_startup_failure(format!("{error:#}"));
            cx.update(|cx| cx.quit());
        }
    });
    cx.set_global(Opening { _task: task });
}

#[cfg(test)]
mod tests {
    use gpui::{Bounds, TestAppContext, point};

    use super::*;
    use crate::agent_startup::Overrides;
    use crate::test_support;

    /// A hard exit skips destructors, so GPUI must tell the recorder to
    /// quit even with the window and the recorder both still referenced. The
    /// kept recordings have to know as well, or closing the views would start
    /// uploads. A delivery right before Quit must finish deleting the local
    /// copy within the same quit handler.
    #[gpui::test]
    fn quit_stops_recording_before_host_cleanup(cx: &mut TestAppContext) {
        use std::cell::Cell;

        /// Records shutdown independently of Drop so a missing quit hook fails the test.
        struct Probe(Cell<bool>);

        impl voice::VoiceRecorder for Probe {
            fn devices(&self) -> Result<Vec<voice::InputDevice>, String> {
                panic!("startup must not enumerate microphones")
            }

            fn start(
                &self,
                _: Option<String>,
                _: usize,
                _: voice::Level,
                _: voice::VoiceEvents,
            ) -> Result<Box<dyn voice::Recording>, String> {
                panic!("startup must not open a microphone")
            }

            fn quit(&self) {
                assert!(!self.0.replace(true), "already stopped");
            }
        }

        let probe = Rc::new(Probe(Cell::new(false)));
        let host = Rc::new(Cell::new(false));
        let folder = tempfile::tempdir().unwrap();
        let recorder: Rc<dyn voice::VoiceRecorder> = probe.clone();
        let (_subscription, opening) = cx.update(|cx| {
            let stopped = probe.clone();
            let called = host.clone();
            let subscription = quit_handler(
                recorder.clone(),
                Box::new(move || {
                    assert!(stopped.0.get());
                    called.set(true);
                }),
                cx,
            );
            let mut startup = startup_without_host_values();
            startup.recorder = Some(recorder.clone());
            startup.voice_recordings = Some(folder.path().to_owned());
            let opening = start(startup, cx).expect("the app state installs");
            assert!(Rc::ptr_eq(&voice::recorder(cx).unwrap(), &recorder));
            (subscription, opening)
        });
        cx.foreground_executor()
            .block_test(opening)
            .expect("test window opens");
        assert!(!probe.0.get());
        assert!(!cx.update(|cx| voice::recordings::quitting(cx)));
        let id = cx.update(|cx| voice::recordings::six_seconds("a", "", cx).0);
        cx.run_until_parked();
        assert!(folder.path().join(format!("{id}.pcm")).is_file());
        assert!(folder.path().join(format!("{id}.json")).is_file());
        cx.update(|cx| {
            voice::recordings::append(id, vec![1], cx);
            voice::recordings::sending(id, "a", None, cx).unwrap();
            voice::recordings::delivered(id, cx);
        });
        // A random budget can give shutdown zero steps. Run only what a real Quit can run.
        cx.executor().set_block_on_ticks(100..=100);
        cx.quit();
        assert!(std::fs::read_dir(folder.path()).unwrap().next().is_none());
        assert!(host.get());
        assert!(cx.update(|cx| voice::recordings::quitting(cx)));
    }

    /// A saved frame that is not centered and not the default size, so a window opened at the first-launch frame can
    /// never be mistaken for it.
    fn saved() -> Bounds<gpui::Pixels> {
        Bounds {
            origin: point(px(40.), px(30.)),
            size: size(px(800.), px(600.)),
        }
    }

    /// The window opens where the host restored it, and in the state it restored: a relaunch that came back centered at
    /// the default size, or unmaximized, would lose the user's arrangement every launch. Specifies that a restored
    /// frame, windowed or maximized, keeps its bounds and its target display.
    #[gpui::test]
    fn a_restored_frame_is_where_the_main_window_opens(cx: &mut TestAppContext) {
        test_support::install(cx);
        cx.update(|cx| {
            // The premise: no agent window size, which would win over the restored frame.
            assert_eq!(crate::agent_startup::current(cx).window_size, None);
            for restored in [
                WindowBounds::Windowed(saved()),
                WindowBounds::Maximized(saved()),
            ] {
                let display = Some(gpui::DisplayId::new(2));
                let options = window_options_at(Some((restored, display)), cx);
                assert_eq!(options.display_id, display);
                assert_eq!(options.window_bounds, Some(restored));
            }
        });
    }

    /// A screenshot batch labels each capture with the window size it asked for, so a frame the machine saved from
    /// an earlier run must not replace it. Specifies that an agent run's window size wins over a restored frame, and
    /// opens centered at that size without inheriting the saved display.
    #[gpui::test]
    fn an_agent_window_size_wins_over_a_restored_frame(cx: &mut TestAppContext) {
        test_support::install(cx);
        cx.update(|cx| {
            let narrow = size(px(900.), px(700.));
            cx.set_global(Overrides {
                window_size: Some(narrow),
                ..Overrides::default()
            });
            let options = window_options_at(
                Some((
                    WindowBounds::Maximized(saved()),
                    Some(gpui::DisplayId::new(2)),
                )),
                cx,
            );
            assert_eq!(options.display_id, None);
            assert_eq!(
                options.window_bounds,
                Some(WindowBounds::Windowed(Bounds::centered(None, narrow, cx)))
            );
        });
    }

    /// A startup with every optional host value absent: no helm, no saved frame, no updater, no second launches, no
    /// player, no time zone.
    fn startup_without_host_values() -> Startup {
        Startup {
            tab_reach: Rc::new(|| focus::TabReach::EveryControl),
            helm: None,
            announcements_from_bell: false,
            licenses: String::new,
            window_frame: None,
            updater: None,
            activations: None,
            player: None,
            recorder: None,
            voice_recordings: None,
            time_zone: None,
        }
    }

    /// Run the whole startup on GPUI's test platform and wait for its window, which GPUI opens from a task, then
    /// settle. Both halves of the startup must succeed.
    fn opened(startup: Startup, cx: &mut TestAppContext) -> AnyWindowHandle {
        let opening = cx
            .update(|cx| start(startup, cx))
            .expect("the app state installs");
        let main = cx
            .foreground_executor()
            .block_test(opening)
            .expect("the main window opens");
        cx.run_until_parked();
        main
    }

    /// Why this matters: GPUI Kit names a default monospace font during its own setup by asking GPUI which fonts the
    /// machine has, and GPUI panics when the machine has none of the common ones it falls back through. A minimal Linux
    /// install can be such a machine, and Farhelm carries every font it draws with, so it has to start there.
    ///
    /// Specified: with a real text system that knows no font but the bundled ones, installing the app succeeds, and Kit
    /// is left on the app's own two fonts, also once the work Kit put off to the end of the update has run.
    #[test]
    fn a_machine_without_any_of_the_common_fonts_starts_the_app() {
        let text_system = std::sync::Arc::new(
            gpui_wgpu::CosmicTextSystem::new_without_system_fonts(assets::UI_FONT),
        );
        let mut cx =
            gpui::HeadlessAppContext::with_asset_source(text_system, std::sync::Arc::new(Assets));
        cx.update(|cx| {
            assert!(
                cx.text_system().all_font_names().is_empty(),
                "the premise: the machine has no fonts"
            );
            install(cx).expect("the app state installs");
        });
        cx.run_until_parked();
        cx.update(|cx| {
            let kit = gpui_component::Theme::global(cx);
            assert_eq!(kit.font_family, assets::UI_FONT);
            assert_eq!(kit.mono_font_family, assets::TERMINAL_FONT);
        });
    }

    /// Why this matters: GPUI Kit picks a layout direction from the system's language, and Farhelm's interface has only
    /// a left-to-right one. On an Arabic system Kit would mirror its text fields, and the arrow keys in them, inside a
    /// window that is not mirrored.
    ///
    /// Specified: whatever direction Kit would have found, installing the app sets left to right. The other direction
    /// is set first because GPUI's test platform always reports a left-to-right language, so Kit's own choice would
    /// pass here even without the override. Kit leaves a direction that is already set alone.
    #[gpui::test]
    fn the_app_lays_out_left_to_right_whatever_the_systems_language(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_base::LayoutDirection::Rtl.set_global(cx);
            install_app_state(cx).expect("the app state installs");
            assert!(!gpui_base::LayoutDirection::global(cx).is_rtl());
        });
    }

    /// Why this matters: the startup returns before its window exists, so for a moment the app runs with no window. An
    /// app that took that for "the last window closed" would quit at launch, and one that let the window appear before
    /// its close was wired to quitting would, on a Mac, keep running with no window if closed right away.
    ///
    /// Specified: when the startup call returns there is no window and nothing quits on a close; the first code to see
    /// the main window after it opened finds its close already wired. GPUI's test platform ignores a quit, so what the
    /// wiring does is `closing_the_main_window_quits_and_closing_another_does_not`'s to show.
    #[gpui::test]
    fn the_windowless_moment_of_a_startup_ends_with_the_close_wired(cx: &mut TestAppContext) {
        let opening = cx.update(|cx| {
            let opening = start(startup_without_host_values(), cx).expect("the app state installs");
            assert!(cx.windows().is_empty(), "the premise: still opening");
            assert!(!desktop::quits_when_closed(cx), "no window to follow yet");
            opening
        });
        // Not settled first: the answer arriving is the earliest anything outside the startup can use the window.
        let main = cx
            .foreground_executor()
            .block_test(opening)
            .expect("the main window opens");
        cx.update(|cx| {
            assert_eq!(cx.windows(), [main]);
            assert!(desktop::quits_when_closed(cx), "its close quits the app");
        });
    }

    /// Nothing else runs the real startup sequence end to end (`run` needs the real platform), so a startup that
    /// fails, or opens a window too many or none, would otherwise first show in a launched app. Specifies that the whole
    /// startup, with every optional host value absent (no helm, no saved frame, no updater, no second launches, no
    /// player, no time zone), succeeds on GPUI's test platform, opens exactly the main window it returns, installs no
    /// sound player, and writes times in UTC.
    #[gpui::test]
    fn the_startup_opens_only_the_main_window_without_host_values(cx: &mut TestAppContext) {
        let main = opened(startup_without_host_values(), cx);
        cx.update(|cx| {
            let open: Vec<_> = cx
                .windows()
                .iter()
                .map(|window| window.window_id())
                .collect();
            assert_eq!(open, vec![main.window_id()], "only the main window opens");
            assert!(cx.try_global::<desktop::MovedApp>().is_none());
            assert!(
                sounds::installed_player(cx).is_none(),
                "no player is installed"
            );
            assert_eq!(
                local_time::stamp(0, local_time::zone(cx)),
                "1970-01-01 00:00:00",
                "UTC without the host's zone"
            );
        });
    }

    /// A moved copy must explain the missing updater without gaining access to its feed, settings or highlights.
    /// Check the handoff before GPUI even gets a chance to open the window (R-4GQ1R).
    #[gpui::test]
    fn the_moved_app_warning_reaches_the_window_without_an_updater(cx: &mut TestAppContext) {
        let mut startup = startup_without_host_values();
        let moved = desktop::MovedApp::Installed;
        startup.updater = Some(desktop::UpdateSource::Moved(moved));
        let opening = cx.update(|cx| {
            let opening = start(startup, cx).unwrap();
            assert!(cx.windows().is_empty());
            assert_eq!(cx.try_global::<desktop::MovedApp>(), Some(&moved));
            assert!(!desktop::updates::runs(cx));
            assert!(desktop::updates::readout(cx).is_none());
            assert!(desktop::updates::automatic_updates(cx).is_none());
            assert!(desktop::updates::upgrade_notes(cx).is_none());
            opening
        });
        cx.foreground_executor().block_test(opening).unwrap();
    }

    /// A normally installed copy still gets the updater from startup. Its first readout and on-demand check
    /// must reach the window without a location warning.
    #[gpui::test]
    fn startup_keeps_the_installed_apps_readout_and_check(cx: &mut TestAppContext) {
        use desktop::updates::fake::{Feed, Seen, fake_host};
        let mut startup = startup_without_host_values();
        let seen = Rc::new(Seen::default());
        let host = fake_host(&Rc::new(Feed::default()), &seen, false);
        let first = host.first_readout.clone();
        startup.updater = Some(desktop::UpdateSource::Active(host));
        opened(startup, cx);
        cx.update(|cx| {
            assert!(cx.try_global::<desktop::MovedApp>().is_none());
            assert_eq!(desktop::updates::readout(cx), Some(first));
            assert_eq!(seen.checks.get(), 0);
            desktop::updates::check_now(cx);
            assert_eq!(seen.checks.get(), 1);
        });
    }

    /// A window that cannot open leaves the app with nowhere to show why, so the host's refusal is the user's only
    /// report: the desktop binary's refusal prints one `farhelm-desktop: ` line and exits 1, killing the helm it
    /// already started. The old native smoke test's missing-initialize leg checked the same for a web view that never
    /// initialized. Nothing else reaches this branch; `run`'s one-line call into it and the desktop binary's own
    /// handler are not run by any test (`scripts/gui-lifecycle.py` step 02 shows the same `refuse_and_exit` from the
    /// pre-window path). Specified: on a test platform whose window renderer cannot be made (a machine with no usable
    /// graphics driver), the whole startup gets past installing the app's state and fails at the window, that error
    /// reaches `on_startup_failure` once, whole, and no window is left open. The quit that follows is not seen: GPUI's
    /// test platform does nothing on quit.
    #[test]
    fn a_window_that_cannot_open_reaches_the_hosts_startup_failure_once() {
        use std::sync::Arc;
        let text_system = Arc::new(gpui_wgpu::CosmicTextSystem::new_without_system_fonts(
            assets::UI_FONT,
        ));
        let mut cx = gpui::HeadlessAppContext::with_platform(text_system, Arc::new(Assets), || {
            Err(anyhow::anyhow!("no usable renderer"))
        });
        let reported = Rc::new(std::cell::RefCell::new(Vec::new()));
        let record = reported.clone();
        cx.update(|cx| {
            let failed = Box::new(move |error: String| record.borrow_mut().push(error));
            start_or_refuse(startup_without_host_values(), failed, cx);
        });
        cx.run_until_parked();
        let reported = reported.borrow();
        assert_eq!(reported.len(), 1, "reported once: {reported:?}");
        assert!(reported[0].contains("no usable renderer"), "{reported:?}");
        cx.update(|cx| {
            assert!(
                cx.has_global::<local_state::LocalState>(),
                "the premise: the startup installed the app's state before the window failed"
            );
            assert!(cx.windows().is_empty(), "no window is left open");
        });
    }

    /// A player that plays nothing; the test below only asks which player the app holds.
    struct Silent;

    impl sounds::Player for Silent {
        fn play(&self, _: sounds::Sound, _: &'static [u8]) {}
    }

    /// The host's player is the only way the desktop app's status sounds reach the speakers, and a seam that dropped
    /// it would fail silently: the window would go on deciding sounds and playing none. Specifies that a startup with
    /// a host player leaves that same player installed once the main window is open.
    #[gpui::test]
    fn the_startup_installs_the_hosts_player(cx: &mut TestAppContext) {
        let player: Rc<dyn sounds::Player> = Rc::new(Silent);
        let startup = Startup {
            player: Some(player.clone()),
            ..startup_without_host_values()
        };
        opened(startup, cx);
        cx.update(|cx| {
            let installed = sounds::installed_player(cx).expect("a player is installed");
            assert!(Rc::ptr_eq(&installed, &player), "the host's own player");
        });
    }

    /// The host's time zone is the only way the app's times become local, and a seam that dropped it would fail
    /// silently: every time would read in UTC with no zone named, which passes for local time and is hours off.
    /// Specifies that a startup with a host zone writes times in it once the main window is open (one without writes
    /// them in UTC: `the_startup_opens_only_the_main_window_without_host_values`).
    #[gpui::test]
    fn the_startup_writes_times_in_the_hosts_time_zone(cx: &mut TestAppContext) {
        // Three hours east of UTC all year, standing in for the host's zone.
        let east = crate::local_time_tests::stand_in(Some(3 * 3_600));
        let startup = Startup {
            time_zone: Some(east),
            ..startup_without_host_values()
        };
        opened(startup, cx);
        let shown = cx.update(|cx| local_time::stamp(0, local_time::zone(cx)));
        assert_eq!(shown, "1970-01-01 03:00:00");
    }
}
