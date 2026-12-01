# GUI crates: GUI-wide rules

Rules every crate under `crates/gui/` follows: how app-wide concerns are owned, the bans that hold the owners in place,
and the testing constraint behind them. The GPUI app's own rules, its foundation map and the GPUI traps are in
`crates/gui/farhelm-gui`'s INTERNALS; which crate may depend on which is the `crates` module's.

## Summary

**Ownership and testing**

- R-1CA9Z: Each app-wide GUI concern has one owner and one enforced mechanism; going around it fails a lint, a type
  check or a test.
- R-T2TN6: Agents must be able to verify GUI behavior without a human; testing is a first-class requirement.

**Crate layout**

- R-Z4SXM: Every GUI crate lives under `crates/gui/`, the framework-free ones included, so every GUI ban covers it.
- R-Q6PFX: The framework-free GUI crates have no GPUI dependency and are tested without a window.

**What GUI code may not do**

- R-4K6V3: Feature code never detaches a task.
- R-8MRC4: GUI crates spawn no threads or other runtimes' tasks, never sleep and never read the system clock.
- R-S6WTM: The runtime network I/O needs lives in the helm client crate, outside `crates/gui/`.
- R-MMSW3: The helm client is the GUI's only exemption from the thread and runtime bans.
- R-G645K: No `unwrap` or `expect` in GUI code that platform callbacks can reach.

**How the bans are kept**

- R-WRGZB: The GUI bans are clippy entries, each with a reason, in `crates/gui/clippy.toml`, which covers only the GUI
  crates.
- R-6ZC3N: Each owner holds one `#[allow]` (or `#[expect]`) for the banned call it owns; no other code switches a ban
  off.
- R-7S9W2: Every GUI ban has a committed violation that proves it still fires.

## Rules

### R-1CA9Z: One owner per app-wide concern

The GUI rulebook works the way the product's keyboard focus rules do: each app-wide concern (focus, overlays, questions,
work that finishes later, notices, animation time, and the rest the farhelm-gui foundation map lists) has one owner, a
rule, and a mechanism that enforces it. Build each mechanism once, route every feature through it, and make going around
it fail a lint, a type check or a test rather than depend on a reviewer's attention.

Why: an audit of the previous GUI's fix history found most bugs were a rule one path followed and a sibling path missed
(spec-lore history); and GPUI redraws a window only when an entity it read while drawing notifies, so a copied value or
an unnotified change goes stale silently.

enforced_by: check:scripts/check-gui-lints.py, review

### R-T2TN6: Agents verify the GUI without a human

The testing story is a first-class requirement, not an afterthought: agents verifying GUI behavior without a human is a
standing project constraint. The in-process and end-to-end harnesses are described in the farhelm-gui INTERNALS;
`docs/gui-agent.md` is how an agent drives the app.

enforced_by: review

### R-Z4SXM: GUI crates live under crates/gui

`crates/gui/` holds the GPUI desktop app's crates (macOS and Linux), and the framework-free GUI crates live there too,
so every ban in `crates/gui/clippy.toml` covers them. Today that is the GPUI app (`crates/gui/farhelm-gui`, which also
holds the harness marks' geometry as plain data, governed by `docs/harness-marks.md`), the framework-free terminal grid
model (`crates/gui/farhelm-grid-model`) and input mapping (`crates/gui/farhelm-input-mapping`), and the lint demo
(`crates/gui/lint-demo`). The escape table is not a GUI crate: it is `farhelm_proto::text` in
`crates/farhelm-proto/src/text.rs`, shared with the command line. The store and the drafts logic are modules of the GPUI
app crate, not separate crates.

enforced_by: review

### R-Q6PFX: Framework-free means no GPUI

A framework-free GUI crate has no dependency on GPUI (`gpui-pre`) or GPUI Kit (`gpui-component`, `gpui-base`), so it can
be tested without a window. Only the crates in the layering script's `GPUI_CRATES` (the app crate and the lint demo) may
reach them.

enforced_by: check:scripts/check-crate-layering.py

### R-4K6V3: Nothing detaches

Feature code does not detach tasks (`Task::detach` and its logging variants). Where the operation stores keep the
handles of the work they own is R-6HJWY.

enforced_by: lint:crates/gui/clippy.toml::gpui::Task::detach, check:scripts/check-gui-lints.py

### R-8MRC4: No threads, sleeps or clock reads

GUI crates do not spawn threads or other runtimes' tasks (`std::thread`, `tokio::task::spawn`), sleep, or read the
system clock (`Instant::now`, `SystemTime::now`). Time comes from the ticker and async work from GPUI's executor.

Why: this keeps tests deterministic.

enforced_by: lint:crates/gui/clippy.toml::std::thread::spawn, lint:crates/gui/clippy.toml::tokio::task::spawn,
lint:crates/gui/clippy.toml::std::thread::sleep, lint:crates/gui/clippy.toml::std::time::Instant::now,
check:scripts/check-gui-lints.py

### R-S6WTM: The runtime lives in the helm client

The runtime that network I/O needs lives in the helm client crate (`crates/farhelm-helm-client`), outside `crates/gui/`,
which hands results to the GUI through GPUI's executor.

enforced_by: lint:crates/gui/clippy.toml::tokio::task::spawn, review

### R-MMSW3: One exemption from the runtime bans

The helm client is the GUI's one exemption from the ban on threads and other runtimes, and it counts as a lint exception
like any `#[allow]`. No other crate the GUI depends on gets one.

enforced_by: review

### R-G645K: No unwrap or expect where callbacks reach

Nearly all GUI code runs where platform callbacks reach it. Every crate under `crates/gui/` denies clippy's
`unwrap_used` and `expect_used` in its own lints; tests may unwrap (`allow-unwrap-in-tests` in
`crates/gui/clippy.toml`).

Why: a panic inside an AppKit callback aborts the process.

enforced_by: lint:crates/gui/farhelm-gui/Cargo.toml::unwrap_used, check:scripts/check-crate-layering.py

### R-WRGZB: Where the bans live

The GUI bans are clippy `disallowed-methods` and `disallowed-types` entries, each with a reason, in
`crates/gui/clippy.toml`. Clippy reads the nearest `clippy.toml`, so they reach the GUI crates only: the helm, the
supervisor, the command line, the desktop binary and the helm client legitimately spawn, sleep and read clocks and are
unaffected. What a path ban cannot express (struct-literal colors, colors parsed from strings, GPUI Kit's generated
palette functions) is left to review, as the file's header says.

enforced_by: check:scripts/check-gui-lints.py, review

### R-6ZC3N: Exceptions sit on their owner

Each owner holds one `#[allow]` (or `#[expect]`) for the call it owns. An allow of a ban anywhere but on its owner's
item fails, and so does a GUI crate switching a ban off as a whole (its manifest's `[lints]` table, or a clippy
configuration of its own that would replace the shared one). The live list of owners allowed an exception is the lint
exceptions column of `docs/gpui/foundation-ownership.md`, which the check reads; this rule is the authority, the column
its data.

enforced_by: check:scripts/check-gui-lints.py

### R-7S9W2: Every ban proves it fires

`scripts/check-gui-lints.py` lints `crates/gui/lint-demo`, which commits one violation per ban, and fails when any ban
stays silent (a GPUI or Kit rename otherwise turns a ban into a silent no-op). A new ban in `crates/gui/clippy.toml`
comes with its demo function.

enforced_by: check:scripts/check-gui-lints.py
