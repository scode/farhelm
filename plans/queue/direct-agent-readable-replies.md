# Make direct-agent replies and paths easy to read

A directly integrated agent's reply shows raw Markdown for quotes, italics and links, and long paths fill whole lines in
attachments, tool titles and replies. Draw the Markdown and shorten the paths without hiding where a link goes.

This plan runs after `direct-agent-turn-layout.md` has landed. Build on its rows and its screenshot scenes.

## What was asked

The TODO.md entry this plan covers:

> **Make direct-agent replies and paths easy to read.** After the layout work, shorten repeated paths and present
> Markdown links and quotes clearly. Compare with the mock and preserve link safety and copying.

The effort brief adds, under "Formatted replies and paths":

> - In the attachment row, tool title and reply, shorten long paths in the middle to keep the filename visible. Preserve
>   the full text on expansion. Don't infer that a relative path and a file URI refer to the same file.
> - Show Markdown quotes, emphasis, code and links readably, including the agent's quoted interpretation of a recording.
>   A compact label can disclose the full target. It can't open a hidden destination. Keep `file://` links inert.
>   Preserve existing checks on fully displayed web addresses and file paths, escaping and copy of visible text
>   (R-Z6HX9). Keep approval details exact throughout.

The maintainer settled (2026-12-21) that a shortened path, like a link's label, opens nothing on the first click. That
click shows the line in full, and the full path is then the link.

## Visual target and comparison

The target is the animated turn, frozen in `docs/design/direct-agent-turn/` (published at
https://snippets.scode.org/s/agent-turn/). Run its `capture.ts` for the reference frames at two pane widths. Read
`efforts/direct-agent-experience.md` in full before starting. Its decisions win over the picture.

These differences from the target are expected. Don't "correct" them:

- Antigravity leaves a command without a confirmed exit status open with the existing preview, and has no pinned
  children.
- Diffs show changed lines only, without context or line numbers (R-BGGMT).
- Times keep Farhelm's own forms (R-3WY57): `m:ss` for durations and `now`, `<1m`, `3m` for reply ages. A folded group
  of reads and searches has no timer.
- The header names the current operation, where the picture says "Working" and repeats the operation below the log.
- The completion row carries no count of changed files. Farhelm writes no summaries.
- Farhelm's own status line and voice controls keep their content. The hold hint stays "Keep holding and press any other
  key to cancel.", centered below the microphone row. There is no amber or green frame around the pane while recording.
  The status above the composer carries the state (R-EF4P7).

For each PR that changes what the pane draws, capture the affected scenes before and after and put them beside the
matching reference frames at comparable widths, in a normal window and at 720×560, in both appearances. Look at them for
hierarchy, contrast, spacing and density, and correct what doesn't match before finishing the PR. Give the review gate
the same images and ask it for discrepancies. An updated baseline or a passing layout test proves nothing about
fidelity.

Then exercise the transitions in the real app: a reply streaming in, completion, reconnect, and opening and closing a
line. Use `scripts/gui-agent.py` (`docs/gui-agent.md`) and the scripted ACP agent, `farhelm-fixtures fake-acp`, and
watch for jumps, clipping and controls covering the conversation. Start it the way
`crates/farhelm/tests/e2e/direct_agents.rs` does: a launch wrapper prefix running a script that ignores its arguments
and execs `fake-acp`. Never launch Antigravity (ACP) without that wrapper, since a plain start runs the real `agy` and
can spend vendor turns. The fake has no reads, searches or ordinary failed commands. The scenes cover those. Add nothing
to the fake or the script for them. Don't open a real microphone. That check is for macOS and goes in the report as one
for the maintainer.

The report says what was compared, names the scenes and where their pictures are stored, and lists the deliberate
differences. Don't wait for a visual sign-off. The maintainer looks at the combined result once all three pieces of this
phase have landed.

## Acceptance criteria

- Block quotes have a quiet rule and no `>` markers, nested ones included. `*x*` and `_x_` are italic. Words like
  `snake_case` and `2 * 3 * 4` are left alone. Headings, bold and code look as they do today.
- `[label](target)` shows the label, styled as a link. When the label is the target itself, it is the ordinary link it
  is today. An unfinished link in a streaming reply shows as typed until it closes.
- A long path in an attachment row, a folded tool title or a reply is shortened in the middle, keeping its start and the
  whole file name. The file name stays visible in a tool title in the narrow scene, beside the title's word, stat and
  time.
- Clicking a link's label or a shortened path opens nothing, whatever modifier is held. It shows that line in full, with
  the target spelled out after the label. Clicking the line anywhere that isn't a live link, its label included, closes
  it again. A web address or path shown in full works as it does now, with the same checks and displays. `file://`
  addresses never open.
- Whatever link lands under the pointer when a line opens or closes can't be clicked until the pointer moves. A click
  there does nothing and shows nothing. So a double-click on a label or shortened path never opens a target. Test both
  directions with a link landing under the pointer. Links that scrolling or new output bring there work as today.
- Assistive technology gets a label's target and a shortened path in full.
- Copying gives the line as drawn: a shortened path with its `…`, a label without its target, a quote without its rule
  or `>`. What copying gives past the pane's edge stays as the layout plan leaves it, with paths shortened. Escaping
  covers labels and targets.
- The permission request above the editor, everything inside open tool output, fenced code, prompt text, thoughts,
  notices, the line an answered request leaves and, if that work has landed, the path inside an opened voice prompt stay
  exact, never shortened.

## Decisions already made

- **When to shorten.** A path over a fixed number of characters is cut to about that length, at `/` boundaries where
  possible, with `…` for the middle. Pick the number from the narrow scene, probably in the high 30s, and log it as a
  DECISION. It doesn't depend on the pane's width, so resizing never changes the text, a selection or what a copy holds.
  A file name longer than the limit is kept whole. The sticky header is unchanged.
- **What counts as a path.** Whatever the terminal's printed-path rule already finds in the line, a link target, or an
  attachment. Nothing is resolved or compared. A relative path and a `file://` address that look alike stay two texts. A
  path that contains or touches a visible escape is never shortened (R-TVR0D).
- **What stays plain.** Nothing that contains or touches a label or a shortened path is a link. A spelled-out target is
  a link only if the terminal's rules recognize all of it, apart from a `:line` suffix. Otherwise it's plain text.
- **Farhelm's own characters stay apart from the agent's.** The separator before a target is an app word in the
  sentence, the host-text element does the shortening and draws its `…`, and both are styled apart from the agent's text
  (R-N9C6S). The accessible name gives the full path, and a label's target. The shortened spelling is never the value
  checked, opened or saved (R-3K9DF).
- **Each line opens on its own, through the existing folds.** Opening one leaves other lines alone, except identical
  ones. Key it by the line's source text, which needs no counters and survives a reattach. A line still being written
  goes back to short when it grows. A tool title is shown in full when its row is open, with no second control.
- **Supported syntax is small.** Links are `[label](target)` with no title, no nested brackets and no spaces or `<...>`
  in the target. Emphasis starts and ends at word boundaries. Styles are flags on a run, so `**[label](url)**` works
  without a tree. Link titles, images, tables, footnotes, reference links and HTML show as written, as today.
- **For Codex app-server and the Claude Agent SDK nothing changes.** Both send reply text as Markdown and go through the
  same rows.

## Implementation outline

Two PRs, mainly in `crates/gui/farhelm-gui/src/direct_agent/`, with the italic style in `src/host_text.rs` (components
module) and the scenes in `src/goldens/`.

1. **`01-markdown`.** Extend the reply parser in `transcript.rs` (`reply_into`, `spans`), which handles headings,
   fences, bold and code, with quotes, italics and inline links. Add link spans and their closed and open forms, and the
   line's fold key. Name a label's target to assistive technology. Teach `links.rs` that a label is a control that opens
   the line, never a link target. Make the label, quote and italic parts of the rule edits.
2. **`02-paths`.** Shorten paths in the three places, before the text is escaped, using the same closed and open forms
   and the terminal's path rule from `farhelm_grid_model::text_links`. No existing shortening helper knows `/`, so this
   is one small new function. Extend the scenes with a quote, a link closed and open, and a long path in each place.
   Make the path parts of the rule edits. Remove the TODO entry.

Extending the parser of about 40 lines is less than taking on the `markdown` crate that the UI kit already brings into
the build. Used line by line, that crate would need a mapping back to spans, a list of switched-off syntax and different
escape handling. If the work turns out to need full CommonMark rules, use the crate per line instead of growing the
parser, after the scope reassessment below. Correct the module docs in `links.rs` ("no label can differ from its
target") the "Markdown" section of `transcript.rs` and, in `02-paths`, the docs in `host_text.rs` that say only an
abbreviated identity is named differently. Cite R-Z6HX9.

## The effort

- Leave the effort brief to plan review: its `Status:`, direction, decisions,
  `## Review of direct-agent-readable-replies` and any new TODOs. Don't edit it at all. In the delivery report, reassess
  the effort: what this work showed, and how much to take on next or whether to stop.
- Say in the report what would change when this is applied to
  [Codex app-server](https://developers.openai.com/codex/app-server/) and the
  [Claude Agent SDK](https://code.claude.com/docs/en/agent-sdk/typescript). The expected answer is below under
  "Decisions already made".
- Out of scope: direct Codex or Claude Code integration, child conversation history, pinned children, and summaries
  written by Farhelm or another model. Combining the three pieces and showing them to the maintainer comes after.

## Scope reassessment

Before building a substantial departure from the outline above, have a fresh-context sub-agent at your own model and
effort review it. Give it the request, the decisions, the outline, the current diff and the proposed departure: what
changed, why it's necessary and which simpler alternative you ruled out. A new parser, registry, recovery protocol or
compatibility layer can signal one, and so can a mechanism that repeats an existing one or a generalization the outline
didn't plan. A second corrective review of the same component also calls for reassessing whether the component is needed
before another repair round. The charter, in full:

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

A close reuse-versus-duplication call within the agreed scope is yours to decide after that review. Log it as DECISION.
Sub-agents get bounded units within the outline. One that finds it needs an unplanned mechanism leaves that part out and
says so in its report.

## Running this plan

- **Checkout first.** This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or
  jj workspace containing your working directory. Confirm that one of its remotes points there before anything else. If
  not, stop, write nothing (no log either) and say the plan has to start from a checkout of the project. Every path here
  is relative to that checkout's root.
- **Log and resume.** The working log is `log.md` in the plan's record, `plan/direct-agent-readable-replies`, whose
  directory `cargo xtask records path plan/direct-agent-readable-replies` prints after you claim the plan
  (`plans/.agents/outside-files.md`). Invoke the `agent-resumeable` skill with that file. If it exists, read all of it
  and carry on from there, checking it against the open PRs and VCS state. If it doesn't, this is a fresh start.
- **No weaker delegates.** Never send a unit of this work to a weaker model or lower effort than your own, and never
  invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`. If galaxy-brain is already active, this plan is
  the instruction to stop it. Sub-agents at your own model and effort are fine where they would finish sooner at the
  same quality. Give concurrent ones separate worktrees or jj workspaces if they could conflict, and merge the results
  yourself. The sub-agents that `plans/AGENTS.md`, "Sub-agents this file requires", lists are exempt from this
  paragraph: the resume check, the cold reads, the spec-compliance review and the user-facing text review. So is the
  review gate below. Launch a model your harness lacks through `scode-harness-shellout`.
- **PRs.** Build a linear stack with the `jjstack` skill on `main@origin`, or on this plan's own open PRs when resuming,
  per `plans/.agents/executing.md`, "Executing one plan". Never build on another plan's PRs. Bookmarks are
  `plan/direct-agent-readable-replies/<nn>-<short-name>`. PRs stay drafts. Never mark one ready and never merge. Correct
  a PR by restructuring it, not by adding a fix on top. Code added in one PR and deleted in a later one means the stack
  is shaped wrong. Commit messages, changelog fragments and validation follow `AGENTS.md`, "Conventional Commits",
  "Changelog fragments" and "Tests and validation".
- **Review gate.** Before finishing any PR, have its changes reviewed by a single fresh-context agent on Claude Opus 5.6
  at high effort. This is a demand for that model and effort. The prompt names the checkout root, the commit range and a
  findings file, and carries this charter: review the changes for general correctness (bugs, unhandled cases, broken
  invariants, wrong behavior against this plan's acceptance criteria), design (whether the shape of the change fits the
  codebase and the goal, and whether a simpler shape would) and idiomatic code for the languages involved; report
  findings to the named file, most severe first, with the file, the quoted code, what is wrong and the smallest fix;
  edit nothing and touch no VCS state. For changed tests, also give it the full text of `.agents/test-authoring.md`.
  Address the findings before moving on.
- **Resource watchdog.** Right after opening the log and before the first sub-agent, start the watchdog that ships with
  the `scode-build-goal` skill (`scripts/watchdog` beside its `SKILL.md`, symlinks resolved). Follow that skill's
  "Resource watchdog" section for running it under your harness, proving it works on throwaway status files first,
  acting on shortages and stale heartbeats, and the fallback. The status file is
  `farhelm-plan-direct-agent-readable-replies-watchdog.json` in the parent directory of this checkout, never in the
  record. Watch the checkout root, the home directory, `/tmp`, the status file's directory, your scratch directory and
  any build directory you create elsewhere, every 60 seconds at the default alert levels. On a shortage, stop launching
  work, free what this run owns and wait for `check` to pass. Run `check` before each launch. Record the handles in the
  log and stop the monitors at the end.
- **Decisions.** Log major design choices as they happen, labeled DECISION, with the alternatives. Routine forks within
  the scope are yours to settle.
- **Never ask in conversation.** Nobody is watching. Ask the maintainer nothing there, not even an optional question or
  an offer. Decide a fork and log it, or block. Put things worth knowing and possible follow-ups in the report. A
  material scope expansion, a weakened guarantee, a missing required behavior or an unapproved rule change that needs
  the maintainer is a block per `plans/.agents/executing.md`, "Executing one plan", step 10. A review finding or a log
  entry never authorizes one.
- **Off limits.** Never edit `plans/`, the docs pages under `website/src/content/docs/` or `scripts/docs-shots/`. Leave
  a short pointer in `website/docs-notes.d/` only for a gotcha the diff and `CONTRACT/` would hide. Never touch the live
  install.

## Done

Every PR exists as an open draft in one linear stack that together meets the acceptance criteria, each has passed its
review gate, and the latest `## Decisions` entry, if any, is satisfied. The last code PR removes the TODO entry this
plan covers. Merging isn't part of it.

## Effort

`efforts/direct-agent-experience.md`

## Spec compliance

Lists from the planning review. Each edit under "Must change" is a step of the PR it names, made with the code that
makes the old text false. New wording may be adjusted to what gets built if the promise stays the same. The review runs
again per `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, and `.agents/spec-compliance-review.md`,
"Repeating a review". A rule change that isn't listed here and needs the maintainer is a block. Each PR edits the part
its behavior changes: labels, quotes and italics in `01-markdown`, shortened paths in `02-paths`. The rules must be true
after each. The layout plan lands first and rewords parts of R-Z6HX9, R-F20D9, R-NZ6AQ and R-NFHM0. Apply these edits to
its text and keep what it added. In edits 1 to 4, `01-markdown` leaves out every mention of shortened paths and
attachment rows, and `02-paths` adds them.

### Must honor

- R-N40W8: the ask bar shows the exact command, path or diff, never shortened or read as Markdown.
- R-BGGMT, R-F20D9: an open body shows retained paths, output and diffs as they are. The line an answered request leaves
  stays exact too.
- R-TVR0D, R-07RYQ, R-67S0N, R-N9C6S: labels, targets, quotes and accessible names are escaped, nothing touching an
  escape links, and agent text meets Farhelm's words only through a host sentence.
- R-017WP, R-2F1VQ: `file://` and other schemes never open, download or count as paths.
- R-F53V8, R-M5XPE, R-XH6XQ: a path shown in full transfers only after its own check and a visible disclosure.
- R-2VP7A: an address opens without a hover only because all of it is on screen.
- R-EAST9, R-47Y29, R-99F5K: a remote loopback address revealed by opening a line still needs its host-and-port hover.
- R-Y6G4A, R-CEG08: a drag from a label or shortened path selects rows. The opening click goes through the shared
  filter.
- R-P2FZ3, R-Q76YA, R-9AFFA: an opened line stays open unless it's still being written. Opening one, or an identical one
  above the viewport, keeps the reader's place. Row reuse takes the open state into account. It adds nothing to
  `↓ N new lines`, and unchanged rows keep their cached sentence and links while a reply streams.
- R-NZ6AQ, R-KB6F9: opening or closing a line drops the selection. Copies go through the counted clipboard write.
- R-4J7VJ, R-NJES0: a line that opens on click has hover text saying what the click does.
- R-NGDBY, R-1A6GH: reuse the terminal's recognizer. A line past its length limit has no links and isn't shortened.
- R-ZXHK1: the quote rule and link color come from existing theme tokens.
- R-F53V8: a label or shortened path gets no hover check and doesn't look like a checked file.
- R-FAJVX, R-7RPY1, R-PKRA3, R-F4JWS, R-T3YQ8: an opened line's own help never covers or replaces a live link's display.
- R-BHA03, R-V21EK, R-3K9DF: label, target and text keep the one escaping element. The test for touching an escape runs
  over the whole row.
- R-R6TZG: full targets and paths reach assistive technology.
- R-VE9DD: tests of wrapping and of what lands under the pointer use the real text system.
- R-48XTJ, R-K9N6P: no harness branch.

### Must change

**1. R-Z6HX9, `CONTRACT/direct-agents.md`.** The label half follows from the brief. The maintainer confirmed the
shortened-path half (2026-12-21).

Summary, insert after "whatever the terminals' web link choice" (which now ends a sentence):

> A link label that differs from its target and a shortened path open nothing: a click only opens or closes that line's
> full text.

At the end of the summary, where the layout plan's text says a cut row copies its whole line, add in `02-paths`: "with
long paths as shortened". Add the same to its sentence in the detail.

Detail, current:

> Headings, emphasis and code blocks are styled within the monospace grid, and web links and file paths are clickable.

New:

> Headings, emphasis, quotes and code blocks are styled within the monospace grid, and web links and file paths are
> clickable.

Detail, current:

> the gutter is never copied.

New (the layout plan makes this a sentence of its own):

> the gutter and a quote's rule are never copied.

Detail, new paragraphs after the first, the first in `01-markdown` and the second in `02-paths`:

> A simple Markdown link, `[label](target)`, shows only its label, unless the label is the target itself. Other link
> syntax shows as written. Clicking a label, with any modifier, only opens the line's full text, with each target
> spelled out after its label. Clicking the line again anywhere but on a live link closes it. The line stays open
> through updates and reattachment, except that one still being written closes when it grows. What opening or closing a
> line brings under the pointer can't be clicked until the pointer moves. Assistive technology gets a label's target
> with the label. A web address or path shown in full follows the rules below. A `file://` address never opens, and
> Farhelm never treats it as the same file as a path.
>
> A long path in a reply, an attachment row or a folded tool title is shortened in the middle, keeping the whole file
> name. A click on it opens its line's full text as a label's does, and in a tool title opens the row. Assistive
> technology gets the full path. Nothing else is shortened: not fenced code, open tool output, prompt text, thoughts,
> notices, a permission request (R-N40W8) or the line an answered one leaves, nor a path with a visible escape.

Detail, current:

> A file path is checked on the session's host and disclosed, clicked, refused, saved and copied exactly as a printed
> path in a terminal is.

New:

> A file path shown in full is checked on the session's host and disclosed, clicked, refused, saved and copied exactly
> as a printed path in a terminal is.

**2. R-NFHM0, `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`.** Follows from 1.

Summary, current:

> match links across styled host text (excluding escapes and ambiguous fragments)

New:

> match links across styled host text (excluding escapes, ambiguous fragments and anything touching a label or shortened
> path)

Detail, current:

> and one that moved under the pointer gains them (R-Q76YA's scrolling is untouched)

New:

> and one that moved under the pointer gains them, unless opening or closing a line put it there (R-Q76YA's scrolling is
> untouched)

Detail, new, after the first paragraph:

> A label that differs from its target and a shortened path are controls that open the line, never link targets. No
> match may contain or touch one, so a shortened path's visible tail is never read as a path of its own. A target
> spelled out in an opened line is a link only if the recognizer accepts all of it, apart from a `:line` suffix. Opening
> or closing a line holds back whatever link lands under the pointer until the pointer moves: no hover and no check, and
> a click there does nothing, without a refusal. Rebuilding the row doesn't end this hold, and neither does a key press.
> Otherwise, in an opened line, a click on a live link belongs to the link and a click anywhere else closes the line.

**3. R-W4Y0S, same file.** Follows directly.

Summary, current:

> Manual folds and full-body expansion survive updates and reattachment.

New:

> Manual folds, full-body expansion and lines opened to their full text survive updates and reattachment (a line still
> being written closes when it grows).

Detail, new, after the paragraph that starts "Remember full-body expansion separately":

> A reply line or attachment row opened to its full text (R-Z6HX9) has a fold of its own, keyed by its source text.
> Identical lines open together. A line still being written has a new key when it grows, so it goes back to short. A
> tool title has no such fold. It follows its drawer.

**4. R-7Q1B1, same file.** Follows directly.

Summary, current:

> Fold rows, group headers, body toggles and the surface handle are not tab stops.

New:

> Fold rows, group headers, body toggles, labels and shortened paths, and the surface handle are not tab stops.

Detail, current:

> Drawer folds, exploration group headers and the `… N more lines` expansion and collapse controls are click-only, with
> hover help.

New:

> Drawer folds, exploration group headers, the `… N more lines` expansion and collapse controls and the lines a label or
> shortened path opens are click-only, with hover help.

**5. R-F20D9, detail, `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`** (`02-paths`). Follows directly. Where the
layout plan's text says a folded thought, call or group takes one line cut with `…`, add:

> Long paths in a folded tool title are shortened first (R-Z6HX9).

**6. R-NZ6AQ, detail, `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`** (`02-paths`). Follows directly. Where the
layout plan's text says a cut row copies its whole sentence "without the `…`", write:

> without the edge's `…` and with long paths as shortened (R-Z6HX9).

**7. R-3K9DF, detail, `crates/gui/farhelm-gui/src/components/CONTRACT.md`** (`02-paths`). Follows directly.

Current:

> the same string except for an abbreviated identity)

New:

> the same string except for an abbreviated identity or a shortened path, which are named in full)

Record the answer to 1 in `spec-lore/HISTORY.md` beside the 2026-12-08 and 2026-12-10 entries for R-Z6HX9, and one entry
for R-NFHM0 and R-W4Y0S in the module's history. Edit 7 gets an entry in
`spec-lore/crates/gui/farhelm-gui/src/components/HISTORY.md`. Add the new tests to `enforced_by`.

### Concerns

Trust decisions: yes. This changes which click may open an address or start a download, under R-Z6HX9, R-EAST9, R-47Y29
and the rules in `CONTRACT/file-links.md` and `CONTRACT/terminal-links.md`. All others are "no": the parsing and folds
are in the app's memory, and no message, stored format, CLI, installer or harness branch changes.

## Release note

No release note needed.
