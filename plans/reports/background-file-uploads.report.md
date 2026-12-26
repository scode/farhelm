# Uploads across session switches

## What this was about

Leaving a session cancelled the upload in progress and every file waiting behind it. You can now switch sessions or tabs
while files finish in order. In a chat the file joins the draft as a removable chip, even if Farhelm has since dropped
the view. In a terminal, if you get back before the upload finishes the usual typing rules still apply. If it finishes
while you're away, the path waits in the strip and Farhelm never types it later.

## Things you should know

- The decision after planning kept Copy and Dismiss on waiting paths. Copy is unavailable while the terminal is dimmed.
  There's no Insert button.
- A file upload that fails while its terminal or chat is hidden or dimmed gets its own dismissible notice. Dictation
  keeps its own reporting.
- As before, an interruption banner names up to three files and counts the rest. The spec describes naming each file.
  Changing how Farhelm groups interruptions is outside this plan. Separate failure notices have no such limit.
- Resetting the connection, deleting, replacing or retiring the session, or losing its shell tab still interrupts
  uploads. The recovery card cuts off the main upload but leaves listed shell tabs alone. Farhelm reports interruptions
  once and distinguishes a request it sent from a file still in the queue. Quit stops everything without waiting or
  reporting. Nothing resumes after a restart.

## Open questions and possible follow-ups

No open product decisions. The next docs refresh should cover waiting paths and background failures in Work in a session
and the Antigravity guide. This plan leaves page edits to that process. The page mapping in `website/CONTRACT.md` now
includes attachments.

## PRs

[#6875](https://github.com/scode/farhelm/pull/6875/changes) keeps uploads running across session switches.

## Checks run, reused and skipped

- Linux x86-64, Ubuntu 24.04. Recorded `cargo nextest run --locked -p farhelm-gui --lib` with four slots and no retries,
  selecting uploads, attachments, recording and voice, session pane and list, terminal, chat, notices, drafts, session
  and main view. On `8491b1be`, all 3,178 passed (`cbd16601-bc1c-4662-aafd-3ca9ef63a595`). The additional open-session
  retirement test passed separately on `7934fb02` (`c1485a48-3205-447d-a7ef-444064d2dcd8`). No runtime skips. Reused for
  unaffected behavior. Subsequent changes were the extra test, spec text and routing, and the wording covered below.
- An earlier run (`66b55108-37bc-41ec-9685-489df8feae3e`) and isolated reproduction
  (`cc509f67-54e7-4d7b-85e5-5e06889bdd4e`) exposed a missing notice when a shell disappeared in the same update that
  opened the recovery card. The disappearing terminal was taking the notice. The unchanged test passed after the fix in
  the 3,176-test run (`6e4e187b-52be-473e-b45b-12eb4b91d64b`) and in the later selection.
- `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings` passed on `7934fb02` and again after the wording
  changes.
- After the wording changes, 1,694 tests passed on `124ba4b5` with the same runner, covering uploads, attachments, chat,
  notices, main view and terminal tabs (`a585c11a-f55f-44ad-beb9-6f1861006340`). No runtime skips.
- All 820 screenshot comparisons (`python3 scripts/check-gui-goldens.py --jobs 16`) matched on `25f5e1fe`
  (`19f5fee7-f53b-41e2-aefb-e88671d0d438`). Reused because the later wording edits affect failure messages outside the
  captured scenes. Rustfmt, dprint, whitespace, changelog and test-delay checks passed. The spec and instruction checks
  reported no errors and 386 and 15 warnings respectively.
- Skipped the workspace suite, live agents, macOS and CI. The changes are confined to desktop upload ownership and
  reporting. Deterministic GUI tests can place replies on either side of the switch and inspect exactly which requests
  survived.

## Review gate

Opus High identified a filtered chat that could reopen as a terminal and cancel its upload, and a late paste refusal
that could disappear into a hidden tab. Both fixes have regression tests. The reviewer confirmed the repairs, including
reuse of the existing stream kind, and suggested the added retirement test.

The combined PR and stack spec review found two omissions in the upload summaries and two missing links between specs.
Both reviewers on the independent delta pass found the corrections clean at `25f5e1fe`. Gemini 4 Neon High through
Antigravity suggested naming the destination inline and explaining chat failures in terms of the draft. Both wording
fixes were verified locally after that review.
