+++
summary = "GUI-wide rules for every crate under crates/gui: the clippy bans and their one-owner exceptions, the lint demo that proves them, no threads/sleeps/clocks/detached tasks, no unwrap/expect outside tests, framework-free halves."
depends = ["vendor"]
exports = ["crates/gui/farhelm-gui"]

[[owns]]
path = "scripts/check-gui-lints.py"
tag = "permanent"
reason = "enforces crates/gui/clippy.toml and holds the lint exception owners; repo tooling stays in scripts/"

[[owns]]
path = "scripts/test-check-gui-lints.py"
tag = "permanent"
reason = "tests of the GUI lint checker"

[[allowance]]
file = "INTERNALS.md"
kind = "share"
reason = "twelve one-sentence GUI-wide rules whose detail is barely longer than the summary line"
+++

# GUI crates

What a crate outside `crates/gui/` may rely on from the GUI crates as a group, and what a binary that links them must
do. The GUI-wide rules for changing them are in this module's INTERNALS; the desktop app's view of the GUI app itself is
the `crates/gui/farhelm-gui` CONTRACT.

## Summary

- R-WTHDF: Beyond R-973H7 (every binary carries the notices of the ported code it links), the desktop app embeds and
  shows the GUI crates' ported-code notices (`farhelm_gui::PORTED_CODE_NOTICES`).
- R-F7X9C: The binary must reference every crate that declares actions, so the linker cannot drop its actions; whether
  that takes a dedicated `init()` the binary calls is undecided (open question).

## Rules

### R-WTHDF: Ported-code notices travel with the GUI crates

Beyond R-973H7, which holds every binary to the notices of the code it links: two GUI crates hold ported code, each with
its notice in `crates/gui/farhelm-grid-model/LICENSE-PORTED` and `crates/gui/farhelm-input-mapping/LICENSE-PORTED`. The
GPUI app crate collects both into `farhelm_gui::PORTED_CODE_NOTICES` (`crates/gui/farhelm-gui/src/lib.rs`). The desktop
app, which links them, embeds that constant, prints it with `farhelm-desktop --licenses` and shows it in its Open-Source
Notices window (`crates/gui/farhelm-gui/src/desktop/licenses.rs`).

enforced_by: review

### R-F7X9C: The binary references every crate that declares actions

Actions register through `inventory`, and a crate whose actions the binary never references can be dropped by the
linker, so its actions vanish. The binary must therefore reference every crate that declares actions. The rule binds
both sides: the crate that declares actions and the binary that links it.

open-question: I0215.1 says "Keep an `init()` that the binary calls." Today the only crate that declares actions is
`crates/gui/farhelm-gui` (its `actions!` in `crates/gui/farhelm-gui/src/actions.rs`), which has no `init()`, and the
desktop binary reaches its actions through the bootstrap, which calls `actions::install` to bind the keymap. Is that
reference enough, or must the crate add the `init()`?

enforced_by: review
