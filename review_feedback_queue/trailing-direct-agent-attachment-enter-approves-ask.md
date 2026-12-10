# Pressing Enter with an attachment-only draft approves a pending direct-agent permission request

Reviewed commit: 25e286d63a03e492e3a73b84ca6c84f641a47c22

## TLDR

When a directly integrated agent has a permission request waiting in the ask bar and you paste or drop a file or
screenshot into the prompt editor (with no text typed) and press Enter to send that attachment, Farhelm instead answers
and approves the waiting permission request. Single-key ask shortcuts also fire while an attachment-only draft is
present. Bucket has minor uncertainty (`highest` vs `high`) depending on whether option 0 is always an approval option.

## Details

Bucket: `highest`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer record below is copied from the run's findings logs.

### Pressing Enter (or single-key ask shortcuts) with attached file chips and no text answers the pending permission request instead of submitting the attachment

Reviewer record `g20/f4` (finding); location: crates/gui/farhelm-gui/src/direct_agent/view.rs:1185-1193,1362 (commit
25e286d63).

**Reviewed commit**: 25e286d63a03e492e3a73b84ca6c84f641a47c22 **Suggested bucket**: highest (security/consent:
unintended approval of an agent permission request; note uncertainty — if the user only loses an attachment submission
it would be high, but because default `pick` is option 0, typically AllowOnce/AllowAlways, hitting Enter to send an
attached file silently approves the agent's permission request without intent to approve) **Confidence**: confirmed
**TLDR**: If an agent permission request is waiting in the ask bar and the user pastes or drops a file/screenshot into
the prompt editor (with no text typed) and presses Enter to send that attachment, Farhelm approves the waiting
permission request instead of sending the prompt. **Details**: `DirectAgentView::submit`
(`crates/gui/farhelm-gui/src/direct_agent/view.rs:1185-1195`) supports attachments-only prompts
(`if text.trim().is_empty() && attachments.is_empty() { return; }`), yet checks
`if text.is_empty() && !state.is_composing(window, cx) && self.ask_keys_ready(cx)` BEFORE checking whether `self.chips`
is empty. When a permission request is waiting (past the 400 ms guard) and the user has attached one or more files as
chips above an otherwise empty text field, pressing Enter invokes `self.answer_rendered(pick, cx)` — answering the
permission prompt with the highlighted option (index 0 by default) instead of queueing/sending the attachment prompt.
Likewise, `DirectAgentView::ask_key` (`view.rs:1362`) checks `!composer.state.text(cx).is_empty()` without checking
`!self.chips.is_empty()`, so starting to type a prompt beginning with `y`, `a`, `n`, or `1`..`9` after attaching a file
immediately answers the permission prompt. This violates `CONTRACT/direct-agents.md` R-N40W8 (single keys answer only
when no draft is present; an attached chip is part of the user's draft per `direct_agent/INTERNALS.md` R-F8PMQ) and
`CONTRACT/attachments.md` R-PGWZB. **How to verify**: Inspect `view.rs:1185-1195` and `view.rs:1362`: neither condition
inspects `self.chips.is_empty()`. **Fix**: Require `self.chips.is_empty()` alongside `text.is_empty()` in both
`DirectAgentView::submit` (before treating Enter as answering the ask bar) and `DirectAgentView::ask_key` (before
admitting plain single-key shortcuts); also update `ask_bar` hint wording if needed so it reflects that a chip draft
requires `Alt+digit`. **possible_cover**: none **proposed_drop**: none

### Triage notes

Recorded in `highest` because default selection is option 0 (typically AllowOnce/AllowAlways), turning an intent to send
a file attachment into an unintended permission approval.

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g20/f4` (finding, verified), group `g20-gui-direct-agent-view-and-links`, findings log line 6
