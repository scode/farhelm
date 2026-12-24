# A listing already under way can put a deleted leftover container back in Settings

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

You press Refresh in Settings, Containers, or have just opened the page, and delete a container from the list while that
read is still out. The row goes away, but when the older read answers, the deleted container is listed again with a
Delete button, until a newer read answers or you press Refresh.

## Details

Bucket: `other`. The row is wrong until the next read, and a Delete on it names a container that no longer exists.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-settings-env-3/f6`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: The 'Rare, self-correcting glitches' filter is close: the row goes with the next read. It
is kept because the overlap can last up to the 20-second listing bound when a container host is slow, so the trigger is
not clearly a narrow window.

Location: `crates/gui/farhelm-gui/src/settings/containers.rs:265`.

read_leftovers accepts an answer when section.round == round
(crates/gui/farhelm-gui/src/settings/containers.rs:265-287). A successful Delete removes the row and starts another read
with the same section.round (delete(), 339-380), without advancing it, so an earlier read of that round is still
accepted afterwards, in either order. The code states the intent this breaks: 'A container this section just deleted
must stay gone.' Refresh is disabled only while a Delete is out; a Delete is not disabled while a read is out, and rows
stay drawn during a Refresh (`(Some(rows), _)`), so the overlap is reachable from the shipped controls. A listing can
take up to the 20-second bound when any container host is slow (R-TV9YX), which makes the window real. The test covers a
failed follow-up read only, not an earlier read answering late.

How to verify: source reading only, not executed.

Fix: advance the round for the read after a Delete (without redoing the host checks), so older answers are dropped.

Confidence: confirmed from source for the GUI's acceptance of the older answer; the ordering depends on timing.
