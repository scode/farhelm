# The GPUI app: how its parts fit, and the GPUI cookbook

Rules for changing the GPUI app crate as a whole: which child module owns which app-wide concern, the bootstrap, the
sidebar's width hold, how the GUI is tested, and the GPUI cookbook. The GUI-wide bans are `crates/gui`'s INTERNALS; a
rule about one foundation lives in that foundation's own spec files.

The cookbook rules (from R-6A4K7 on) are traps, not a map of the code. Each one cost a shipping GPUI app, the GPUI
prototype, or both. Public issues are cited by number (sheprd, zed, herdr); "REPORT.md" is the prototype's report, in a
private repository. None of it is copied code. A trap that a foundation's rule already prevents lives with that rule, in
the foundation's files.

## Summary

**How the crate's parts fit**

- R-F8C4B: Each app-wide concern has one owning child module (map in detail); features go through it.
- R-TNE41: One bootstrap installs all app-wide state (globals, channel, stores, keymap) before anything runs.
- R-PHJV3: App state is saved continuously, never left for quit.
- R-BEBA1: A foundation reads its bootstrap-installed global through `bootstrap::installed`, never GPUI's panicking
  `global`.
- R-CCZHS: State that is optional by design keeps its own lookup rather than `bootstrap::installed`.

**The sidebar's width hold**

- R-Z9VG6: While the user moves the sidebar divider, and until the helm replies to its latest width write, the sidebar
  shows the width the user set, narrowed to fit the window (R-3WZ1J), rather than the stored one.
- R-TH7YZ: Only the latest width write's reply ends the sidebar's hold; a refused write falls back to the stored width,
  and a reset forgets the hold.

**Testing the GUI**

- R-N05K3: In-process GPUI tests reorder async completions with GPUI's seeded scheduler.
- R-CFZV1: End-to-end tests drive the real app against a real helm and supervisor with fake agents, through the test
  automation bridge.

**The GPUI cookbook**

- R-6A4K7: Request redraws from event handlers and updates; GPUI drops a notify requested during prepaint.
- R-T7BJX: A test runs `run_until_parked()` outside `update_window` and renders a frame before querying.
- R-C65ZF: GPUI enables a Mac menu item only when the focused dispatch path handles its action.
- R-ZADX5: A `uniform_list` has no header or empty-state row at index 0.
- R-5BHQ2: Every virtualized list needs a definite height up its container chain.
- R-SAMRN: Element ids are `(component, domain id)` pairs, never derived from indices.
- R-VZ0AB: `text!` in an iterator gives every item the same id.
- R-Q02ZC: No work inside `open_window`'s builder closure; do it after the window exists.
- R-ARD2Y: Headless Mutter reports every window inactive, so pausing tickers and focus listeners never fire.
- R-1A872: In headless end-to-end runs focus-listener reactions do not happen; that is not a bug.
- R-9CBSD: Focus-listener reactions are tested in-process, in windows the shared harness activates.
- R-RQX27: Production code takes a test-varying dependency passed in rather than branching on `cfg(test)`; a remaining
  branch in a render path or a refused-tier foundation file must not change what is drawn or done (what is not a branch
  in detail).
- R-VE9DD: Tests whose outcome depends on text layout (wrapping, truncation, the terminal cell grid) use the real text
  system.
- R-T5EXY: GPUI's `leak-detection` feature is on for the GUI's GPUI dev-dependency.
- R-EXME2: `cx.processor` captures a strong handle, unlike `cx.listener`.
- R-R92HH: A view's input handler is a small entity of its own holding a weak reference to the view, never the view
  itself.
- R-HSMRA: Under the deterministic scheduler, tests use a fake ordered in-process channel and executor timers only.
- R-PWNQC: Animation tests advance the executor clock and deliver frames with `simulate_next_frame`.
- R-44AXK: Repeated items with text get a computed width and `flex_none()`, not `flex_1`, wherever they are.
- R-A9CWW: Flexible children that must shrink set `min_w_0` or `min_h_0`.
- R-5P4TJ: Frame times are measured on an optimized build.

## Rules

### R-F8C4B: The foundation map

Beyond R-1CA9Z (one owner per app-wide concern), the owners are these modules below this crate, and feature code reaches
each concern only through its owner:

| Concern                                                                                 | Owner                                                  |
| --------------------------------------------------------------------------------------- | ------------------------------------------------------ |
| Keyboard focus (the focus coordinator)                                                  | `crates/gui/farhelm-gui/src/focus`                     |
| Actions and keymap                                                                      | `crates/gui/farhelm-gui/src/focus`                     |
| Overlays (the layer manager)                                                            | `crates/gui/farhelm-gui/src/layers`                    |
| Notices (the notice center)                                                             | `crates/gui/farhelm-gui/src/layers`                    |
| Questions (the prompt)                                                                  | `crates/gui/farhelm-gui/src/prompt`                    |
| Pending work (the operation stores), downloads and their waiting results, and the store | `crates/gui/farhelm-gui/src/store`                     |
| Controls and theme (the component layer, over Kit)                                      | `crates/gui/farhelm-gui/src/components`                |
| Host-supplied text                                                                      | `crates/gui/farhelm-gui/src/components`                |
| Animation time (the ticker) and clock times                                             | `crates/gui/farhelm-gui/src/components`                |
| Undelivered dictated recordings                                                         | `crates/gui/farhelm-gui/src/voice`                     |
| Startup and quit (the bootstrap)                                                        | this crate (`crates/gui/farhelm-gui/src/bootstrap.rs`) |

A child that owns a concern states its rules in its own spec files; this table only says where they are. Each owner's
code currently sits where the module manifests' claims say, until the moves those claims record are done.

enforced_by: check:scripts/check-gui-lints.py, review

### R-TNE41: One bootstrap

enforced_by: review

### R-PHJV3: Nothing waits for quit

Why: GPUI gives quit handlers only 200 ms.

enforced_by: review

### R-BEBA1: Foundations read their globals through the bootstrap

A foundation reads the global the bootstrap installed for it through one bootstrap helper (`bootstrap::installed`, or
`installed_mut`), never through GPUI's panicking `global`. A missing global fails an assertion in a debug build, which
every test and agent build is; in a release build it is logged and the caller goes on without it.

Why: an omission in the bootstrap fails tests instead of quietly turning a feature off.

enforced_by: review

### R-CCZHS: Optional state looks itself up

State that is optional by design (the helm connection, which some tests never start, and the agent startup overrides)
keeps its own lookup instead of going through `bootstrap::installed`, so its absence is not reported as a bootstrap
omission.

enforced_by: review

### R-Z9VG6: The sidebar shows the width the user is moving

The sidebar (`crates/gui/farhelm-gui/src/sidebar.rs`) shows its width ahead of the store, an exception to the store's
rule that an unsaved choice applies nowhere outside its control (R-H800G; R-51HMW names the other layout values like
it). The hold covers only the width the user is moving, and only until its write's reply: during a drag, and from each
divider write until the helm replies to it.

Why: falling back to the stored width for the round trip would snap the sidebar back and resize the terminal twice, and
a second arrow press would step from the stale width.

enforced_by:
test:crates/gui/farhelm-gui/src/sidebar/tests.rs::a_drag_follows_every_move_writes_once_and_clamps_at_both_ends,
test:crates/gui/farhelm-gui/src/sidebar/tests.rs::the_arrows_step_clamp_write_each_press_and_keep_focus

### R-TH7YZ: How the sidebar's hold ends

Only the latest width write's reply ends the hold, so an earlier reply cannot pull the sidebar back. A refused write
falls back to the stored width, and a reset forgets the hold.

enforced_by: test:crates/gui/farhelm-gui/src/sidebar/tests.rs::the_arrows_step_clamp_write_each_press_and_keep_focus,
test:crates/gui/farhelm-gui/src/sidebar/tests.rs::a_refused_write_shows_what_the_helm_stores, review

### R-N05K3: Seeded scheduling in-process

enforced_by: review

### R-CFZV1: End-to-end through the bridge

enforced_by: review

### R-6A4K7: A notify during prepaint is dropped

enforced_by: review

### R-T7BJX: Effects flush after the outermost update

Effects flush only after the outermost update returns: emits and notifies queue until then. So a test calls
`run_until_parked()` outside `update_window` and renders a frame before querying.

enforced_by: review

### R-C65ZF: Mac menu items follow the focused dispatch path

GPUI enables a Mac menu item only when the focused dispatch path handles its action, so an action handled only somewhere
focus is not leaves its menu item disabled.

enforced_by: review

### R-ZADX5: uniform_list measures item 0

`uniform_list` measures only item 0, so it has no header or empty-state row at index 0.

enforced_by: review

### R-5BHQ2: A list with no height draws nothing

A list with no definite height draws nothing and logs nothing (herdr#930). Every virtualized list needs a definite
height up its container chain.

enforced_by: review

### R-SAMRN: Ids name the thing, not the position

Element ids are `(component, domain id)` pairs. Ids from indices go wrong: the same id with a different state type
panics, and an index id follows the position, not the thing.

enforced_by: review

### R-VZ0AB: text! in an iterator repeats its id

`text!` in an iterator gives every item the same id, because the id comes from the call site. Duplicate ids panic only
in a debug build while assistive technology is active, so ordinary runs never show the mistake.

enforced_by: review

### R-Q02ZC: Nothing inside open_window's builder

Do the work after the window exists, not inside `open_window`'s builder closure: a task spawned there updates its model
without scheduling a frame, and a resize there doubles every `px()`.

enforced_by: review

### R-ARD2Y: Headless Mutter never activates a window

Headless Mutter reports the window inactive forever: `Window::is_window_active()` stays false even after Mutter focuses
the window. So in headless end-to-end runs a ticker that pauses while inactive never ticks, and no focus or blur
listener fires: `Window::draw` (`vendor/gpui/src/window.rs`) hands every listener registered through `Context`'s
`on_focus`, `on_blur`, `on_focus_in` or `on_focus_out`, or `Window`'s `on_focus_in` or `on_focus_out`, a
`WindowFocusEvent` whose previous and current focus paths it empties for a frame drawn while the window was inactive, so
each listener sees nothing focused before or after. Focus itself still moves: `FocusHandle::is_focused`,
`Window::focused` and `on_focus_lost` (which `draw` runs from the unemptied paths) behave as in an active window. The
ticker's override for this is the components module's.

enforced_by: review

### R-1A872: No override for focus listeners

Focus listeners have no override like the ticker's: the flag `draw` reads is GPUI's own, private, and set only from the
platform window (its state when the window opens, then its activation callback). So in a headless run a launcher field's
list does not open when the field takes focus, lists and popovers that close when focus leaves them do not close that
way, and a tooltip shown for keyboard focus does not end when focus moves on. That is the trap, not a bug.

Accepted gap: pinning the flag would take a vendored GPUI patch.

enforced_by: review

### R-9CBSD: Focus reactions are tested in-process

Check focus-listener reactions in in-process tests, whose shared harness activates every window it opens
(`activate_and_check` in `crates/gui/farhelm-gui/src/test_support.rs`). GPUI's test platform opens windows inactive, so
a test that opens its own window without the harness meets the same trap.

enforced_by: review

### R-RQX27: No cfg(test) branches in production code

Pass the dependency in, so the production path reads it the same way in every build and a test hands it a different one:
the ticker reads "active" through `ticker::set_active_override`, and the connection opens terminals through the source
`Connection::serve_terminals` installs.

Not branches: a test-only setter for such a value, and a test-only accessor or entry point that adds nothing to a
production path (`layers::top_is_above_approval_region`, `layers::show_tooltip_at`).

Where a branch is still needed, two places limit it to reading. In a render path it must not change what is drawn or
done, or the frame a test checks differs from the one the app draws. In a refused-tier foundation file
(`docs/gpui/foundation-ownership.md`) it must not change what is drawn or done either, or it changes, under test, a rule
every area's tests build on. Recording into state that only test builds have counts as reading and is allowed anywhere:
the render counter's `record`, which views call first thing in `render`, is one such recording and needs no exception.

Why: Past a `cfg(test)` branch a test exercises code the app never runs, so its pass says nothing about the code the
branch skips.

enforced_by: review

### R-VE9DD: The test text system is fake

The test context's text system is fake: every character advances 0.6 em (1.2 em outside the BMP), there is one font, no
fallback and no wide CJK. Tests whose outcome depends on layout (wrapping, truncation, the terminal cell grid) use the
real text system (`HeadlessAppContext` with a real text system).

enforced_by: review

### R-T5EXY: Leak checks need leak-detection

`assert_no_new_leaks` is a no-op unless GPUI is built with `leak-detection`, and `test-support` does not turn it on, so
the GUI's GPUI dev-dependency enables it (`crates/gui/farhelm-gui/Cargo.toml`).

enforced_by: review

### R-EXME2: processor holds a strong handle

enforced_by: review

### R-R92HH: An input handler holds only a weak reference to its view

GPUI keeps a frame's input handler past that frame, and with it a strong handle to whatever implements it. A view that
is its own `ElementInputHandler` outlives its retirement, focus handle included, so focus stays on an element nobody
draws and the focus coordinator's recovery never runs. The handler is therefore a small entity of its own holding a weak
reference to the view. This applies to any view implementing an input handler, not only the terminal's.

Why: GPUI keeps a frame's input handler, and a strong handle to its implementor, past that frame.

enforced_by: review

### R-HSMRA: Nothing parks under the deterministic scheduler

Parking is forbidden under GPUI's deterministic scheduler: waiting on anything woken outside GPUI's dispatcher (a real
socket, tokio, an OS thread) panics, and timers jump to their deadline. Tests use a fake, ordered, in-process channel
and executor timers only.

enforced_by: review

### R-PWNQC: Animation tests drive the executor clock

GPUI's animations read the executor's clock, so a test advances it and delivers frames with `simulate_next_frame`, which
is how the entrance's tests see each frame it asks for.

enforced_by:
test:crates/gui/farhelm-gui/src/components/tests/transition.rs::an_entrance_fades_in_on_the_old_curve_and_ends_at_the_elements_own_opacity

### R-44AXK: Layout costs show only at scale

Beyond R-MH2DV, which covers the command dialogs' long option lists, the rule holds for every repeated item with text:
`flex_1` on such an item makes layout shape the label on every sizing probe, so give it a computed width and
`flex_none()`.

enforced_by: review

### R-A9CWW: Shrinking needs a zero minimum

enforced_by: review

### R-5P4TJ: Measure speed on optimized builds

Debug builds are not representative for speed. Measure frame times on an optimized build.

enforced_by: review
