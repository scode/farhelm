# Scrolling an agent while a dictated prompt uploads keeps it from being submitted

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user dictates a prompt to a full-screen agent, clicks Send, and scrolls the agent's conversation while the recording
uploads to a remote host. The prompt is then pasted but not submitted, although they typed nothing. A mouse click over
the agent does the same.

## Details

Bucket: `other`. The text is visible in the prompt and one Enter sends it.

From the whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9. It was added to an item about
moving the mouse with no button held, which is why this file has the name it has. That part is fixed: such motion no
longer counts as input (R-D30DP, plan `terminal-scrolls-and-draws`). The triage outcome covered only motion with no
button held, so the wheel needs a decision of its own.

`AttachedTerminal::wheel` (`crates/gui/farhelm-gui/src/terminal/attached.rs`) sends the wheel through `send_user`
whenever `wheel_goes_to_program` (`crates/gui/farhelm-input-mapping/src/pointer.rs`) is true. That is the case in any
mouse reporting mode, and also on the alternate screen without mouse reporting. `mouse_report` does the same for
presses, releases and drags in the modes that report them. Each one raises `user_inputs`, and `recording_input` adds
Enter only if that count has not changed since Send.

Earlier dictations were sent by themselves, so the user may wait for an agent that has received nothing. The queued
`withheld-dictation-send-unexplained.md` is about the missing message; this item is about withholding Enter for no
reason.

Fix: leave wheel reports out of the count, as R-KAMR0 already does for the blocked mark. Two cases can reasonably still
count. A wheel turn on the alternate screen without mouse reporting reaches the program as arrow keys, which can change
what is in its prompt. A click can move the agent's cursor or choice.

Confidence: the call chain is confirmed from source and nothing was run. That a supported agent turns on mouse reporting
or the alternate screen is unverified here. Possible cover: R-D30DP skips Enter when "any terminal input arrives", and
its one exception is pointer motion with no button held. It gives no reason that fits scrolling.
