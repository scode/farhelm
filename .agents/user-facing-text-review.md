# User-facing text review

A dedicated, read-only review whose only job is judging user-visible in-application text: making sure labels, headings,
help text, tooltips, dialogs, error and refusal messages, notices, empty states, placeholders, menus, and end-user CLI
messages read like a human wrote them for someone running Farhelm, use settled user-facing terminology, and stay free of
AI phrasing and internal spec jargon.

> NOTE: In an unattended run (plan executor, landing monitor, delegate), an instruction here to ask or confirm follows
> `AGENTS.md`, "Unattended runs".

## Model and harness (hard-coded)

Whether a change is developed inside the planning system or outside it, this reviewer is currently hard-coded to run on
**`gemini-4-neon` at `high` reasoning effort dispatched through the Antigravity harness**:

- **Inside Antigravity on `Gemini 4 Neon (High)`**: when the calling session can confirm from its own context that its
  active model is already `Gemini 4 Neon (High)`, launch a fresh-context, read-only native subagent (`invoke_subagent`
  with `Model: "inherit"`). Do not use opaque tier aliases (`pro`, `flash`, `flash_lite`).
- **From any other harness or model** (Claude Code, Codex, OpenCode, or an Antigravity session running a different model
  or effort): load the `scode-harness-shellout` skill and its `agy` harness guide in full, then dispatch `agy` with
  `--model gemini-4-neon --effort high --dangerously-skip-permissions` (prompt in a scratch file, explicit
  `< /dev/null`, output written to a scratch file under the caller's scratch directory).
- **Never substitute another model or harness**: do not route this reviewer through galaxy-brain, downgrade to a cheaper
  model, or fall back to Claude or GPT if Antigravity / Neon High is unavailable. Report the limitation (or block a plan
  under `plans/.agents/executing.md`, "Executing one plan", step 10) instead.
- **Exempt from delegation bans**: in plans, this reviewer is required by the repository process (like the
  spec-compliance review and cold reads in `plans/AGENTS.md`, "Sub-agents this file requires"), so a goal file's rule
  against delegating work does not waive or forbid it.

## When it runs

Run this review whenever a change **adds or modifies any user-visible in-application text**:

- **Outside the planning system (regular PRs and interactive code review)**: run it as a dedicated code-review step
  before finalizing any PR that adds or edits user-visible UI or end-user CLI wording. Skip it when the diff adds or
  changes no user-visible text (pure backend, internal logs/panics, tests only, docs-only, or repo tooling).
- **Inside the planning system (`plans/.agents/executing.md`, "Executing one plan", step 11)**: run **once at the very
  end of the plan**, after all PRs are otherwise ready and step 11's whole-stack spec-compliance review has finished,
  right before writing the delivery report and calling `queue deliver`. Never run it per-PR during step 8: waiting until
  step 11 avoids mid-stack churn and lets one reviewer inspect the entire stack's user-facing copy holistically in a
  single pass. Skip it when the whole stack's net diff adds or changes no user-visible text, and note that in the
  report.
- **At landing (`plans/.agents/landing.md`, "A landing round")**: the landing monitor does not re-run this review unless
  the landing rebase or fix itself introduces or edits user-facing text.

This reviewer checks **in-application text only**. It obeys `website/AGENTS.md`, "Regular changes do not edit docs
pages", and never asks regular PRs or plans to edit `website/src/content/docs/` or `scripts/docs-shots/`.

## Inputs and reading list

Before reading the diff, the reviewer reads these in full:

1. `AGENTS.md`, if its harness did not load it.
2. This file (`.agents/user-facing-text-review.md`).
3. `website/EDITORIAL_RULES.md` — the single authoritative source for Farhelm's settled user-facing vocabulary, banned
   jargon, and maintainer wording rules (especially "Every page is user facing", "Vocabulary", and "Rules from
   feedback"). Follow that file directly; do not invent parallel terminology.
4. The `scode-voice` skill (when available in the harness) for plainspoken, direct engineering prose.

The caller gives the reviewer:

- the exact commit range to inspect (e.g. `<base>..<head>` for a single PR, or `<stack-base>..<stack-tip>` for a plan's
  holistic step-11 pass), so it reads the diff itself rather than a summary;
- any relevant surrounding context only if the diff alone cannot show which screen or surface a changed string renders
  on (the reviewer may read the touched source files to see where and how strings are composed); and
- the scratch output file path where the reviewer writes its findings.

## What the reviewer checks

Judge **wording only** — clarity, natural human phrasing, consistent user-facing vocabulary, and surface accuracy. Do
not review code architecture, performance, test design, or unrelated behavior, and do not propose churn on crisp,
already-natural short labels (`Save`, `Cancel`, `Close`, `Delete`, `Restart`).

Check every added or modified user-visible string against `website/EDITORIAL_RULES.md` and these recurring in-app
failure modes (observed in a full 223-file audit of the desktop app):

1. **Settled user-facing vocabulary and banned jargon (`website/EDITORIAL_RULES.md`, "Vocabulary")** — enforce every
   settled term and jargon ban from `website/EDITORIAL_RULES.md` (for example, `folder` over `directory`, `trash` /
   `trashed` over `archive` / `archived`, `approval dialog` over `card`, `navigation rail` over `host rail`,
   `session launcher` over `launch composer` or bare `New`, `folder trust` over mixed `workspace trust`,
   `Antigravity (Farhelm)` over `direct agent` / `through its protocol`, `reboot` for machines vs `restart` for
   software, concrete host/environment names over generic `environment` / `persistent host` / `disposable environment`).
   Also catch code-only internals that should never reach a user: `structured launch`, `before launch kinds`,
   `connection actor`, `install identity` / `host installation`, `in this helm's state`, `conversation reporting`,
   `recorded permission`, and raw stream/lock fault internals.
2. **Spec-dumped caveat walls** — reject help text and tooltips that dump PR-by-PR edge-case lists or enumerate every
   launch verb, menu entry, or rare corner case inline (e.g. listing
   `New, Clone, Restart with, Replace with, Replace as guarded instead` inside a settings description, or explaining CLI
   flag/profile mechanics inside a permission tooltip). Help text should explain what the control does for the user and
   any genuinely important risk or tradeoff in one or two plain sentences.
3. **AI / robotic phrasing** — rewrite stiff passive voice (`whether it was attached cannot be told`,
   `so it did not take effect`, `could not be addressed`, `what is known of how it ended`), semicolon-chained clauses in
   short tooltips/notices/errors (`This host runs X; this helm runs Y; update optional; click to update`), awkward
   personification (`Unsaved changes ask first.`, `it needs an intentional restart`, `while it waited for its turn`),
   redundant self-reference (`Shows previously shown announcements again`), and filler roadmap hedging
   (`will improve in future releases`).
4. **Tooltip and composed-string hygiene** — strip redundant `"Label: ..."` prefixes on buttons that already display
   that label (`Cancel: keep the tab open`, `Dismiss: hide this notice`, `Reconnect: attach this terminal again`) and
   repetitive `"; Save applies it"` tails when a form footer already states save behavior. Read how composed strings are
   assembled in context to catch double colons (`... : ... : ...`), trailing periods before appended `: {error}` (`.:`),
   lowercase standalone errors, and broken articles or plurals (`a effort`, `a a PNG`).
5. **Surface accuracy on shared UI** — check every surface where a shared string can appear. Catch mismatches such as
   saying `"this terminal"` on an Antigravity (Farhelm) session, `"A new sandbox..."` or `"Sandbox port"` on a Podman
   container, `"on this host"` inside a recipe editor, `"change nothing on this host"` when creating a new sandbox, or
   `"in YOLO mode (YOLO)"`.
6. **Preserving real safety, accuracy, and spec alignment** — tightening prose must never soften or drop a real
   security, billing, or data-loss warning (folder trust running repo hooks/commands, Claude's `~/.claude.json` exit
   race, YOLO skipping safety checks, 127.0.0.1 cross-port tunnel cookie sharing, permanent deletion of uncommitted work
   or whole sandboxes/containers, withdrawn update manual recovery, or ambiguous upload/reconnect outcomes that must not
   guess success or failure). Preserve `{placeholder}` semantics. If a wording fix touches a phrase quoted verbatim in a
   spec rule (`R-XXXXX`), flag the rule ID so the caller updates matching spec prose in lockstep (or blocks if changing
   the wording would alter a category 1 or 2 rule under `.agents/spec-compliance-review.md`, "Rules that need the
   maintainer").

## Output format and acting on findings

The reviewer writes its result to the named scratch file (and returns a short summary in its final reply):

- Either `Clean — no user-facing wording issues.`
- Or a list of concrete findings, each with:
  - **Location**: `path:line` and UI surface (e.g. `Settings -> Agents -> Claude -> Folder trust`)
  - **Before**: exact current string
  - **After**: proposed replacement (preserving all `{placeholders}` and factual meaning)
  - **Why**: one line naming the rule or failure mode (and `spec: R-XXXXX` if a nearby spec rule quotes the wording)

The calling agent reviews each finding, folds accepted fixes into the owning commit/PR (in a plan, amending the owning
PR rather than adding a fixup commit on top), updates any affected hardcoded-string unit tests (and GUI goldens if
rendered scenes changed), and verifies:

- affected tests pass;
- if only UI copy and tests changed (no behavior, routing, or spec meaning), a spec-compliance review already done at
  step 11 needs no rerun (close locally under Tier 0 of `.agents/spec-compliance-review.md`, "Repeating a review"); if
  matching spec prose was also updated, follow `.agents/spec-compliance-review.md`, "Repeating a review" (Tier 0 for
  verbatim quote alignment with unchanged meaning, or Tier 1b `--since` if any rule's scope changed);
- in a plan, report the user-facing text review outcome in the delivery report (e.g. "clean", "N wording fixes applied",
  or "skipped — no user-facing text changed").
