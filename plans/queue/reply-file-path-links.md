# Fix unclickable file paths and explain over-100 MB files on hover

## Checkout and resume protocol

This goal runs inside the checkout the executing session runs in, verified as a checkout of `scode/farhelm` on GitHub
(nearest Git worktree or jj workspace containing the working directory; a `.git` file counts; compare remotes by host,
owner, and repo ignoring a trailing `.git`; root commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`). Never try an
enclosing checkout. If the nearest checkout is not `scode/farhelm`, stop before creating or writing anything (including
the working log) and report that the goal must be started from a Farhelm checkout. Every repository file path below is
relative to the checkout root.

Follow `plans/AGENTS.md` and `plans/.agents/executing.md` steps 1–12. Right after winning the claim, resolve the plan's
working log path as `log.md` in the directory printed by `cargo xtask records path plan/reply-file-path-links`
(`plans/.agents/outside-files.md`), and invoke the `agent-resumeable` skill with that absolute path. If `log.md` already
exists or open `plan/reply-file-path-links/*` PRs exist, read the entire log, `notes/`, open PRs, and any `## Decisions`
entries, reconcile against GitHub and VCS state, and run the step 7 resume check before continuing; otherwise start
fresh. Any `## Decisions` entry in this file wins over anything in the body it contradicts.

## Execution mode and sub-agents

This goal runs in explicit **no-workhorse mode**. Do not send any unit of your own decomposition to a weaker model or
lower effort than your own. Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point;
if galaxy-brain is already active, stop it immediately.

Same-model sub-agents at your own model and effort are allowed at your judgment when they finish work sooner without
costing quality (using separate worktrees or jj workspaces if concurrent writers would collide, with you owning the
`jjstack` stack and every PR). The mandatory sub-agents required by `plans/AGENTS.md`, "Sub-agents this file requires"
(resume check, cold reads of Blocked questions and reports, and spec-compliance reviews) are exempt from any
no-delegation constraint and run as fresh-context, read-only native sub-agents on your own model.

## Resource watchdog

Right after the resume protocol and before any delegation or heavy build, start the `scode-build-goal` skill's Deno
watchdog (`scripts/watchdog` resolved via `realpath` from the `scode-build-goal` skill directory). Put its status file
at `farhelm-plan-reply-file-path-links-watchdog.json` in the parent directory of the executing checkout (derived per
`scode-build-goal`, "Placing the files"), never inside the `plan/reply-file-path-links` record directory. Watch the
executing checkout root, `$HOME`, `/tmp`, the parent directory holding the status file, your scratch directory, and any
other filesystem used for worktrees or build outputs, at a 60-second interval with default alert thresholds. Verify the
delivery mechanism on throwaway status files in scratch space (`--interval 5`, `--synthetic-alert`, killed `pid`,
`--stall-after 2`) before arming the real observer and sampler (Claude Code Monitor, Codex
`skillette-codex-wake-on-exit`, or plain background fallback per `scode-build-goal`). Run `watchdog check` before new
workload launches and at natural boundaries, act immediately on `ALERT`/`WORSE`/`STALE`/`ERROR`, record handles in the
working log, and stop your owned monitors when closing.

## Goal and acceptance criteria

Fix two distinct causes of printed file paths (like `~/.local/share/videos/projects/demo/revisions/004/demo.mp4` on a
line of its own) failing to behave as expected on hover and click:

1. **Non-clickable hover disclosure for files over the 100 MB download limit (`DownloadFileStatus::TooLarge`):** When
   hovering a printed file path whose file exists and is readable on the host, but exceeds the 100 MB download cap
   (`R-XRKHP`), show a non-clickable hover disclosure card instead of staying silent — working identically in both PTY
   terminal sessions and Antigravity (ACP) direct-agent replies through the shared `FileLinks` model.
2. **Stop false two-row cut-path joins in PTY terminals (`GridModel::cut_path_link`):** Prevent standalone file paths on
   their own line from being swallowed into bogus joined strings with a punctuated/colon line above, a `~/` path below,
   or a repeated decorative divider line below.

Acceptance criteria:

- In `crates/gui/farhelm-grid-model/src/paths.rs`, `cut_path_link` requires the head row's final token to reach the
  padded end (`finish == end`) with no trailing colon (`!last.ends_with(':')`), and rejects tails starting with `~/` or
  a repeated decorative divider line (structural check covering Unicode box-drawing and ASCII dividers without a
  harness-specific glyph blocklist). Legitimate TUI-cut paths continue to join.
- Regression tests in `crates/gui/farhelm-grid-model/tests/paths.rs` cover
  `~/.local/share/videos/projects/demo/revisions/004/demo.mp4` adjacent to punctuated filenames (`render.py.`,
  `demo.mp4.`), colon labels (`video/mp4:`), consecutive `~/` paths, and TUI horizontal divider lines (`────`, `====`,
  `----`).
- In `crates/gui/farhelm-gui/src/terminal/files.rs` (and both owners: `crates/gui/farhelm-gui/src/terminal/attached.rs`
  and `crates/gui/farhelm-gui/src/direct_agent/links.rs`):
  - `Check::from_stat` distinguishes `DownloadFileStatus::Ready` -> `Check::Ready(stat)`, `DownloadFileStatus::TooLarge`
    -> `Check::TooLarge(stat)`, and all other statuses (`NotFound`, `Folder`, `NotRegular`, `NotReadable`, errors) ->
    `Check::NotActionable` (completely silent, no pop-up spam).
  - Hovering a `TooLarge` path opens the standard 3-line disclosure card (icon + file name, `host:directory` rendered
    through `HostText`/`HostSentence`, decimal size + ` · too large to download (100 MB limit)`) with a red left stripe
    and red size text (`palette.danger`, `SizeTier::TooLarge` keyed on `DownloadFileStatus::TooLarge`).
  - `TooLarge` paths show **no underline** and **no pointing hand**, and clicking (plain, modifier, or Shift-modifier,
    including when clipped, covered, or clamped over the pointer) transfers/opens/copies nothing, shows no refusal
    banner, and does not clear selection.
  - Clamping a `TooLarge` panel over the pointer still sets `refusal_waits_for_hover` to prevent flicker, while
    `held_back_file` click refusals and Shift-Cmd-click selection clearing are gated on `file_hover_ready` (`Ready`
    only).
  - Unit/GPUI tests cover `TooLarge` hover disclosure and silent clicking (including clipped/covered/held-back cases) in
    both `crates/gui/farhelm-gui/src/terminal/files/tests.rs` and `crates/gui/farhelm-gui/src/direct_agent/tests.rs`.
- All listed spec updates, `website/src/content/docs/docs/using/work-in-a-session.mdx`, changelog fragment, and
  `TODO.md` entry removal are included.

## Decisions already made

- **Both fixes in scope (maintainer Round 1):** The reported `.mp4` in Codex exceeded 100 MB; the maintainer explicitly
  wants a hover pop-up explaining when a valid existing file is too large to download (without bringing back pop-up spam
  for missing/unreadable/directory paths) **and** wants the two-row cut-path false-join bug fixed too.
- **UI design for `TooLarge` disclosure (maintainer Round 2):** Approved the 3-line disclosure mockup: file icon & name,
  `host:directory`, `<decimal size> · too large to download (100 MB limit)` with a red stripe and red size text, no
  underline, no pointing hand, click does nothing; 100 MB download cap (`R-XRKHP`) stays unchanged.
- **Product rule approvals (maintainer Rounds 1–2):** Approved `R-1TGWM`, `R-F53V8`, and `R-PEJ30` wording (with
  meaning-preserving reconciliations on `R-FAC96` and `R-FAJVX`).
- **Out of scope:** Do not add Markdown `[path](file://...)` link parsing to `path_tokens`, do not change OSC 8
  `file://` inertness (`R-017WP`), and do not touch `golden_displays` / `tests/goldens.txt` reference PNGs (keep those
  pinned to the three downloadable tiers; cover the 4th tier in unit/GPUI tests).
- **Review gate:** Single fresh-context Opus 5.5 agent at high effort with the general review charter.
- **Release note:** Expanded wording approved in Round 2 (recorded verbatim under `## Release note`).

## Implementation outline and requirement sources

### Requirement sources

- **User request and Q&A decisions:** Fix why a standalone `~/.local/.../demo.mp4` path was unclickable — show a
  non-clickable hover card explaining when an existing readable file exceeds 100 MB (`TooLarge`), and fix the two-row
  cut-path false-join bugs (`TODO.md`, "Unclickable file path in an agent reply"; Round 1–2 Q&A).
- **Binding repository constraints:** `CONTRACT/file-links.md` (`R-1TGWM`, `R-F53V8`, `R-PEJ30`, `R-FAC96`, `R-FAJVX`,
  `R-XRKHP`, `R-M5XPE`, `R-HDDB6`, `R-KBW56`, `R-6NG78`, `R-XH6XQ`, `R-57YR9`, `R-7RD79`, `R-017WP`),
  `CONTRACT/direct-agents.md` (`R-Z6HX9`), `crates/gui/farhelm-gui/src/terminal/{CONTRACT,INTERNALS}.md` (`R-8CCXS`,
  `R-QYD9H`, `R-HS80C`, `R-E8249`), `crates/gui/farhelm-grid-model/{CONTRACT,INTERNALS}.md` (`R-1ZDXK`, `R-NGDBY`),
  `R-48XTJ`.
- **Planner-proposed implementation choices:** Reuse the supervisor's existing `DownloadFileStatus::TooLarge` + resolved
  path + exact byte size (zero wire or supervisor changes); replace `FileLinks::ready_stat` with `disclosure_stat` while
  keeping `ready_for` as the sole actionability gate; drive `SizeTier::TooLarge` directly from
  `DownloadFileStatus::TooLarge` rather than duplicating the 100 MB threshold check.

### Stack outline (2 PRs)

**PR 01 (`plan/reply-file-path-links/01-cut-path-false-joins`) — Prevent false two-row cut-path joins on standalone
paths**

1. In `crates/gui/farhelm-grid-model/src/paths.rs`:
   - In `cut_path_link`, require `path_tokens(&a.text[..end])` to match `(last_at, end)` (`finish == end`) and reject
     `a.text[last_at..end].ends_with(':')`.
   - Reject tails beginning with `~/` (keep leading `/` allowed for mid-path breaks) and tails starting with a repeated
     decorative divider line (a small pure structural helper recognizing repeated box-drawing/ASCII divider runs such as
     `───`, `═══`, `---`, `===`, without any harness-specific glyph blocklist).
2. Add regression tests in `crates/gui/farhelm-grid-model/tests/paths.rs` reusing its existing helpers.
3. Update `CONTRACT/file-links.md` (`R-1TGWM`), `crates/gui/farhelm-grid-model/INTERNALS.md` (`R-1ZDXK`, reconciling
   omitted soft-wrap and tail leading-punctuation details too), and `crates/gui/farhelm-grid-model/CONTRACT.md`
   (`R-NGDBY` summary/detail parity).

**PR 02 (`plan/reply-file-path-links/02-too-large-hover-disclosure`) — Show non-clickable hover disclosure for files
over 100 MB**

1. In `crates/gui/farhelm-gui/src/terminal/files.rs`:
   - Add `Check::TooLarge(FileStat)` in `Check::from_stat`; notify on `Check::TooLarge` in `follow()` and `answered()`.
   - Replace `ready_stat` with `disclosure_stat` (returning `Some(stat)` for `Ready` and `TooLarge`) while keeping
     `ready_for` returning `true` only for `Ready`.
   - Add `SizeTier::TooLarge` (keyed from `DownloadFileStatus::TooLarge`, using `palette.danger` for stripe and size
     words, name `"too-large"`).
   - In `hints()`, return `" · too large to download (100 MB limit)"` for `DownloadFileStatus::TooLarge` (no download,
     open, or copy hints).
2. In `crates/gui/farhelm-gui/src/terminal/attached.rs` and `crates/gui/farhelm-gui/src/direct_agent/links.rs`:
   - Switch popover eligibility (`disclosed_link`, `place_disclosure`) and popover opening (`open_layer`) to
     `disclosure_stat`, while keeping underline, pointing hand, and click handling (`acts`, `pressed`,
     `file_hover_ready`) strictly gated on `ready_for`.
   - In `attached.rs::on_hover` / `mouse_down`, keep `refusal_waits_for_hover` flicker suppression when a `TooLarge`
     panel is clamped over the pointer, but gate `held_back_file` click refusal and Shift-Cmd-click selection clearing
     on `file_hover_ready(&link, cx)` so clicks on held-back `TooLarge` paths stay silent.
3. Update existing and add new tests in `crates/gui/farhelm-gui/src/terminal/files/tests.rs` (including clipped,
   covered, and held-back `TooLarge` silent clicks, and confirming `NotFound`/`Folder`/`NotRegular`/`NotReadable` stay
   silent) and `crates/gui/farhelm-gui/src/direct_agent/tests.rs` (`TooLarge` hover + silent click parity).
4. Update `CONTRACT/file-links.md` (`R-F53V8`, `R-PEJ30` summary + detail, `R-FAC96`, `R-FAJVX`),
   `crates/gui/farhelm-gui/src/terminal/CONTRACT.md` (`R-8CCXS`, `R-QYD9H`),
   `crates/gui/farhelm-gui/src/terminal/INTERNALS.md` (`R-HS80C`, `R-E8249`),
   `website/src/content/docs/docs/using/work-in-a-session.mdx`, add a changelog fragment under `releasing/changelog.d/`,
   and remove the `TODO.md` entry.

## Scope reassessment

Before implementing a substantial departure from the outline — or after repeated corrective reviews of the same
component — run a fresh-context sub-agent at your own model and effort with the original request, decisions, outline,
current diff, and proposed departure, using this charter verbatim:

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

## Stack, PR discipline, and validation

- Base the stack on `main@origin` (or the plan's own open PRs on resume, never another plan's PRs) using the `jjstack`
  skill. Bookmark format: `plan/reply-file-path-links/<nn>-<short-name>`.
- Keep PRs as drafts; never mark ready and never merge. Restructure commits instead of stacking fixups on top. Never
  edit files under `plans/`.
- Follow `AGENTS.md` ("Conventional Commits", "Changelog fragments", "Tests and validation"), `.agents/validation.md`,
  `.agents/test-evidence.md`, `.agents/test-authoring.md`, and `website/AGENTS.md` (unattended docs edit: start no
  preview server, name the changed page in the report; run `python3 -B scripts/spec-for check` on spec edits).

## Review gate

Before finishing each PR, launch a single fresh-context **Opus 5.5** agent at **high** effort (natively or via
`scode-harness-shellout`, honoring Opus 5.5 high as an explicit demand). Supply the checkout root, the commit range or
bookmark, the acceptance criteria, and a findings file path in your scratch directory, with this charter: review the
PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against acceptance
criteria), design (whether the change fits the codebase and goal, and whether a simpler shape would), and idiomatic code
for the languages involved; report findings to the named file, most severe first, with file, quoted code, what is wrong,
and the smallest fix; edit nothing and touch no VCS state. Address every valid finding before moving on.

## Decision logging and unattended fallback

Log every major design choice in the working log with a scannable `DECISION` label and the alternatives considered.

Never ask the maintainer anything in conversation — no harness question tools, no approval prompts, no optional
follow-up questions, and no turn ending waiting for confirmation (`plans/AGENTS.md`, "Unattended means no questions").
Resolve routine implementation forks within the agreed scope and log them as `DECISION`. Any decision only the
maintainer can make (including a material scope expansion, weakened guarantee, or an unlisted rule change that needs the
maintainer) is a block per `plans/.agents/executing.md` step 10. Things the maintainer should know and possible
follow-ups go into the closing report.

## Done criterion

The goal is achieved when every PR in the stack exists as a draft PR on GitHub, has passed its Opus 5.5 high review gate
and required spec-compliance reviews, covers all acceptance criteria and TODO removal, and satisfies the latest
`## Decisions` entry (if any). Delivering the report is the executor's closing step (`plans/.agents/executing.md`, step
11), not part of this goal.

## Spec compliance

Reviewed at planning across `crates/gui/farhelm-grid-model/src/paths.rs` +
`crates/gui/farhelm-gui/src/terminal/files.rs` (lead) and `--part file-links` + `--part direct-agents` (re-reviewed
after adding `TooLarge` hover disclosure in Round 2).

### Must honor

- `R-0XTTT`, `R-57YR9`, `R-N67K8`, `R-7RD79`, `R-017WP`, `R-9DENH`, `R-HDDB6`, `R-KBW56`, `R-M5XPE`, `R-N7S0F`,
  `R-XRKHP`, `R-EDXZZ`, `R-3RJ9Q`, `R-S05N7`, `R-6NG78`, `R-XH6XQ` (`CONTRACT/file-links.md`): Keep single-row path
  rules, OSC 8 inertness, `HostText` escaping, 100 MB cap, and `Ready`-only clickability intact.
- `R-Z6HX9` (`CONTRACT/direct-agents.md`) & `R-KJ5VF` (`CONTRACT/global.md`): Share `FileLinks` identically across
  terminal and direct-agent replies.
- `R-07RYQ` (`CONTRACT/security.md`), `R-R6TZG` (`CONTRACT/keyboard-focus.md`), `R-48XTJ` (`INTERNALS.md`).
- `R-2F1VQ`, `R-E1B0S`, `R-H06PD`, `R-1A6GH`, `R-PZBP1` (`crates/gui/farhelm-grid-model/CONTRACT.md`), `R-M9PZS`,
  `R-JTMKN` (`crates/gui/farhelm-grid-model/INTERNALS.md`).
- `R-7V1TS`, `R-PZMVY`, `R-C4J7T`, `R-04JD0`, `R-5MHWF` (`crates/gui/farhelm-gui/src/terminal/INTERNALS.md`), `R-NFHM0`
  (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`), `R-BHA03`, `R-ZXHK1`
  (`crates/gui/farhelm-gui/src/components/CONTRACT.md`), `R-X7RG1` (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`),
  `R-TN67E`, `R-BRQB7`, `R-6D2GZ`, `R-JVN9Q`.

### Must change

1. **`R-1TGWM`** (`CONTRACT/file-links.md`, PR 01 — **approved by maintainer**):
   - Current (detail): "the head row ends in an unclosed path-like token, and padding after it is ignored; the next row
     starts with its continuation (indentation is ignored)..."
   - Approved new text (detail, summary unchanged): "the head row ends in an unclosed path-like token with no trailing
     sentence or label punctuation (padding after it is ignored); the next row starts with its continuation (indentation
     is ignored), which does not begin a new `~/` path root or a repeated decorative divider line..."
2. **`R-F53V8`** (`CONTRACT/file-links.md`, PR 02 — **approved by maintainer**):
   - Current (summary): "Hover checks a path silently; only a downloadable file gets an underline, pointing hand and a
     disclosure of host, full resolved path and size."
   - Approved new text (summary): "Hover checks a path silently; only a downloadable file gets an underline and pointing
     hand, with a disclosure of host, full resolved path and size. A readable regular file over the 100 MB limit gets a
     non-clickable disclosure of host, full resolved path, size and why it cannot be downloaded, with no underline or
     pointing hand; all other non-downloadable paths stay silent."
3. **`R-PEJ30`** (`CONTRACT/file-links.md`, PR 02 — **approved by maintainer**):
   - Current (summary/detail): "The file hover shows icon and bright name, host and directory, then decimal size and
     hints, with a size-colored stripe (colors in detail)." Detail lists 3 tiers (under 1 MB green, 1–10 MB
     blue/neutral, 10–100 MB amber) plus neutral unknown size.
   - Approved new text (summary + detail): Update summary to
     `"decimal size and action hints (or the over-limit notice), with a size-colored stripe (tiers in detail)"` and add
     the fourth tier to detail: "over 100 MB (too large to download): red stripe and size, with
     `too large to download (100 MB limit)` in place of action hints."
4. **`R-FAC96`** (`CONTRACT/file-links.md`, PR 02 — meaning-preserving reconciliation of approved `R-PEJ30`):
   - Current: `"files reported at most 10 MB show the copy hint, larger ones \"too large to copy contents\""`.
   - New text: Qualify to downloadable files (10–100 MB show `"too large to copy contents"`; files over 100 MB show the
     over-limit notice per `R-PEJ30`).
5. **`R-FAJVX`** (`CONTRACT/file-links.md`, PR 02 — meaning-preserving reconciliation of approved `R-F53V8`):
   - Current: `"A click on a file whose disclosure painted but is clipped or covered is refused..."`.
   - New text: Qualify `"a file"` to `"a downloadable file"` (a clipped/covered over-100 MB disclosure stays silent on
     click).
6. **`R-1ZDXK`** (`crates/gui/farhelm-grid-model/INTERNALS.md`, PR 01): Add the new cut-path exclusions and reconcile
   omitted soft-wrap and tail leading-punctuation rules.
7. **`R-NGDBY`** (`crates/gui/farhelm-grid-model/CONTRACT.md`, PR 01): Reconcile summary with detail (`text_links` on
   plain-text rows and its length limit).
8. **`R-8CCXS`** (`crates/gui/farhelm-gui/src/terminal/CONTRACT.md`, PR 02): Scope `"Clicks get 'not visible'"` on
   held-back panels to actionable links so clicks on held-back `TooLarge` disclosures stay silent.
9. **`R-QYD9H`** (`crates/gui/farhelm-gui/src/terminal/CONTRACT.md`, PR 02): Document the `TooLarge` red tier past the
   exact `100,000,000`-byte cap.
10. **`R-HS80C`** (`crates/gui/farhelm-gui/src/terminal/INTERNALS.md`, PR 02): Separate `Ready` (underline, hand,
    disclosure, click) from `TooLarge` (non-clickable disclosure only) and other non-downloadable checks (silent).
11. **`R-E8249`** (`crates/gui/farhelm-gui/src/terminal/INTERNALS.md`, PR 02): Scope clipped/covered click refusal to
    actionable links.

### Planning checklist of concerns

- **R-3BX7G (supervisor wire):** No (`DownloadFileStatus::TooLarge` and size already exist on wire).
- **R-6D400 (terminal/agent host wire):** No.
- **R-RDJKN (release site/web):** No.
- **R-ZM4W8 (persisted state):** No.
- **R-QMPWJ (running sessions):** No.
- **R-C5698 (installer/updater layout):** No.
- **Path-independent concerns:** Outbound/credentials/trust/destructive = Yes (reviewed — complies; opened
  `CONTRACT/file-links.md`, `CONTRACT/security.md`, and `crates/farhelm-supervisor/src/service/downloads.rs`: `TooLarge`
  returns only after open-for-read within session account authority, renders through `HostText`, triggers no transfer).
  All other checklist items = No.

Execution MUST run the spec-compliance review (`plans/.agents/executing.md`, steps 8 and 11) on every PR that edits a
spec file (both PR 01 and PR 02) and on the full stack before delivery. Any rule change not listed above, if it needs
the maintainer, is a block.

## Release note

**Hovering a file path over 100 MB now explains why it cannot be downloaded, and standalone terminal file paths stay
clickable next to dividers or other paths.** Files larger than the 100 MB download limit show their size and the limit
on hover instead of staying silent, and a two-line path-joining bug no longer swallows standalone paths.
