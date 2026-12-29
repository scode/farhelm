//! The desktop integration: what the app does with its host platform beyond drawing its window. That is the menu bar
//! and its shortcuts, quitting when the main window closes, the main window's saved frame, its title band and window
//! decorations, the open-source notices the app menu opens, the updater, and bringing the window forward when the app
//! starts on a Mac and when it is launched again.
//!
//! NOTE: This is area code, not a foundation (`docs/gpui/foundation-ownership.md`, "What is not a foundation"). It
//! belongs to the desktop-integration area, which builds it here and under `desktop/`. It started as the stub the
//! bootstrap's seams were cut against. The menu bar (`menu`), quitting on close, the notices window (`licenses`), the
//! updater's window side (`updates`), a second launch bringing the window forward, the main window's frame, the macOS
//! title band (`title_band`) and the Linux window's own title bar where the compositor draws none (`linux_title_bar`)
//! are built.
//!
//! The bootstrap's contract with this module is the signatures of the functions below, the names of [`FrameHost`],
//! [`FrameFollow`], [`UpdateSource`] and [`Activations`], and the four window options [`dress_window`] may set (and the
//! minimum size it may grow, never shrink, which the migration's coordinator added on 2026-11-14), nothing more: it
//! passes a `FrameHost`, an `UpdateSource` and an `Activations` through whole and never reads a field of any of these
//! types, so the area reshapes every type here (the frame host's fields, the follower's contents, the frame value types
//! the host sees, what the updater and the activation source hold) without touching `bootstrap.rs`. Only a changed
//! signature, or a window option beyond those four, is a bootstrap change.
//!
//! The bootstrap calls into this module at fixed points, and each point is fixed for a reason the area cannot change
//! from here:
//!
//! - [`install_menus`] runs last in the bootstrap's install, after every key binding exists, because GPUI's
//!   `set_menus` reads the shortcuts it shows once, when it runs (R-S2A5M).
//! - [`keep_licenses`] runs before the window opens, so the notices window can never be asked for text it lacks.
//! - [`keep_updater`] runs right after it, also before the window opens, so the first frame already has the
//!   updater or the warning for a moved copy.
//! - [`restore_frame`] runs before the window opens and its answer goes into the window's options, so the window's
//!   first frame is already at its saved place (an agent run's `--window-size` still wins over it).
//! - [`dress_window`] fills in the window's options before it opens, so the title band and decorations are chosen at
//!   open time, which is the only time GPUI takes them.
//! - [`quit_when_closed`], [`follow_frame`] and [`follow_activations`] run once the main window exists, because
//!   all three need its handle. Bringing the window forward at startup on a Mac happens in `follow_activations`,
//!   the call that already brings it forward on a second launch, so the bootstrap gained no call of its own.
//!
//! Nothing in the bootstrap interprets what passes through these calls: the host's frame callbacks reach this module
//! as they are, and the conversion between the host's frames and GPUI's window bounds lives here.

use std::future::Future;
use std::pin::Pin;
use std::time::Duration;

use gpui::{
    AnyWindowHandle, App, AppContext as _, Bounds, Context, Global, Pixels, Size, Subscription,
    Task, Window, WindowBounds, WindowOptions, point, px, size,
};

use crate::ticker;

pub(crate) mod licenses;
pub(crate) mod linux_title_bar;
pub(crate) mod menu;
mod quit;
#[cfg(test)]
mod tests;
pub(crate) mod title_band;
pub mod updates;

// ---- The menu bar and quitting -------------------------------------------------------------------------------------

/// Register the menu items' app-level handlers and, on macOS, set the menu bar (`menu`: the old app's app menu and
/// Edit menu, with no Close Window).
///
/// The menu's actions and their chords are declared in `actions.rs` like every other key and are never bound here:
/// the actions and keymap foundation is the one place Farhelm binds keys. The bootstrap calls this after every binding
/// is in place, so the menu shows them; a binding added after it would never show in a Mac menu.
pub fn install_menus(cx: &mut App) {
    menu::install(cx, cfg!(target_os = "macos"));
}

/// What keeps the main window's close wired to quitting: dropping the subscription would silently undo it, so the app
/// holds it as a global for its whole life.
struct QuitWhenClosed {
    main: AnyWindowHandle,
    question: Option<crate::layers::LayerId>,
    quit: std::rc::Rc<dyn Fn(&mut App)>,
    _closed: Subscription,
}

impl Global for QuitWhenClosed {}

/// Quit the app when `main` closes, on every platform, so the host's quit handler runs as it does for any other quit
/// (R-W8J6F). Closing the Open-Source Notices window leaves the app running.
///
/// Needed on both platforms, for different reasons: on macOS GPUI keeps an app running after its last window closes,
/// and on Linux it quits only once every window has, so an open notices window would keep it running.
pub fn quit_when_closed(main: AnyWindowHandle, cx: &mut App) {
    when_closed(main, |cx| cx.quit(), cx);
    let _ = main.update(cx, |_, window, cx| {
        window.on_window_should_close(cx, quit::should_close);
    });
}

/// Whether the main window's close quits the app yet, for the bootstrap's startup test.
#[cfg(test)]
pub(crate) fn quits_when_closed(cx: &App) -> bool {
    cx.has_global::<QuitWhenClosed>()
}

/// Run `quit` when `main` closes, and only then: [`quit_when_closed`] with the quit passed in, because GPUI's test
/// platform ignores a quit, so a test needs its own to see whether one was asked for.
fn when_closed(main: AnyWindowHandle, quit: impl Fn(&mut App) + 'static, cx: &mut App) {
    let closed = cx.on_window_closed(move |cx, closed| {
        if closed == main.window_id() {
            // The window's views are released before the quit handlers run.
            crate::voice::recordings::quit(cx);
            quit::finish(cx);
        }
    });
    cx.set_global(QuitWhenClosed {
        main,
        question: None,
        quit: std::rc::Rc::new(quit),
        _closed: closed,
    });
}

// ---- Open-source notices --------------------------------------------------------------------------------------------

/// Keep the host's source of the license notices (`Host::licenses`), for the "Open-Source Notices" window the app menu
/// opens (`licenses`; the menu module handles the item's action). It is a function rather than the text because the
/// text is close to a megabyte and is needed only while that window is open: it is called when the window opens, and
/// its answer goes with the window. The bootstrap calls this once, before the main window opens.
pub fn keep_licenses(licenses: fn() -> String, cx: &mut App) {
    licenses::keep(licenses, cx);
}

// ---- The updater ----------------------------------------------------------------------------------------------------

pub use updates::{MovedApp, UpdateSource, UpdaterHost};

/// Keep the host's decision once, before the window opens. A moved copy gets only the facts needed for its
/// warning (R-K1TMQ in `crates/farhelm-desktop/src/updater/CONTRACT.md`). The version stays plain.
pub fn keep_updater(updater: Option<UpdateSource>, cx: &mut App) {
    match updater {
        Some(UpdateSource::Active(host)) => updates::keep(Some(host), cx),
        Some(UpdateSource::Moved(moved)) => cx.set_global(moved),
        None => {}
    }
}

// ---- Bringing the window forward: at startup on a Mac, and on a second launch ---------------------------------------

/// The next second launch the host reports: resolves with `Some(token)`, the launch's activation token (itself `None`
/// when its launcher gave none), or with `None` once the host stops listening, after which it is not called again.
/// Called again only once the previous call's future has resolved.
pub type NextActivation = Box<dyn FnMut() -> Pin<Box<dyn Future<Output = Option<Option<String>>>>>>;

/// How the host reports that the app was launched again while it runs (`Host::activations`), so the running app can
/// bring its main window forward. Only the Linux app listens; the Mac's Launch Services brings an installed app forward
/// by itself, so a Mac host passes none. The bootstrap passes it through whole.
pub struct Activations {
    /// The feed of second launches.
    pub next: NextActivation,
}

/// Bring `main` forward once now on a Mac, and whenever the host reports a second launch (`None` when it reports none).
/// The bootstrap calls this once the main window is open, after [`follow_frame`], because bringing the window forward
/// needs its handle.
///
/// The token matters on Wayland, where a compositor moves focus to a window only with a valid activation token from the
/// launch that asked; without one the window is activated the ordinary way, which a compositor may turn into a mere
/// request for attention.
pub fn follow_activations(main: AnyWindowHandle, activations: Option<Activations>, cx: &mut App) {
    follow_activations_with(main, activations, ACTIVATE_AT_STARTUP, activate, cx);
}

/// Whether the app asks to be the active app, with its main window in front, as soon as that window is open: on a Mac
/// only.
///
/// macOS activates an app opened through Launch Services (the installed app from the Dock or Finder), but not a
/// program started any other way, such as a devbuild's bare binary run from a terminal, and GPUI never asks on the
/// app's behalf. Without this the window opened behind whatever app was in front, and the user had to click the Dock
/// icon to see it. The old app asked the same way, once its window was visible
/// (`use_framework_foreground_on_launch` in `crates/farhelm-ui/src/desktop.rs` at the reference commit). Since macOS
/// 14 the request is cooperative, so the system may still decline it.
///
/// Linux is left alone: the compositor decides where a new window goes and whether it gets focus, and a request made
/// without the launch's activation token could at most ask for attention.
const ACTIVATE_AT_STARTUP: bool = cfg!(target_os = "macos");

/// Activate `window` for one second launch: with its token when it brought one.
fn activate(window: &mut Window, token: Option<String>) {
    match token {
        Some(token) => window.activate_window_with_token(token),
        None => window.activate_window(),
    }
}

/// [`follow_activations`] with the platform's choice and the activation passed in, so a test sees both platforms'
/// startup and which token reached the window. Follows the feed for the app's life and stops once the main window is
/// gone.
fn follow_activations_with(
    main: AnyWindowHandle,
    activations: Option<Activations>,
    at_startup: bool,
    activate: impl Fn(&mut Window, Option<String>) + 'static,
    cx: &mut App,
) {
    if at_startup {
        tracing::info!("asking to bring the app and its window forward at startup");
        cx.activate(true);
        // The window was opened a moment ago by the same caller, so it is still there; were it gone, there would be
        // nothing to bring forward and the feed below would end on its first launch anyway.
        let _ = main.update(cx, |_, window, _| activate(window, None));
    }
    let Some(Activations { mut next }) = activations else {
        return;
    };
    let following = cx.spawn(async move |cx| {
        while let Some(token) = next().await {
            // Logged so a run can tell that a second launch reached the app even where the window cannot show it
            // (headless compositors report every window inactive).
            tracing::info!(
                token = token.is_some(),
                "a second launch asked to bring the window forward"
            );
            cx.update(|cx| cx.activate(true));
            if main
                .update(cx, |_, window, _| activate(window, token))
                .is_err()
            {
                break;
            }
        }
    });
    cx.set_global(FollowingActivations {
        _following: following,
    });
}

/// What keeps the window following second launches: dropping the task would stop it, so the app holds it as a global
/// for its whole life.
struct FollowingActivations {
    _following: Task<()>,
}

impl Global for FollowingActivations {}

// ---- The main window's frame ----------------------------------------------------------------------------------------
//
// The desktop keeper owns the placement rules (R-PQG7D, R-19MF7). This side translates between
// the stable display identity in a saved frame and the display ID GPUI needs now.

/// A rectangle in GPUI's logical pixels: a window's frame (its origin and content size, [`observed`]) or a display's
/// bounds, in the coordinates GPUI places windows in (on macOS, relative to the window's display, R-19MF7).
///
/// Logical, not physical: before a window exists GPUI reports displays in logical pixels only
/// (`PlatformDisplay::bounds` and its siblings) and gives no scale factor, and a window's scale factor applies to one
/// display only, so a frame saved in physical pixels could not be converted back before the window opens, nor across
/// displays with different scales. Rounded to whole pixels, which is all a saved frame needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrameRect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

impl FrameRect {
    /// `bounds`, rounded to whole pixels (a negative size, which no window or display has, reads as zero).
    fn of(bounds: Bounds<Pixels>) -> Self {
        let whole = |value: Pixels| f32::from(value).round();
        FrameRect {
            x: whole(bounds.origin.x) as i32,
            y: whole(bounds.origin.y) as i32,
            width: whole(bounds.size.width).max(0.) as u32,
            height: whole(bounds.size.height).max(0.) as u32,
        }
    }

    /// The same rectangle as GPUI bounds.
    fn bounds(self) -> Bounds<Pixels> {
        Bounds {
            origin: point(px(self.x as f32), px(self.y as f32)),
            size: size(px(self.width as f32), px(self.height as f32)),
        }
    }
}

/// Full display bounds and the stable identity where the platform supplies one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DisplayFrame {
    pub id: Option<String>,
    pub bounds: FrameRect,
}

/// What the host needs to know to place or remember the window, as plain values so no GPUI type crosses into the
/// host.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FrameFacts {
    /// Primary first on macOS, largest first on Wayland.
    pub displays: Vec<DisplayFrame>,
    /// The size the window opens at when the host restores nothing.
    pub default_size: (u32, u32),
    /// A Mac window's coordinates need an identifiable screen. Before opening,
    /// the host can choose the saved screen itself.
    pub positions_trusted: bool,
}

/// Where the host wants the window to open: its frame (origin and content size, as [`Observed`] reports it), and
/// whether it starts maximized (with `frame` the frame it restores to).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Placement {
    /// A stable UUID to resolve for this launch, or None to let GPUI choose.
    pub display: Option<String>,
    pub frame: FrameRect,
    pub maximized: bool,
}

/// One observation of the main window, raw: the host decides what to remember of it (a maximized or fullscreen frame
/// must not replace the last ordinary one).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Observed {
    /// Without a stable ID the window cannot supply a trustworthy origin.
    pub display: Option<String>,
    /// The window's frame while it is neither maximized nor fullscreen: its origin and its content size, which is what
    /// it opens at again ([`observed`]). Not meaningful while it is maximized or fullscreen; the host keeps its last
    /// ordinary frame then.
    pub frame: FrameRect,
    pub maximized: bool,
    pub fullscreen: bool,
}

/// Called once, before the window opens, with the facts of the moment; answers where to open, or `None` for the
/// default frame centered on the primary display.
pub type RestoreFrame = Box<dyn FnOnce(FrameFacts) -> Option<Placement>>;

/// Called on the main thread whenever the main window's frame, maximized or fullscreen state changes, on every pixel of
/// a drag. It must return quickly, and should only remember: [`Settled`] says when to save.
pub type ObserveFrame = Box<dyn FnMut(FrameFacts, Observed)>;

/// Called on the main thread once the main window has stopped changing for [`SETTLE`]: the moment to save what the
/// observer was last told.
pub type Settled = Box<dyn FnMut()>;

/// How long the main window must stay unchanged before the host hears that it settled: long enough that a drag or a
/// resize in progress (whose reports come many times a second) is one change, short enough that a crash soon after
/// loses little.
pub const SETTLE: Duration = Duration::from_secs(1);

/// The host's half of the window frame (`Host::window_frame`): how a launch reads the saved frame, and how the host
/// hears about every change to it. A host with nowhere to save a frame (tests, any host without a state directory)
/// passes none, and the window opens at the default frame every time. The bootstrap passes it through whole.
pub struct FrameHost {
    pub restore: RestoreFrame,
    pub observe: ObserveFrame,
    pub settled: Settled,
}

/// What [`restore_frame`] hands on to [`follow_frame`] across the window's opening: opaque to the bootstrap, which
/// only carries it from one call to the other.
pub struct FrameFollow {
    observe: Option<(ObserveFrame, Settled)>,
}

/// GPUI uses a process-local ID to open a window. The host only sees the stable ID.
type Screen = (gpui::DisplayId, DisplayFrame);

/// Read the window display separately from the list. GPUI can have a window
/// without a current display while macOS rearranges the screens.
fn facts(window: Option<&Observed>, mac: bool, cx: &App) -> (FrameFacts, Vec<Screen>) {
    let describe = |display: std::rc::Rc<dyn gpui::PlatformDisplay>| {
        (
            display.id(),
            DisplayFrame {
                id: if mac {
                    display.uuid().ok().map(|u| u.to_string())
                } else {
                    None
                },
                bounds: FrameRect::of(display.bounds()),
            },
        )
    };
    let primary = if mac {
        cx.primary_display().map(describe)
    } else {
        None
    };
    facts_from_displays(
        cx.displays().into_iter().map(describe).collect(),
        primary,
        window,
        mac,
    )
}

/// The primary screen can be absent from the enumeration. Only macOS uses
/// display-relative positions. Wayland leaves placement to the compositor.
fn facts_from_displays(
    mut screens: Vec<Screen>,
    primary: Option<Screen>,
    window: Option<&Observed>,
    mac: bool,
) -> (FrameFacts, Vec<Screen>) {
    if mac {
        if let Some(primary) = primary {
            screens.retain(|(id, _)| *id != primary.0);
            screens.insert(0, primary);
        }
    } else {
        screens.sort_by_key(|(_, d)| {
            std::cmp::Reverse(u64::from(d.bounds.width) * u64::from(d.bounds.height))
        });
    }
    let positions_trusted = mac && window.is_none_or(|w| w.display.is_some());
    let displays = screens.iter().map(|(_, d)| d.clone()).collect();
    let default = FrameRect::of(Bounds {
        origin: point(px(0.), px(0.)),
        size: crate::bootstrap::DEFAULT_WINDOW_SIZE,
    });
    (
        FrameFacts {
            displays,
            default_size: (default.width, default.height),
            positions_trusted,
        },
        screens,
    )
}

/// What the main window reports about its frame now. The frame is the window's origin with its content size: the
/// content size is what a window opens at (on macOS GPUI opens a window by its content rectangle, so saving the outer
/// size would grow the window by its title bar on every launch until the title band makes the two equal; on Wayland
/// they are the same). While the window is maximized or fullscreen the host keeps the ordinary frame it had before, so
/// the frame reported then is not used.
fn observed(window: &Window, mac: bool, cx: &App) -> Observed {
    let frame = Bounds {
        origin: window.bounds().origin,
        size: window.viewport_size(),
    };
    Observed {
        display: if mac {
            window
                .display(cx)
                .and_then(|display| display.uuid().ok())
                .map(|id| id.to_string())
        } else {
            None
        },
        frame: FrameRect::of(frame),
        maximized: maximized(window, cx),
        fullscreen: window.is_fullscreen(),
    }
}

/// How far a macOS window's size may be from its display's visible area and still count as zoomed ([`maximized`]).
const ZOOM_SLACK: Pixels = px(2.);

/// Whether the window is maximized (zoomed, on macOS).
///
/// On macOS GPUI compares the window's size with the display's visible area exactly. A launch that restored a zoomed
/// window came out a point short in a native check on 2026-11-14 (1024 by 681 points on a 1024 by 682 visible area).
/// The next save forgot it was maximized. Within [`ZOOM_SLACK`] of the visible area counts as zoomed here. A window the
/// user sizes by hand to fill the display within a point or two is remembered as zoomed, which reopens it the same
/// size. Elsewhere GPUI's own answer stands.
fn maximized(window: &Window, cx: &App) -> bool {
    let gpui_says = window.is_maximized();
    if gpui_says || !cfg!(target_os = "macos") {
        return gpui_says;
    }
    window
        .display(cx)
        .is_some_and(|display| fills(window.bounds().size, display.visible_bounds().size))
}

/// Whether a window of `size` fills a display's visible area of `area`, within [`ZOOM_SLACK`] each way ([`maximized`]).
pub(crate) fn fills(size: Size<Pixels>, area: Size<Pixels>) -> bool {
    let near = |a: Pixels, b: Pixels| (f32::from(a) - f32::from(b)).abs() <= f32::from(ZOOM_SLACK);
    near(size.width, area.width) && near(size.height, area.height)
}

/// The GPUI bounds a host's placement opens the window at.
fn bounds_of(placement: Placement) -> WindowBounds {
    let bounds = placement.frame.bounds();
    if placement.maximized {
        WindowBounds::Maximized(bounds)
    } else {
        WindowBounds::Windowed(bounds)
    }
}

/// Ask the host where the main window opens: the bounds and display GPUI opens it on, or `None` for the default frame, and the
/// follower [`follow_frame`] takes once the window exists. The bootstrap calls this once, before the window opens,
/// with the host's frame as it came.
pub fn restore_frame(
    frame: Option<FrameHost>,
    cx: &mut App,
) -> (Option<(WindowBounds, Option<gpui::DisplayId>)>, FrameFollow) {
    restore_frame_with(frame, cfg!(target_os = "macos"), cx)
}

/// Resolve the host's UUID against the exact snapshot it used to choose a frame.
fn restore_frame_with(
    frame: Option<FrameHost>,
    mac: bool,
    cx: &mut App,
) -> (Option<(WindowBounds, Option<gpui::DisplayId>)>, FrameFollow) {
    let Some(FrameHost {
        restore,
        observe,
        settled,
    }) = frame
    else {
        return (None, FrameFollow { observe: None });
    };
    let (facts, screens) = facts(None, mac, cx);
    let placement = restore(facts).map(|placement| {
        let display = placement.display.as_ref().and_then(|uuid| {
            screens
                .iter()
                .find(|(_, d)| d.id.as_ref() == Some(uuid))
                .map(|(id, _)| *id)
        });
        (bounds_of(placement), display)
    });
    (
        placement,
        FrameFollow {
            observe: Some((observe, settled)),
        },
    )
}

/// The entity that holds the host's callbacks and its bounds and display subscriptions. GPUI hands bounds
/// changes only to an entity's observer, so the follower is one, kept alive by [`Following`] for the app's life.
struct Follower {
    observe: ObserveFrame,
    settled: Settled,
    /// The settled call, waiting; every change moves it later, and dropping it cancels it.
    settling: Option<ticker::Deadline>,
    _bounds: Option<Subscription>,
    _display: Option<Subscription>,
}

impl Follower {
    /// Use one observation for both position trust and the saved display.
    fn observe_now(&mut self, window: &Window, cx: &App) {
        let seen = observed(window, cfg!(target_os = "macos"), cx);
        (self.observe)(facts(Some(&seen), cfg!(target_os = "macos"), cx).0, seen);
    }

    /// Report what `window` is now, and tell the host it settled once it has stayed so for [`SETTLE`].
    fn report(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.observe_now(window, cx);
        let handle = window.window_handle();
        let follower = cx.weak_entity();
        self.settling = Some(ticker::after(SETTLE, cx, move |cx| {
            let _ = handle.update(cx, |_, window, cx| {
                let _ = follower.update(cx, |follower, cx| follower.settle(window, cx));
            });
        }));
    }

    /// The window has stayed unchanged for [`SETTLE`]: report what it is now, read afresh rather than taken from its
    /// last change, then tell the host. Defensive: a window's maximized or fullscreen state is not guaranteed to come
    /// with a bounds change, and the frame saved should be the window's state when it settled, whatever event last
    /// reported it.
    fn settle(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.observe_now(window, cx);
        (self.settled)();
    }
}

/// Keeps the main window's follower alive: dropping it would silently stop the host from hearing about the frame.
struct Following {
    _follower: gpui::Entity<Follower>,
}

impl Global for Following {}

/// Report every change to `main`'s frame to the host, for as long as the window exists: GPUI calls its bounds
/// observers on every move and resize, and display observers once the screen identity catches up. The window's state at the moment it is followed is reported too, so the host starts from the frame
/// the window really opened at.
///
/// Once the window has stopped changing for [`SETTLE`], the host hears that it settled, once (a later change starts the
/// wait again): the desktop app saves the frame then, so a drag is written once, when it ends.
pub fn follow_frame(main: AnyWindowHandle, follow: FrameFollow, cx: &mut App) {
    let Some((observe, settled)) = follow.observe else {
        return;
    };
    let follower = cx.new(|_| Follower {
        observe,
        settled,
        settling: None,
        _bounds: None,
        _display: None,
    });
    let followed = main.update(cx, |_, window, cx| {
        follower.update(cx, |follower, cx| {
            follower._bounds =
                Some(cx.observe_window_bounds(window, |follower, window, cx| {
                    follower.report(window, cx)
                }));
            // GPUI refreshes the cached display ID after the bounds callback. Replace
            // that report before a quit can flush new coordinates with the old UUID.
            follower._display = Some(cx.observe_window_display(window, |follower, window, cx| {
                follower.report(window, cx)
            }));
            follower.report(window, cx);
        })
    });
    if followed.is_err() {
        tracing::warn!("the main window was gone before its frame could be followed");
        return;
    }
    cx.set_global(Following {
        _follower: follower,
    });
}

// ---- The title band and decorations ---------------------------------------------------------------------------------

/// Set how the main window's frame is drawn, in the options the bootstrap built for it. On macOS, the title band (a
/// transparent title bar, the traffic lights moved into the band, and the app owning the drag), so the sidebar's app
/// bar and the session's top row reach the window's top edge and become its title bar (`title_band`). On Linux, a
/// request for the compositor's title bar, and a minimum grown by the frame GPUI Kit draws and the bar the window draws
/// where the compositor declines (`linux_title_bar`), so the 720 by 560 minimum holds for the app's content (R-A373P).
///
/// This may set only `titlebar`'s `appears_transparent` and `traffic_light_position`, `app_owns_titlebar_drag` and
/// `window_decorations`, and may grow `window_min_size` but never shrink it. The rest of the options (the title, the
/// bounds, the app id, the frame intervals) are the bootstrap's and stay as it set them.
///
/// NOTE: A transparent title bar with app-owned dragging leaves the window without any drag area but the band's rows
/// (`title_band::row`), so these values and the band change together.
pub fn dress_window(options: &mut WindowOptions, _cx: &App) {
    if cfg!(target_os = "linux") {
        // Ask for the compositor's title bar (GPUI's default, made explicit); where the compositor declines, the
        // window draws its own (`linux_title_bar`), and the minimum grows so the app's content keeps it.
        options.window_decorations = Some(gpui::WindowDecorations::Server);
        if let Some(minimum) = options.window_min_size.as_mut() {
            *minimum = *minimum + linux_title_bar::minimum_allowance();
        }
    }
    if !title_band::ON {
        return;
    }
    if let Some(titlebar) = options.titlebar.as_mut() {
        titlebar.appears_transparent = true;
        titlebar.traffic_light_position = Some(title_band::TRAFFIC_LIGHTS);
    }
    options.app_owns_titlebar_drag = true;
}
