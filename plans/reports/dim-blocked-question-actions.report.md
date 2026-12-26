## What this was about

An Antigravity (Farhelm) question could look ready to submit while it ignored the click. Submit (or Submit answers),
Decline and Cancel question now dim when unavailable and brighten on their own after the 0.4-second pause, provided
nothing else blocks them. The pause starts when you can see the form in the active window.

## Things you should know

As requested, the keyboard hint disappears while those actions are unavailable. When an approval dialog is waiting, the
form says “Answer the approval above first” in that space, in hover help and after each button's spoken name. Validation
errors stay visible and the buttons stay put. You can keep editing and changing steps. While sending or disconnected,
editing is locked and the approval advice stays hidden. Minimize still works.

If you change steps before the form appears, the tab strip follows the current step.

## Open questions and possible follow-ups

None.

## PRs

- [#6748](https://github.com/scode/farhelm/pull/6748/changes) dims unavailable question actions and explains waiting
  approvals.

## Checks run, reused and skipped

- Passed 964 tests with `cargo nextest run --locked -p farhelm-gui --lib -E 'test(/direct_agent::/)'` on Linux
  (f7df5b42-8a91-45d1-83da-05ee3b67f6a3), including the redraw without input, keyboard hints, approval advice and
  editing while blocked. The earlier candidate passed 963 (7976c2a5-0f07-4d80-9847-98d131388baf).
- `python3 scripts/check-gui-goldens.py --scene 'direct-agent*'` matched the reference images
  (886ab8d6-4e04-4849-9675-6084923b538e, repeated on the final candidate as 70b6e713-e55d-4e89-9df2-07db0408c690). The
  selector uses the actual hyphenated scene names. No images changed, so no full catalog update was needed.
- GUI Clippy on all targets with warnings denied, GUI lint checks, Rust and Markdown formatting, spec and changelog
  checks and the test-delay check passed. The delay check timed out under load on its first run and passed on retry.
- No prior checks reused. Skipped unrelated suites because the change is confined to the desktop question form,
  permission bar and their screenshots.

## Review gate

Opus high found a possible stale tab scroll, a redundant screenshot helper, stale comments and gaps in the editing
tests. All four were addressed. Both spec reviewers found the single PR and whole stack clean at 26c3dd3c. Gemini 4 Neon
high found no user-facing wording issues.
