# Direct-agent composer has four attachment-chip, reconnect-restore, refusal-shadowing, and ask-hint bugs

Reviewed commit: 25e286d63a03e492e3a73b84ca6c84f641a47c22

## TLDR

Four composer and ask-bar edge cases: removing attachment chips uses list index instead of stable identity (and the ask
bar prints bogus key hints past 9 options); a stale unsent-prompt note permanently shadows later prompt or
attachment-cap refusals; restoring an unconfirmed prompt on reconnect drops attached file chips and mishandles
attachment-only prompts; and dropping or pasting files can exceed the 32-file cap or upload onto an ended agent.

## Details

Bucket: `other`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer records below are copied from the run's findings logs.

### Attachment chip removal uses list position instead of stable identity, and ask bar prints bogus key hints past 9 options

Reviewer record `g20/f11` (finding); location:
crates/gui/farhelm-gui/src/direct_agent/view.rs:1609-1615,2216-2223,2371-2392 (commit 25e286d63).

**Reviewed commit**: 25e286d63a03e492e3a73b84ca6c84f641a47c22 **Suggested bucket**: other **Confidence**: confirmed
**TLDR**: Clicking an attachment chip's remove button twice quickly before a redraw can remove the next chip instead,
and a permission prompt with more than 9 options shows unworkable shortcut numbers like `10` or `⌥10` on the extra
buttons. **Details**:

1. **Positional chip removal and index-derived element IDs (`R-K0WA9`, `R-DT3YT`, `R-SAMRN`)**: In
   `DirectAgentView::composer` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:2371-2392`), attachment chip buttons
   use index-derived IDs (`format!("{CHIP_ID}-{index}")`, violating `farhelm-gui/INTERNALS.md` R-SAMRN) and their click
   handler calls `view.remove_chip(index, cx)` (`view.rs:1609-1615`), which executes `self.chips.remove(index)` by list
   position instead of a stable chip ID/path (violating `prompt/CONTRACT.md` R-K0WA9 / R-DT3YT). Two rapid clicks on
   chip 0 before a redraw silently remove chip 1 as well.
2. **Ask bar option key hints past 9 (`view.rs:2216-2223`)**: `ask_bar` formats `key` as `(index + 1).to_string()` or
   `alt_digit(index + 1)` for every option without capping at 9, displaying `10` / `⌥10` etc., even though `ask_key`
   (`view.rs:1341-1348`) only accepts single digits `1..=9` and `ask_hint` (`view.rs:1975`) caps at `.min(9)`. **How to
   verify**: Inspect `view.rs:1609-1615,2216-2223,2371-2392` and `view.rs:1341-1348`. **Fix**: Give each chip a
   monotonic `u64` id (or remove by stable chip id), use it for the chip button's element ID and `remove_chip(id)`, and
   omit the digit prefix on ask-bar option buttons when `index >= 9`. **possible_cover**: none **proposed_drop**: none

### Stale self.unsent note permanently shadows self.refusal in local_rows(), hiding prompt and attachment-cap refusals

Reviewer record `g20/f16` (finding); location:
crates/gui/farhelm-gui/src/direct_agent/view.rs:1195-1222,1534,1548,2531-2548 (commit 25e286d63).

**Reviewed commit**: 25e286d63a03e492e3a73b84ca6c84f641a47c22 **Suggested bucket**: other **Confidence**: confirmed
**TLDR**: After a reconnect puts an unconfirmed prompt back in the editor (or names it), any subsequent refusal — such
as the prompt being too long or exceeding the 32-file attachment limit — is silently hidden behind the old reconnect
note, making Enter or file drops appear to do nothing. **Details**: In `DirectAgentView::local_rows`
(`crates/gui/farhelm-gui/src/direct_agent/view.rs:2531-2548`), only a single `NOTE_ID` row is rendered:
`match &self.unsent` renders `Some(Unsent::Restored | Named | Ended)` and only falls through to `self.refusal` in the
`None =>` arm. However, `self.unsent` is only ever cleared on a **successful** `submit()` (`view.rs:1222`), and is NOT
cleared when `submit()` sets `self.refusal` (`ENDED_TEXT` at line 1195, `too_many_files_text()` at line 1202,
`TOO_LONG_TEXT` at line 1213) or when `uploaded()` / `offer()` sets `self.refusal` (`too_many_files_text()` at lines
1534 and 1548). Consequently, while `self.unsent` is `Some(...)`, every prompt-submission or attachment-cap refusal is
completely invisible to the user, violating `CONTRACT/global.md` R-0GZCQ ("Every failed operation surfaces a concrete,
actionable error in the client"). **How to verify**: Inspect `view.rs:1195-1222,1534,1548,2531-2548`: `self.unsent`
takes precedence over `self.refusal` and is never cleared on refusal. **Fix**: Either render `self.refusal` ahead of
`self.unsent` (or render both when present, with distinct IDs), or clear `self.unsent` when a new `self.refusal` is set.
**possible_cover**: none **proposed_drop**: none

### Unconfirmed prompt restoration on reconnect drops attached file chips and mishandles attachments-only prompts

Reviewer record `g20/l3` (finding); location:
crates/gui/farhelm-gui/src/direct_agent/view.rs:306-310,942-961,1158-1166,2326-2335 (commit 25e286d63).

**Reviewed commit**: 25e286d63a03e492e3a73b84ca6c84f641a47c22 **Suggested bucket**: other **Confidence**: confirmed
**TLDR**: If a prompt with attached files is cut off by a reconnect before the supervisor confirms it, Farhelm puts only
the text back in the editor and silently drops the attached file chips; if the prompt had only attached files and no
text, Farhelm tells the user the prompt is back in the editor while the editor is empty. **Details**: In
`DirectAgentView::flush` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:1158-1166`), `Queued { text, attachments }`
is popped and sent via `DirectAgentInput::SendPrompt`, and `self.sending` only stores `Sending { text, stale: false }`
(discarding `attachments` and their chip display names). When the attachment ends before confirmation, `settle_stale`
(`view.rs:942-961`) only compares `sending.text` against `last_prompt()` / `held()` and sets
`self.restore = Some(sending.text)`. Then `composer` (`view.rs:2326-2335`) restores only `text` into the text input
without restoring any chips, and reports `UNSENT_TEXT` ("The connection dropped before this prompt was confirmed; it is
back in the editor."). If the user presses Enter to resend, the prompt goes out without its attached files. If the
prompt was attachments-only (`text == ""`, which `submit` explicitly accepts at `view.rs:1194`), the editor stays
completely empty while claiming the prompt is back in the editor; and if the previous prompt was also empty,
`last_prompt() == Some("")` misclassifies the dropped prompt as delivered. Also `composer` checks
`state.text(cx).is_empty()` without checking `self.chips.is_empty()` when deciding whether to overwrite the editor.
**How to verify**: Inspect `Sending` (`view.rs:306`), `flush` (`view.rs:1158-1166`), `settle_stale` (`view.rs:942-961`),
and `composer` (`view.rs:2326-2335`). **Fix**: Keep `chips: Vec<(HostText, String)>` on `Queued`, `Sending`, and
`restore`, restore both text and chips when `state.text(cx).is_empty() && self.chips.is_empty()` (otherwise report
`Unsent::Named` naming the text and/or attachment count), and account for attachments when displaying `sending…`,
`queued`, and `Ended` rows. **possible_cover**: none **proposed_drop**: none

### DirectAgentView::offer uploads batches past the 32-file cap and uploads files dropped/pasted onto an ended agent

Reviewer record `g20/l5` (finding); location: crates/gui/farhelm-gui/src/direct_agent/view.rs:1545-1561,2928-2934
(commit 25e286d63).

**Reviewed commit**: 25e286d63a03e492e3a73b84ca6c84f641a47c22 **Suggested bucket**: other **Confidence**: confirmed
**TLDR**: Dropping more than 32 files at once (or enough files to exceed 32 total) uploads the extra files to the host
before rejecting them, and dropping or pasting files onto an already-ended direct-agent session uploads them even though
no prompt can ever be sent. **Details**: In `DirectAgentView::offer`
(`crates/gui/farhelm-gui/src/direct_agent/view.rs:1545-1561`):

1. **Batch past the 32-file bound**: `offer()` only checks `if self.chips.len() >= DIRECT_AGENT_MAX_ATTACHMENTS`
   (line 1546) instead of checking whether `self.chips.len() + offered.len()` (or remaining slots) exceeds
   `DIRECT_AGENT_MAX_ATTACHMENTS` (32). If the user has 31 chips and drops 5 files — or 0 chips and drops 40 files — all
   offered files are passed to `attachments.attach(offered, cx)` and uploaded to the host, only for `uploaded()`
   (`view.rs:1532-1536`) to reject files past 32 after upload. This violates `direct_agent/INTERNALS.md` R-1S9PD ("A
   file offered past it is refused before it uploads, with a note that names the count").
2. **Uploads accepted after agent exit**: `offer()` checks `let live = self.is_live() && !self.inert;` (`view.rs:1551`)
   without checking `!self.transcript.exited()`, while `render()` (`view.rs:2928-2934`) still registers
   `on_action::<PasteViaFileUpload>` and `on_drop` after the agent has exited. Because an exited session's stream stays
   attached (`self.is_live() == true`), dropping files or invoking Paste via file upload uploads them to the host and
   appends them to `self.chips` and `PromptDrafts`, even though the composer is no longer rendered (`ENDED_TEXT`) and no
   prompt can be sent (violating `CONTRACT/global.md` R-0GZCQ). **How to verify**: Inspect `view.rs:1530-1561` and
   `view.rs:2928-2934`. **Fix**: In `offer()`, refuse with `ENDED_TEXT` (without uploading) when
   `self.transcript.exited()`, and trim/refuse any portion of `offered` past the remaining capacity
   `DIRECT_AGENT_MAX_ATTACHMENTS.saturating_sub(self.chips.len())` (also accounting for in-flight uploads if tracked)
   before calling `attachments.attach`. **possible_cover**: none **proposed_drop**: none

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g20/f11` (finding, verified), group `g20-gui-direct-agent-view-and-links`, findings log line 21
- `g20/f16` (finding, verified), group `g20-gui-direct-agent-view-and-links`, findings log line 30
- `g20/l3` (finding, verified), group `g20-gui-direct-agent-view-and-links`, findings log line 13
- `g20/l5` (finding, verified), group `g20-gui-direct-agent-view-and-links`, findings log line 17
