# A late upload after setup failure can overwrite the saved draft with a dropped prompt

Reviewed commit: 9b2ddc5f806ac2aa203bef3df570abd5d210a0cf

## TLDR

A file finishing its upload after setup fails can overwrite your unsent draft with an older prompt from history.

## Details

Recorded in `highest`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `ready/r41`, log line 111, reviewed `9b2ddc5f806ac2aa203bef3df570abd5d210a0cf`.

Location — `crates/gui/farhelm-gui/src/direct_agent/view.rs:1138-1151,1750-1751,1778-1789,1977-1986,2850-2852`

TLDR A separate, potentially lengthy draft can disappear after the user looks back at a waiting prompt. If an upload
finishes after setup fails, it saves the recalled prompt over the draft while the editor is hidden. Switching sessions
then loses the remaining copy. Reviewed crates/gui/farhelm-gui/src/direct_agent/view.rs:1314-1322,1461-1467 keeps a
prompt local during startup. Type a separate draft and offer a file (:1996-2014). Up on the first line saves the draft
in Browse and shows the queued text (:1717-1753). The new failed phase clears that queue and hides the editor
(:1138-1151,1338-1339,2850-2852) without unwinding Browse. ../terminal/attachments.rs:723-736,754-758 can complete the
upload after the failure. view.rs:681,1977-1987 calls keep_draft at :1778-1789 with the displayed history entry rather
than Browse.draft. ../drafts.rs:394-421 replaces the saved text under the same session key. ../session_pane.rs:507-517
drops the old mount on selection change. Returning creates an empty history and reads the overwritten text
(view.rs:2835-2839). Tip f677bd92fbe8e8a2e05117c293808c31e9ce5f61 GUI
view.rs:709-713,737-739,1190-1204,1814-1855,1876-1887,2099-2108,2945-2974 unchanged in effect. GUI INTERNALS.md
R-F8PMQ:357-362 (tip :404-409) says “A history walk shows entries without touching the kept draft”. Preserve
Browse.draft when saving chips and unwind history when the editor closes.

Check against tests.rs at tip :1757-1784,2080-2096,6107-6153 with a successful attachment callback after failure while
browsing.

Bucket highest for actual loss of arbitrarily long unsent writing with no remaining history copy after remount, not an
automatically sent file. Confirmed conditional path by source, no execution. Caveat: attachment updates already used the
displayed field (002ce5d86db1965e902ad4f68eaa96cd4bb50438 view.rs:1626-1637,1809-1818). New failure handling removes the
recalled entry and hides the editor while the process remains alive, previously only on exit (:1013-1024,2617).

possible_cover slash/l54 also involves saving recalled text but needs a setting action. No such action here. r35
concerns chip visibility, r40 concerns navigation without an upload. This is loss of a different, unsent draft,
independent of r13. proposed_drop false.

At tip components/text_input.rs:395-407 treats a long wrapped paragraph as one logical line eligible for Up. :417-431
replaces the editor value without a change event. The original draft then exists in Browse.draft
(direct_agent/view.rs:509-513) and the UI draft store only. The new failed state can follow a refused initialization
with the process and host still up (supervisor direct_agent/acp.rs:1727-1730,754-759). An Error alone does not show the
interrupted card (session_pane/card.rs:97-115). After the successful callback, switching to another session and back
constructs a new view (session_pane.rs:342-355,507-517 and terminal/set.rs:1209-1228) with history None. No action on an
outdated screen or command retry is required. Scope is the hidden, no-longer-recoverable history after failure. The
underlying chip-save bug predates this change and can also affect a visible editor.
