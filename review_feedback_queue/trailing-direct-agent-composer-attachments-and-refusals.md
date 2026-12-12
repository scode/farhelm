# The direct-agent composer drops chips on reconnect, hides refusals and shows unusable shortcuts

Reviewed commit: 25e286d63a03e492e3a73b84ca6c84f641a47c22

## TLDR

Restoring an unconfirmed prompt after reconnect drops its attachment chips. For a prompt with only attachments, the
editor can be empty even as the note says the prompt is back. An unsent-prompt note can still hide a command refusal or
the explanation that a prompt is too long. The permission bar shows shortcuts like `⌥10` even though it accepts only the
digits 1 through 9 for numbered options.

## Details

Bucket: `other`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer records below are copied from the run's findings logs.

Only the shortcut hints in `g20/f11`, refusals unrelated to attachments in `g20/f16` and prompt restoration in `g20/l3`
remain open. Chips now have stable identities and attachment refusals have their own row.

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

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g20/f11` (finding, verified), group `g20-gui-direct-agent-view-and-links`, findings log line 21
- `g20/f16` (finding, verified), group `g20-gui-direct-agent-view-and-links`, findings log line 30
- `g20/l3` (finding, verified), group `g20-gui-direct-agent-view-and-links`, findings log line 13

## Follow-up through f677bd92

A dropped-prompt notice can also hide the instruction to retry a model or effort change during Restart.

From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex `gpt-6.3-astra`, high
effort). Source and contract analysis only.

### A previous failed start can hide the retry instruction for /model or /effort

Reviewer `ready/r43`, log line 118, reviewed `9b2ddc5f806ac2aa203bef3df570abd5d210a0cf`.

Location — `crates/gui/farhelm-gui/src/direct_agent/view.rs:1138-1152,1876-1918,3105-3118`

Reviewed 9b2ddc5f806ac2aa203bef3df570abd5d210a0cf. TLDR After restarting an agent that dropped a waiting prompt, Enter
on /model or /effort during startup can silently do nothing. The draft remains, but there is no explanation that the
command was not queued and needs another Enter.

Details in crates/gui/farhelm-gui/src/direct_agent/view.rs:1138-1152 the new setup failure saves Unsent::Dropped.
Same-pane Restart with retains that notice. During the next start a typed value with the menu closed, even before any
choices are advertised, runs through :1876-1918. The new not-ready refusal leaves the old unsent note in place, and
:3105-3118 renders only that note. Tip f677bd92fbe8e8a2e05117c293808c31e9ce5f61 GUI launcher/launch.rs:766,
session_pane.rs:407-416,507-525 and terminal/set.rs:1602-1605 retain the same pane on named restart. GUI
direct_agent/view.rs:1190-1204,1249-1280,1863-1871 keeps the note across reattachment and edits. :1465-1499,
slash.rs:479-507 and view.rs:1974-2017 route a missing option during Starting to NOT_READY_TEXT. Only /clear gets a
separate line at :1994-2000,3177-3184. :3249-3262 selects the old note and :1122-1132 removes the hidden refusal on
Ready. GUI INTERNALS.md R-51AQN:282-285 reviewed, :318-321 tip requires “while it starts the note asks the user to try
again once it is ready.” Render refusal alongside recovery text without deleting either.

Check tip tests.rs:6650-6687 with a previous dropped notice from :6107-6135.

Bucket other. Confirmed source only. No setting is sent and the command remains editable.

possible_cover r11 shares the display slot but concerns file-count warnings. This is the added value-command gate
itself. Unlike slash/l19 the menu is closed. Unlike slash/l7 the recovery note survives. No explicit acceptance.
proposed_drop false. Confirmed change attribution. Parent 002ce5d86db1965e902ad4f68eaa96cd4bb50438 GUI view.rs:1727-1731
always printed the missing-option refusal and cleared unsent. The reviewed :1766-1774 keeps unsent while editing,
:1876-1883 defers that refusal during startup and :1908-1912 substitutes the retry note, removed at :1082-1086. Reviewed
tests.rs:5132 and :5675 cover failure and the next command separately. Tip supervisor
direct_agent/acp.rs:1732-1737,752-760 lets new-session refusal leave the process up. With a connected runtime and stop
consent, service/core/direct_agents.rs:201-208,322-342,1713-1734 admits a named target before capture. GUI
session_pane/card.rs:97-115 requires interruption or missing terminal for a card, so the setup error alone leaves this
mount. Tip GUI INTERNALS.md:386-393 discusses the shared slot for uploads only. This finding requires no attachment,
blank choice label, or menu overlay.
