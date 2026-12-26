# Accurate hover-again advice and persistent repeat-click refusals on file links

NOTE: This is a plan for an unattended run, not a spec. The module spec tree (`AGENTS.md`, "Farhelm agent instructions")
stays authoritative over anything this file says, except where this file carries a spec edit as an explicit step.

You are the executing agent. This file is your goal, and you have no other context from its planning.

## Checkout and resume protocol

This goal runs inside a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace
containing your working directory. Confirm first that one of that checkout's remotes points at `scode/farhelm` (SSH and
HTTPS URLs both match, with or without `.git`). If none does, stop before the resume protocol, write nothing (no log
either), and say that the goal must be started from a checkout of `scode/farhelm`. Every project path in this file is
relative to the root of the checkout the executing session runs in.

Follow `plans/.agents/executing.md`, "Executing one plan". Once you hold the plan's claim, run
`cargo xtask records path plan/file-link-refusal-advice`; `log.md` in that directory is this plan's working log
(`plans/.agents/outside-files.md`, "Files outside the repository"). Invoke the `agent-resumeable` skill with that
`log.md` path. If `log.md` already exists, read all of it and resume where the previous session left off, cross-checking
against VCS state and any open `plan/file-link-refusal-advice/*` PRs rather than starting over. If it does not exist,
this is a fresh start.

## Execution mode, PR discipline, and watchdog

- **No-workhorse mode (explicit maintainer requirement):** Do not send any unit of your own decomposition to a weaker
  model or lower effort than your own. Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at
  any point; if galaxy-brain is already active, stop it (this file is the maintainer's instruction to do so). Sub-agents
  at your own model and effort are allowed whenever they finish work sooner without costing quality (concurrent writers
  use separate worktrees or jj workspaces whose results you merge back). Launch any model you cannot reach natively via
  `scode-harness-shellout`. You own the stack and every PR.
- **Exempt reviews:** The review gate below, scope reassessment (at your own model and effort), and the sub-agents
  listed in `plans/AGENTS.md`, "Sub-agents this file requires" (resume check, cold reads, spec-compliance review,
  user-facing text review) are exempt from any delegation ban.
- **PR discipline:** Build a linear stack of draft PRs using the `jjstack` skill on `main@origin` (or on this plan's own
  open PRs when resuming), never on another plan's PRs. Use the bookmark
  `plan/file-link-refusal-advice/<nn>-<short-name>`. Restructure any PR that needs fixing instead of stacking a
  correction on top. Never mark a PR ready and never merge. Follow `AGENTS.md`, "Conventional Commits", "Changelog
  fragments", and "Tests and validation" (plus `.agents/test-evidence.md` and `.agents/validation.md`). Never edit
  anything under `plans/`, `website/src/content/docs/` (except `custom-agent-contract.md`), or `scripts/docs-shots/`.
- **Decision logging:** Log every non-trivial design choice as `DECISION` in the working log with the alternatives
  considered.
- **Resource watchdog:** Right after the resume protocol and before any delegation or large build, arm the watchdog
  script `scripts/watchdog` next to the `scode-build-goal` skill's `SKILL.md` (with symlinks resolved via `realpath`),
  following `scode-build-goal`, "Resource watchdog". Status file: `farhelm-plan-file-link-refusal-advice-watchdog.json`
  in the parent directory of the executing checkout (never inside the record directory). Watched paths: the executing
  checkout root, `$HOME`, `/tmp`, the status file's parent directory, your scratch directory, and any worktree/build
  directory on another filesystem. Interval: 60 seconds, default alert levels.

### Scope reassessment

Before implementing a substantial departure from the outline below (a new subsystem, persistent state, compatibility
layer, or duplicate of an existing mechanism), or after repeated corrective reviews of the same component, run a
fresh-context sub-agent at your own model and effort with this charter in full, supplying this file, the current diff,
what changed and why, and the simpler alternative ruled out:

> Identify where this plan does more than the user needs, and where it duplicates a mechanism the repository already
> has. For each substantial new mechanism, explain which requirement makes it necessary and whether an existing facility
> or narrower supported behavior would suffice. Where the plan builds something that does substantially the same job as
> an existing mechanism, say whether that mechanism could be reused as it stands or generalized to serve both uses, or
> whether keeping them separate is better because sharing would blur two different contracts, and what generalizing
> would cost; never propose generalizing beyond the uses the plan actually has. Weigh the two against each other: a plan
> is not simpler for copying a mechanism, and not better for generalizing one nobody else needs. Propose the smallest
> coherent design that avoids needless duplication. Challenge planner-authored requirements; identify any simplification
> that would change an explicit user requirement or repository constraint, and mark any reuse-versus-duplication choice
> that is a close judgment call rather than clear-cut. Report concrete findings and alternatives, or say no unnecessary
> complexity or duplication was found. Do not manufacture objections, add safeguards to justify an unnecessary
> subsystem, or add abstraction to justify a generalization. Write findings to the supplied private file; change no
> product files or VCS state.

### Review gate

Before finishing any PR, run one fresh-context reviewer on **Opus at high effort** (explicit demand; launch natively or
via `scode-harness-shellout`). Supply the checkout root, commit range, output findings path in your scratch directory,
this file's goal/decisions/outline, the full text of `.agents/test-authoring.md` whenever tests or fixtures changed, and
this charter in full:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Resolve all findings before moving on, then run the spec-compliance review per `plans/.agents/executing.md`, "Executing
one plan", steps 8 and 11.

### Unattended fallback

Nobody is watching this run. Never ask the maintainer anything in conversation: no question tool, no approval prompt, no
offer of more work, and no turn that ends waiting for a reply (`plans/AGENTS.md`, "Unattended means no questions").
Resolve routine implementation forks within the agreed scope yourself and log them as `DECISION`. If a decision only the
maintainer can make is needed (a material scope change, weakened guarantee, omitted behavior, or an unlisted rule change
that meets `.agents/spec-compliance-review.md`, "Rules that need the maintainer"), push what is consistent and block per
`plans/.agents/executing.md`, "Executing one plan", step 10. Put things worth knowing and possible follow-ups in the
delivery report as statements.

## Goal

Give file-path click refusals across Download, Open, and Copy in both terminals and direct-agent conversations accurate
hover-again advice when no preview was open (such as after Escape dismissed the preview or on a non-tall hold-back),
keep enlarge-window advice only when the preview truly did not fit or was too tall beside the pointer, keep early clicks
before first presentation silent, and preserve refusal explanations on repeat clicks in terminals.

Original `TODO.md` entry (verbatim):

> **Give file-path click refusals accurate hover-again advice and keep repeat clicks from clearing the explanation
> silently.** Cover download, open, and copy in terminals and conversations: when no preview was open (`Hidden::Absent`
> in `terminal/disclosure.rs`), advise moving the pointer away and hovering again instead of enlarging the window
> (keeping enlarge-window advice only when the preview truly does not fit, and keeping early clicks before a preview
> first appears silent), and preserve refusal explanations on repeat clicks
> (`review_feedback_queue/closed-file-preview-says-enlarge-window.md`,
> `review_feedback_queue/terminal-second-click-refused-file-silent.md`). From plan `link-preview-refusal-advice`.

### Acceptance criteria

- `Hidden::file_words` (`crates/gui/farhelm-gui/src/terminal/disclosure.rs`) separates `Self::Absent` from
  `Self::NotVisible`:
  - `(Self::Absent, ClickAction::Download | ClickAction::Open)` returns
    `"Can't download file: the file preview wasn't fully shown when you clicked. Move the pointer away and hover again."`
  - `(Self::Absent, ClickAction::Copy)` returns
    `"Can't copy file: the file preview wasn't fully shown when you clicked. Move the pointer away and hover again."`
  - `Self::NotVisible` keeps enlarge-window wording, `Self::Covered` keeps covered wording, and `Self::Unpresented`
    continues returning `None` (early clicks before first presentation remain completely silent).
- In terminals (`crates/gui/farhelm-gui/src/terminal/attached.rs`), a file panel held back over the pointer
  distinguishes `disclosure::too_tall_beside` (`Hidden::NotVisible` vs `Hidden::Absent`), and any `FileLinks::clicked`
  refusal holds that link back with its `Hidden` reason so repeat clicks (including double-clicks and Shift+modifier
  Copy repeats) keep the same refusal explanation until the pointer changes cells or output replaces the link.
- In direct-agent conversations (`crates/gui/farhelm-gui/src/direct_agent/links.rs`), `TranscriptLinks::left` checks
  `disclosure::too_tall_beside` before setting `self.held_back_file`, storing `Hidden::NotVisible` only when too tall
  and `Hidden::Absent` otherwise (such as an approval card over a dismissed display or a late-opening display over a
  moved pointer).
- Files over the 100 MB download limit (`TooLarge`) remain non-clickable and silent on click in every state
  (`refusal: None` in `HeldBackFile`).
- All seven affected spec rules (`R-FAJVX`, `R-M5XPE`, `R-NY7J3`, `R-8CCXS`, `R-E8249`, `R-DVRZ1`, `R-NFHM0`) are
  updated together.
- Both queue files (`review_feedback_queue/closed-file-preview-says-enlarge-window.md` and
  `review_feedback_queue/terminal-second-click-refused-file-silent.md`) and their `review_feedback_queue/INDEX.md` lines
  are removed, and the covered `TODO.md` entry is removed.

## Decisions already made

### By the maintainer (2026-12-26)

- **`ClickAction::Open` refusal prefix:** Keep `"Can't download file: ..."` for both `Download` and `Open`, and
  `"Can't copy file: ..."` for `Copy` (matching existing `NotVisible` and `Covered` arms and staying truthful on
  non-openable extensions under `R-EDXZZ`).
- **Review gate:** Single fresh-context reviewer on Opus at high effort.
- **Release note:** `No release note needed.` (no highlight; leave a `kind: fixed` changelog fragment per `AGENTS.md`).

### Repository constraints

- `R-M5XPE`, `R-XH6XQ`, `R-PZMVY`, `R-5MHWF`: Transfer/open/copy authorization never weakens; no transfer occurs without
  a presented, fully visible, uncovered disclosure; early clicks before presentation remain silent.
- `R-F53V8`, `R-HS80C`: Over-limit files stay non-clickable and silent.
- `R-7V1TS`, `R-HDDB6`: Output replacing a held-back file path ends the hold and checks the new path afresh.
- `R-GJ3JZ`, `R-9XT34`, `R-Y1J1E`: Refused clicks clear the shared status line; newer save/copy status clears a refusal
  and ends the hold.
- `review_feedback_queue/AGENTS.md`: Delete both closed queue files and remove their lines from
  `review_feedback_queue/INDEX.md` in the same PR.

## Implementation outline

One PR on `main@origin`:

1. **`plan/file-link-refusal-advice/01-file-link-refusal-advice`** —
   `fix(gui): give accurate file-link refusal advice and keep repeat clicks`
   - `crates/gui/farhelm-gui/src/terminal/disclosure.rs`:
     - Split `Self::Absent` from `Self::NotVisible` in `Hidden::file_words` for `Download | Open` and `Copy`; update the
       doc comment above `file_words` (removing `"A file link's says the same as for NotVisible"` and citing `R-FAJVX`).
   - `crates/gui/farhelm-gui/src/terminal/attached.rs`:
     - Change `HeldBackFile` to `{ link: TerminalLink, refusal: Option<Hidden> }` (`None` for over-limit files so output
       replacement still ends the hold while clicks stay silent) and `LinkPress.file_held_back` to `Option<Hidden>`.
     - In `on_hover`: compute `too_tall = disclosure::too_tall_beside(&shown.drawn, shown.at)` and set
       `refusal: owner.file_hover_ready(&shown.link, cx).then_some(if too_tall { Hidden::NotVisible } else { Hidden::Absent })`.
     - In `grid_press`: populate `file_held_back` from `held.refusal` when `held.link == link`, updating `on_file` to
       `press.file_held_back.is_some()`.
     - In `link_released`: when `let Some(reason) = press.file_held_back`, clear status and yield `Some(reason)`; when
       `FileLinks::clicked` refuses with `Some(reason)` and `reason.file_words(action)` yields `Some(words)`, call
       `self.refuse(words, press.link.clone(), Err(reason), cx)` and store
       `self.held_back_file = Some(HeldBackFile { link: press.link, refusal: Some(reason) })`.
     - Update `file_disclosure_held_back` test helper and local docstrings (`HeldBackFile`, `link_released`).
   - `crates/gui/farhelm-gui/src/direct_agent/links.rs`:
     - In `TranscriptLinks::left`: compute `too_large = disclosure::too_tall_beside(&shown.drawn, shown.at)` before
       setting `self.held_back_file`, storing
       `self.file_ready(link, cx).then_some(if too_large { Hidden::NotVisible } else { Hidden::Absent })`; update the
       local comment above `left` to note file links now share the `too_tall_beside` distinction (`R-FAJVX`, `R-7RPY1`).
   - Specs: update `R-FAJVX`, `R-M5XPE`, `R-NY7J3` (`CONTRACT/file-links.md`), `R-8CCXS`
     (`crates/gui/farhelm-gui/src/terminal/CONTRACT.md`), `R-E8249`, `R-DVRZ1`
     (`crates/gui/farhelm-gui/src/terminal/INTERNALS.md`), and `R-NFHM0`
     (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`) per `## Spec compliance`, updating `enforced_by` with new
     tests.
   - Tests:
     - `crates/gui/farhelm-gui/src/terminal/files/tests.rs` (and `disclosure/tests.rs` if applicable): Escape-closed
       preview click gives hover-again advice for Download, Open, and Copy; repeat single-click, double-click, and
       repeat Shift+modifier Copy on refused file keep the explanation; output replacing path ends hold; early click
       before presentation stays silent; over-limit file stays silent; non-tall hold-back over dismissed preview advises
       hovering again instead of enlarging the window.
     - `crates/gui/farhelm-gui/src/direct_agent/tests.rs`: Escape-closed file preview gives hover-again advice for
       Download, Open, and Copy; approval card over dismissed file display and late-opening file display over moved
       pointer give hover-again advice instead of enlarge-window.
   - Queue & TODO cleanup: delete `review_feedback_queue/closed-file-preview-says-enlarge-window.md` and
     `review_feedback_queue/terminal-second-click-refused-file-silent.md`, remove both lines from
     `review_feedback_queue/INDEX.md`, remove the covered `TODO.md` entry, and add a `releasing/changelog.d/` fragment
     (`kind: fixed`).

## Done criterion

The PR exists and passes:

- `python3 scripts/record-test-run.py -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/terminal::files::|terminal::disclosure::|terminal::attached::|direct_agent::.*file|direct_agent::.*link/)'`
- `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings`, `cargo fmt --all --check`,
  `python3 -B scripts/spec-for check`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/check-gui-lints.py`, `python -B scripts/check-test-sleeps.py`
- Opus high review gate, step-8/step-11 spec-compliance review, and step-11 user-facing text review (since
  `Hidden::file_words` adds new refusal copy), plus any latest `## Decisions` entry.

## Spec compliance

Planning routing commands:

- `python3 -B scripts/spec-for crates/gui/farhelm-gui/src/terminal/disclosure.rs crates/gui/farhelm-gui/src/terminal/attached.rs crates/gui/farhelm-gui/src/terminal/files.rs crates/gui/farhelm-gui/src/direct_agent/links.rs`
- `python3 -B scripts/spec-for --part file-links`
- `python3 -B scripts/spec-for --part terminal-links`

Execution runs the spec-compliance review per `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, and
`.agents/spec-compliance-review.md`, "Repeating a review". Any rule change not listed under `### Must change` below, if
it meets `.agents/spec-compliance-review.md`, "Rules that need the maintainer", is a block. Verified local text and spec
corrections do not restart ordinary code review, scope reassessment, or unaffected runtime checks.

### Must honor

- `R-M5XPE`, `R-XH6XQ` (`CONTRACT/file-links.md`), `R-PZMVY`, `R-5MHWF`
  (`crates/gui/farhelm-gui/src/terminal/INTERNALS.md`): Transfer/open/copy still requires a presented, fully visible,
  uncovered disclosure; early clicks before presentation stay silent; terminal double-/triple-clicks act at most once.
- `R-F53V8` (`CONTRACT/file-links.md`) & `R-HS80C` (`crates/gui/farhelm-gui/src/terminal/INTERNALS.md`): Over-limit
  files stay non-clickable and silent in every state.
- `R-7RPY1`, `R-5V0FF` (`CONTRACT/terminal-links.md`): Web-link refusal wording and oversized-hover hold-back stay
  intact.
- `R-GJ3JZ` (`crates/gui/farhelm-gui/src/terminal/CONTRACT.md`), `R-9XT34`, `R-Y1J1E` (`CONTRACT/file-links.md`),
  `R-FV5SS`, `R-2B4KQ`, `R-B0G0D`, `R-PKRA3` (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`): Status line and raised
  refusal layer semantics hold.
- `R-7V1TS` (`crates/gui/farhelm-gui/src/terminal/INTERNALS.md`) & `R-HDDB6` (`CONTRACT/file-links.md`): Output
  replacing a held-back file path ends the hold.
- `R-Z6HX9` (`CONTRACT/direct-agents.md`), `R-EDXZZ` (`CONTRACT/file-links.md`), `R-0GZCQ`, `R-KJ5VF`
  (`CONTRACT/global.md`).

### Must change

All seven changes below follow directly from the verbatim TODO entry and settled behavior (none meets the maintainer
spec-approval bar; `ClickAction::Open` prefix confirmed on 2026-12-26):

- **`R-FAJVX`** (`CONTRACT/file-links.md`, summary + detail):
  - **Current:** Refuses clipped or covered painted disclosures with "move the pointer or enlarge the window".
  - **Planned:** Refuses clipped, covered, closed (e.g., by Escape), or held-back painted disclosures (including repeat
    clicks while held back after a refusal); advises enlarging the window only when the disclosure did not fit inside it
    or was too tall beside the pointer (`R-5V0FF`), and moving the pointer away and hovering again otherwise; over-limit
    files stay silent across all of those cases.
- **`R-M5XPE`** (`CONTRACT/file-links.md`, detail para 1 & para 2):
  - **Current:** Double-/triple-click exception names only _"a file whose disclosure is held back over the pointer"_.
  - **Planned:** Widen the repeat-click explanation exception to _"a file still held back after a refusal or over the
    pointer"_ (and align detail sentence 1 to _"clipped, covered, closed or held back, R-FAJVX"_), keeping early
    unpresented clicks silent and transfer guards unchanged.
- **`R-NY7J3`** (`CONTRACT/file-links.md`, summary + detail):
  - **Current:** _"a copy refused for a clipped or covered disclosure says it cannot copy"_.
  - **Planned:** _"a copy refused because its disclosure was not shown in full (clipped, covered, closed or held back,
    R-FAJVX) says it cannot copy"_.
- **`R-8CCXS`** (`crates/gui/farhelm-gui/src/terminal/CONTRACT.md`, summary + detail):
  - **Current:** States a click on a panel held back over its pointer gets `"not visible"` (enlarge window)
    unconditionally.
  - **Planned:** Distinguish `disclosure::too_tall_beside` (enlarge window) from non-tall holds (hover again) for both
    web and downloadable file links, and cover holding refused downloadable files back with their refusal reason until
    the pointer changes cells or output replaces the link (over-limit files stay silent).
- **`R-E8249`** (`crates/gui/farhelm-gui/src/terminal/INTERNALS.md`, detail para 3):
  - **Current:** File click refused with explanation only when clipped or covered.
  - **Planned:** Include disclosures closed after presentation or held back (`R-FAJVX`, `R-8CCXS`), advising enlarge
    window only on size, while staying silent when unpainted or awaiting first presentation (`R-M5XPE`).
- **`R-DVRZ1`** (`crates/gui/farhelm-gui/src/terminal/INTERNALS.md`, detail para 1):
  - **Current:** Limits repeated-click file refusals to _"a downloadable file whose display is held back over the
    pointer"_.
  - **Planned:** Widen to _"a web link or downloadable file held back by a refusal (or whose display is held back over
    the pointer)"_.
- **`R-NFHM0`** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, detail para 6):
  - **Current:** States a held-back over-pointer display click gets `"not visible"` unconditionally.
  - **Planned:** Distinguish `disclosure::too_tall_beside` (enlarge window) from non-tall holds (hover again) for both
    web and downloadable file links (keeping over-limit files silent).

### Planning checklist of concerns

- `R-3BX7G`, `R-6D400`, `R-RDJKN`, `R-ZM4W8`, `R-QMPWJ`, `R-C5698`: All No.
- Path-independent concerns: Wire/protocol/format: No; Restart survival: No; Installer/updater/release site: No;
  CLI/terminal: No; Outbound/credentials/trust/destructive: Checked — opened `CONTRACT/file-links.md` (`R-M5XPE`,
  `R-FAJVX`, `R-XH6XQ`, `R-NY7J3`), `CONTRACT/terminal-links.md` (`R-7RPY1`, `R-5V0FF`), `terminal/INTERNALS.md`
  (`R-E8249`, `R-PZMVY`, `R-DVRZ1`), and `direct_agent/INTERNALS.md` (`R-NFHM0`); transfer authorization is unchanged;
  Per-harness/per-provider outside maps: No.

## Release note

No release note needed.
