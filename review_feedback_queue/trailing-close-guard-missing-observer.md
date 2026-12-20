# `CloseGuard`'s `Entity<bool>` has no observer, so `CloseGuard::release` never redraws the tab strip

Reviewed commit: c11950b1dafb12a9a1d6723ec385501b5d668abe

## TLDR

When a newly opened shell tab's close-button guard is released without another control redrawing the tab strip — for
example, when a keyboard open's reply arrives after you kept typing, when the tab first appears away from the pointer,
or when the pointer leaves the window — the close button stays hidden and its click-blocking overlay stays mounted until
some unrelated event triggers a redraw.

## Details

Bucket: `other` (stale hidden close button and stale click-blocking overlay until an unrelated redraw happens; no
security or data-loss impact, and ordinary pointer movement across the tab usually triggers a redraw via `TabHover`).
From the trailing review of `0acd7fe23bd78474a03fca8b0b394ad91f22c00f..274581c8466adfc168f352c382fb289a0ff925d4` (run
`4def9ebb-0c4c-435f-8dda-a0c970d9c7b8`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Unobserved `cx.new` entity in `CloseGuard` makes `cx.notify()` a no-op

Reviewer record `gui-session-pane-and-host-error/f3` (finding, log line 4); location:
`crates/gui/farhelm-gui/src/terminal/set.rs:307-313,1594`.

- Reviewed commit: `274581c8466adfc168f352c382fb289a0ff925d4` (group commit `c11950b1dafb12a9a1d6723ec385501b5d668abe`,
  `#5772`)
- Suggested bucket: `other`
- Confidence: `confirmed` (source and contract analysis)
- `proposed_drop`: none
- `possible_cover`: none

In `crates/gui/farhelm-gui/src/terminal/set.rs:1594`, each `Tab` creates
`guard: CloseGuard(cx.new(|_| self.disarm_new_tab(&id)))`. Unlike `TabHover` (`set.rs:275-280`), which uses
`window.use_keyed_state(...)` (registering the current view as an observer via `Window::observe_keyed_state` in
`vendor/gpui-pre/src/window.rs:4811`), `CloseGuard` wraps a plain `cx.new` entity that neither `TerminalSet` nor
`SessionPane` observes.

In `CloseGuard::release` (`set.rs:307-313`):

```rust
fn release(&self, cx: &mut App) {
    self.0.update(cx, |guarded, cx| {
        if std::mem::take(guarded) {
            cx.notify();
        }
    });
}
```

In GPUI (`vendor/gpui-pre/src/app.rs:3225-3249, 2322-2328`), `cx.notify()` on an entity with no
`window_invalidators_by_entity` entry and no `self.observers` entry does nothing: it marks no window dirty and schedules
no frame. Concrete cases affected:

1. After a 500/504 pointer open (`pointer_open_unresolved = true`), the user opens a tab by keyboard
   (`by_pointer = false`) while the pointer rests where the tab will appear, and keeps typing (making
   `focus::has_moved_on(&mark, cx)` true). The pushed row arrives before the HTTP reply, creating the tab disarmed with
   `TabHover` already true. When the reply arrives (`set.rs:2706-2710`), `tab.guard.clone().release(cx)` flips the bool
   and calls a no-op `cx.notify()`, and `choose_in` (`set.rs:832`) returns early because `has_moved_on` is true. Neither
   `TerminalSet` nor the window is notified, leaving the `×` hidden under the resting pointer and the click-blocking
   overlay active despite `set.rs:300-301` and `R-Z8SP5`.
2. When a disarmed tab first paints while the pointer is elsewhere, `CloseGuard::watch_exit` (`set.rs:321-325`) defers
   `self.release(cx)`. That flips the bool without redrawing, leaving the `on_any_mouse_down` overlay active until an
   unrelated redraw.
3. When `watch_exit` releases on `MouseExitEvent` or a `MouseMoveEvent` under a modal backdrop (when `TabHover` is
   already false), no redraw is scheduled.

Unit tests in `crates/gui/farhelm-gui/src/terminal/set/tests.rs` did not catch this because `Window::close_shown`
(`tests.rs:364`) unconditionally calls `test_support::redraw(self.cx)` before inspecting `:shown`/`:hidden`.

Fix: give `CloseGuard` a `WeakEntity<TerminalSet>` (or observe `tab.guard.0` from `TerminalSet`) so `release` notifies
`TerminalSet` and schedules a redraw of the tab strip.

### Provenance

Trailing code review of `0acd7fe23bd78474a03fca8b0b394ad91f22c00f..274581c8466adfc168f352c382fb289a0ff925d4` (run
`4def9ebb-0c4c-435f-8dda-a0c970d9c7b8`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `gui-session-pane-and-host-error/f3` (finding), group `gui-session-pane-and-host-error`, findings log line 4
