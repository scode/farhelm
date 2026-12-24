# A quick second Enter after sending a prompt approves the waiting permission request

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

While an agent waits for permission, you can still type and send a prompt. Enter sends it and empties the box. A second
Enter by accident then approves the request, normally with "Allow once", because the box is empty and nothing makes the
bar wait again.

## Details

Bucket: `highest`. An agent action is approved without the user meaning to consent, by a route established in shipped
code. The maintainer may see it as the intended behavior of an empty editor.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-direct-view-2/f5`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: Possible cover: R-5NHH8 accepts "An action taken in the sub-second window before the
screen updates". It covers a second press that lands before the next frame, not one after that frame is up, which is the
usual timing of a double tap. R-N40W8 lists what restarts the guard and does not list the draft going.

Location: `crates/gui/farhelm-gui/src/direct_agent/view.rs:3764`. Bare names such as `view.rs`, `slash.rs`,
`transcript.rs`, `links.rs`, `grid.rs`, `tests.rs`, `tests/work.rs` and `transcript/work.rs` are in
`crates/gui/farhelm-gui/src/direct_agent/`. Bare `acp.rs` and `runtime.rs` are in
`crates/farhelm-supervisor/src/direct_agent/`. Line numbers are at the reviewed commit. Everything here comes from
reading source and spec; nothing was run.

`submit` (view.rs:3764) answers with `ask.pick` whenever `!has_draft && !composing && ask_ready`. The first Enter goes
through `send_prompt`, which empties the editor and the chips in the same call. `ask_ready` (4274-4294) then still
passes: request, connection and `shown_at` are unchanged, and no caller of `disarm_ask` (2412, 2443, 3442, 6004,
8014, 9019) is on the send path. `pick` starts at 0, the first option listed, normally an Allow. With a draft, `ask_bar`
draws no primary option (`primary = index == pick && !draft`) and `ask_hint` (6454-6465) names only the Alt keys, so the
plain keys become answers only at the moment the draft goes. The held-key check does not help: a second tap is a fresh
press (`Submitted { held: false }`). `ask_key` has the same gap, so a next message begun at once with y, a, n or a digit
answers too. The same applies when `/model`, `/effort`, Ctrl+C or removing the last chip empties the box. Verify by
reading `submit`, `send_prompt` and `ask_ready`; not executed.

What the rules say: R-N40W8 lists what restarts the 400 ms guard, and the draft going is not on the list. R-P8XKC lets
Enter answer when there is neither text nor attachment. So the code follows the letter of both. The guard's stated
purpose (view.rs:1190-1193) is that a key already on its way is not taken as an answer, and this case defeats it. No
rule text read mentions the case.

Fix: start the guard again for the plain keys, the arrows and Enter when the draft goes. Alt with a digit and clicks can
keep the existing guard. R-N40W8 would need the added case.

Confidence: the behavior is confirmed by source. That it is a defect and not an accepted choice is a judgment.

Possible cover: R-5NHH8 (CONTRACT/helm-connection.md:83) accepts "An action taken in the sub-second window before the
screen updates". It covers a second press that lands before the next frame, and may be read as covering all of this. It
does not cover a press after that frame is up, which is the usual timing of a double tap. R-YT23K (line 87) says guards
the spec names explicitly still hold against early input, but the 400 ms guard is met here because it ran out earlier.
The test a_held_key_never_answers_across_a_click_and_a_fresh_press_does (tests.rs:5970) expects a fresh key to answer
right after a menu click empties the editor, with no wait, and would have to change.
