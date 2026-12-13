### What this was about

A file path an agent printed on a line of its own, such as `~/.local/share/videos/projects/demo/revisions/004/demo.mp4`,
did nothing on hover or click. There were two separate causes, and you asked for both to be fixed.

The first was in terminal sessions only: how Farhelm rebuilds a path that a program broke across two terminal lines.
When the upper line fills the terminal's width, Farhelm joins its last word with the first word of the next line. A TUI
that wraps its own prose also fills lines to the edge, so a line ending in a sentence (`… render.py.`) or a label
(`video/mp4:`) was joined with the standalone path below it, and so was a path with another `~/` path or a drawn divider
line below it. The joined string matched no file, so the real path could not be hovered or clicked.

The second affected terminals and agent replies alike: files over the 100 MB download limit. The host reports such a
file as too large, but Farhelm treated that answer like a missing file and showed nothing on hover, so a path to a file
that plainly exists looked broken.

At planning you approved the new wording of three rules: the cut-path rule (R-1TGWM: the upper line must end in a whole
path with no trailing sentence or label punctuation, and the lower line must not start a new `~/` path or a divider),
the file-hover rule (R-F53V8: a file over the limit gets a card that cannot be clicked, every other path that cannot be
downloaded stays silent) and the card's layout (R-PEJ30). You also approved the card's design: name, `host:directory`,
then the size in red with `too large to download (100 MB limit)`, with no underline, no pointing hand, and a click that
does nothing. The 100 MB limit itself is unchanged.

### Things you should know

- I added "or `:line` location" to your approved cut-path wording, so the clause reads "with no trailing sentence or
  label punctuation or `:line` location". The plan's own acceptance criterion (the path must reach the end of the line
  whole) already refuses a line ending in a location like `render.py:12`, and the spec-compliance review found that your
  wording alone still promised that join. The review judged the addition did not need you, since it only states the
  settled criterion and makes recognition more conservative. The spec history entry says I added it.
- A path a program cut right after a `.`, another sentence mark or a colon is no longer joined, because such a line
  reads as finished. Examples are `demo.` at the end of one line with `mp4` on the next, or a file name containing a
  timestamp like `2026-12-12T10:30` cut after `T10:`. Such a path now shows no card and cannot be clicked, since neither
  half matches a file. Paths cut before a slash or before a hidden name's dot still join.
- A divider is three or more characters in a row from Unicode's box-drawing and block characters plus the ASCII `-`,
  `=`, `_`, `*` and `~`. The threshold is three because a real file name can start with one or two dashes or
  underscores. A name cut just before a run like `---` no longer joins; the review found no realistic file name that
  this breaks.
- On a file over the limit, a click does nothing with any modifier, including Cmd-click (open) and Shift-Cmd-click
  (copy), and no "not visible" or "cannot copy" message appears when its card is clipped or covered, since there is no
  action to refuse. With text selected, Shift-Cmd-click keeps the selection, and Shift extends it as it does on any
  text.
- The card's size color follows the host's own too-large answer rather than a second size threshold in the client, so a
  file of exactly 100,000,000 bytes is still shown in amber, the 10–100 MB color, matching what a download would do.
- The code review of #5389 caught a regression before it landed. When a file's card would open right under the pointer,
  Farhelm holds it back until the pointer moves. For a file over the limit, if new output then replaced that path while
  the pointer rested, the next path under it got no card until the pointer moved. Fixed, with a test.
- Besides the planned rewording of the held-back card rule (R-8CCXS), which now names the silent exception for files
  over the limit, one rule outside the plan's list was reworded to stay true: the clipped-card copy rule (R-NY7J3) now
  covers "a copy refused for a clipped or covered disclosure".
- The terminal module's spec is now over its size limits: its internals file by under 0.5 KB, its contract summaries by
  under 0.1 KB. I recorded both in the module's manifest as known overages, left for a future spec cleanup, rather than
  trimming unrelated rules. Nothing is needed from you unless you want that cleanup scheduled.
- The approved release note says standalone paths stay clickable "next to dividers or other paths". That overstates it
  slightly: a path below another absolute path, or above an em-dash or spaced rule, still joins (see the open
  questions). The curator should narrow it to "next to box-drawing or ASCII divider lines or other `~/` paths", as
  #5378's changelog fragment already says. Each PR also has its own changelog fragment, as the changelog rules require;
  both say they belong with the plan's combined note, so curation should merge them rather than list three entries.

### Open questions and possible follow-ups

- Two absolute paths on consecutive lines still join into one bogus path, for example two long absolute paths such as
  `/srv/media/…/demo.mp4`, one per line, on an 80-column terminal. Only a lower line starting with `~/` is refused,
  because a lower line starting with `/` cannot be told apart from a path a program broke just before a slash. Fixing it
  would need a further heuristic (for example refusing when the upper path already ends in a file extension and the
  lower one is a complete absolute path) and a change to R-1TGWM's wording. Recommendation: no follow-up now; ask for
  one if you see it in practice.
- Some divider lines still join a path above: em-dash rules (`———`), `⎯` rules, spaced rules (`- - -`), and
  one-character lines such as a box border `│` or a Markdown bullet `-`/`*` under hard-wrapped prose. The one-character
  cases predate this plan. Recommendation: add the em-dash and `⎯` characters to the divider set as a small follow-up,
  which fits the current rule wording; leave the spaced and one-character cases unless they show up, because refusing
  them needs new R-1TGWM wording.
- The trust rule that clicking a disclosed terminal file path transfers that file (R-XH6XQ) now reads wider than the
  behavior, since a file over the limit has a card but its click does nothing. The review judged it still complies,
  because the hover rule it builds on names the exception, and left it alone because you confirmed it as a trust rule.
  Suggested wording: "clicking a disclosed downloadable terminal file path …". Recommendation: a small spec follow-up;
  ask for one if you agree.
- The product rule for cut paths (R-1TGWM) lists fewer exclusions than the module rule and the code. Both of these
  predate this plan: soft-wrapped lines never take part, and a lower line starting with `,`, `;`, `!`, `?` or `:` is
  never a continuation. Closing the gap would append "soft-wrapped rows never take part" and "a next row starting with
  `,`, `;`, `!`, `?` or `:` is never a continuation" to wording you approved. Recommendation: approve it as a
  wording-only follow-up; it changes no behavior.
- Present before this plan and not changed by it: after a refused click, or while a web link's card is held back, only a
  pointer move ends the wait, so a new file path printed under a resting pointer gets no card until the pointer moves.
  Recommendation: no follow-up unless you hit it; a small pointer move recovers.
- `scripts/spec-for check` currently fails on main with one error: the `spec-text-accuracy` plan's report cites a rule
  (R-D550Q) that its own unlanded stack adds. It predates this stack and should clear when that plan lands.

### PRs

- #5378 (PR 01) `fix: stop joining standalone file paths with their neighbors`: the cut-path join refuses a line ending
  in punctuation, a location or a label, and a lower line that starts a new `~/` path or a divider.
- #5389 (PR 02) `feat: show a card for file paths too large to download`: the non-clickable card for files over the
  limit, in terminals and agent replies, with the docs page and the TODO entry removal.

### Checks

Run:

- Cut-path tests, grid model: `cargo nextest run -p farhelm-grid-model` through the recorder, 127 of 127 passed (run
  2f2eff12-cbb6-4cf7-93e1-c22326501160, after the review fixes; an earlier run, 120ae1a5-2921-4178-ae45-c401efce2880,
  also passed). A later comment-only rewrap was followed by the crate's path tests, 24 of 24.
- File-link and agent-reply tests, GUI:
  `cargo nextest run -p farhelm-gui --lib -E 'test(/terminal::/) | test(/direct_agent::/)'` through the recorder, 611 of
  611 passed on the final #5389 (run ee4d8c12-a752-4f89-9062-3cdbfcbc3144). The whole GUI library passed earlier in
  #5389's work, 4014 passed and 4 skipped (run e9a43a56-744f-4408-ae79-44ce541fc217); the later changes were confined to
  the file-link modules the targeted run covers.
- One earlier #5389 run failed on a bug in a new test itself, not the product (run 10d60223-2746-4c7f-9efc-0e6c9d73796b,
  kept); fixed before the passing runs.
- Mutation checks: each new condition in both PRs was removed in turn and a new test failed (recorder run
  88875e7a-3e3f-4194-bf03-c250a73cd400 for #5389's review fixes, plus throwaway copies by the reviewers).
- `cargo fmt --check`, `cargo clippy -D warnings` on both crates, dprint on the changed Markdown,
  `releasing/check-changelog.py format` and `scripts/check-test-sleeps.py`: clean.
- `scripts/spec-for check` on the rebased stack: one error, the `spec-text-accuracy` report already on main (see the
  open questions); no error or warning from this stack.

Skipped:

- No runtime tests after rebasing onto main: main gained only spec manifests, the spec routing tool and plan
  bookkeeping, none of which the stack's code depends on.
- The golden screenshots were left alone, as the plan decided; the new red tier is covered by unit and GUI tests.
- No docs preview was started (unattended run); the changed page is `using/work-in-a-session`.

### Review gate

Each PR had a high-effort Opus code review, and #5389's fixes had a second look. #5378: no high findings, one medium
(the consecutive absolute paths above, left as an open question) and minor ones, all fixed. #5389: no high or medium
findings; three low ones (the held-back regression above, a missing clipped-click test for agent replies, a test message
that overstated what the selection does) and nits, all fixed; the second look found two nits, both fixed. The
spec-compliance review ran on each PR before its first push and again after each round of fixes, and on the whole
rebased stack before delivery, which found nothing needing a change or a decision from you. Its informational items are
the R-XH6XQ wording and the cut-path rule gap, both in the open questions.

### Landing

#### What landed with it

This plan was the only one in its round. Since the stack was based, main had gained the spec-text-accuracy plan, which
corrects spec rule text and code comments and rewords one command-line refusal, plus queue bookkeeping. A separate
reviewer and I each read both changes against each other and found no interaction:

- spec-text-accuracy changed no file-link, terminal, agent-reply or path-joining code or rule. None of the rules this
  plan edits or cites was changed, renamed or retired.
- Both edit the "Work in a session" docs page, in different sections: this plan the file-download paragraph,
  spec-text-accuracy the `/model` and `/effort` bullet. Both also add entries to the spec history, in different
  sections. Neither contradicts the other.

The stack rebased without conflicts.

#### Fixes made at landing

None.

#### Review

Two spec-compliance reviewers split the rules between them, and both found everything compliant. Every rule wording you
approved went in as approved. The executor's added "or `:line` location" in the cut-path rule states the plan's own
acceptance criterion, and the spec history says so. The two edits outside the plan's list are harmless: the clipped-card
copy rule (R-NY7J3), whose summary now matches its own detail, and two small file-size allowances in the terminal
module's spec, as the report says. The reviewers also checked the new card's premise against the host: a file is
reported as too large only once the host has opened it for reading and found a regular file. So the card never shows for
a file the session's account cannot read.

On the report's open question about the trust rule for clicking a disclosed terminal file path (R-XH6XQ), the lead
reviewer judged that it needs no rewording: the exception is stated where it applies, in the hover rule R-F53V8, and the
general rule about reading rules as describing ordinary operation covers the rest. Rewording it remains your call.

#### Possible follow-ups

The report's open questions stand, except the last: the `spec-for check` error it describes cleared when the
spec-text-accuracy plan landed, and the check now reports no errors. The reviewers add these. None of them blocks
anything:

- The terminal color rule's summary (R-QYD9H) still says exact byte thresholds set the size color. Its detail now says
  the red tier comes from the host's too-large answer. The result is the same, since the host answers too large exactly
  above 100,000,000 bytes, so this is wording only.
- A host-side test could pin that an unreadable file over 100 MB is reported as not readable rather than too large.
  Today only the order of the host's checks guarantees that.

#### Checks

The checks ran at the rebased tip (`02e4fe60`), and main matches that tip outside `plans/`.

Run locally:

- `python3 -B scripts/spec-for check`: 0 errors and 238 warnings, the same warning count as main has without this plan.
- `cargo fmt --all -- --check`, `dprint check` on every changed Markdown, MDX and TOML file,
  `python3 releasing/check-changelog.py format`, `python3 -B scripts/check-test-sleeps.py` and
  `python3 scripts/check-agents-md.py`: all passed. The instructions check reported only the warnings main already has.
- The desktop app's screenshot goldens (`python3 scripts/check-gui-goldens.py --jobs 2`, through the recorder): run
  `1d82fd4b-967d-41fc-b43e-b8ddab8ebf10`, passed, so no existing picture changed. No golden shows the new red card, as
  the plan decided.
- The docs website build (`bun run build` in `website/`): passed.

Run on the SSH test worker (aarch64 Linux), the last two through the recorder:

- `cargo clippy --all-targets`: exit 0, with only the helm warning main already has.
- `cargo nextest run -p farhelm-grid-model`: run `0c83068c-c60d-4d38-a2bc-3c2ca7da851c`, 127 of 127 passed.
- `cargo nextest run -p farhelm-gui --lib -E 'test(/terminal::/) | test(/direct_agent::/)'`: run
  `7522e254-3b28-4069-a202-0b1b3c0c8a2f`, 611 of 611 passed.

Skipped: the rest of the workspace's Rust tests, and the desktop end-to-end smoke. The stack changes only the grid
model's path joining and the desktop app's file-link handling, which the runs above cover. What main gained since the
stack's base is spec text, comments and one command-line message. Hosted CI runs only on demand.
