# Enter on a model choice can send the agent's same-named command as the menu closes itself

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

In a window of about one frame, pressing Enter on a menu that shows "set the model to pro" can instead send "/model pro"
to the agent as a prompt, with any attached files. The agent needs a command named like one of its models, must withdraw
it after you completed it with Tab, and must offer it again just as you press Enter.

## Details

Bucket: `other`. A stray prompt goes out in place of a model change; nothing is lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-direct-tests-5/l1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: Possible cover: R-XRNS6 ("A key or click may act before a frame shows an arriving
background update") and R-5NHH8. Neither gives a reason, and R-51AQN refuses a default that moved since the shown frame,
which R-YT23K keeps in force.

Location: `crates/gui/farhelm-gui/src/direct_agent/view.rs:9486`. Bare names such as `view.rs`, `slash.rs`,
`transcript.rs`, `links.rs`, `grid.rs`, `tests.rs`, `tests/work.rs` and `transcript/work.rs` are in
`crates/gui/farhelm-gui/src/direct_agent/`. Bare `acp.rs` and `runtime.rs` are in
`crates/farhelm-supervisor/src/direct_agent/`. Line numbers are at the reviewed commit. Everything here comes from
reading source and spec; nothing was run.

render (view.rs:9486-9498) notices that a Tab-completed record keeps the menu closed again (slash.rs:1141
keeps_menu_closed) and defers follow_slash, which closes the menu through Slash::close (view.rs:4899-4935,
slash.rs:1453): that drops the highlight and records no lost pick. The frame request callback draws and presents inside
one window update (vendor/gpui/src/window.rs:2401-2417), and the deferred close runs when that update ends, so the frame
just presented still shows the menu with Farhelm's choice highlighted while the state behind it is closed. The close
marks the window dirty for the next frame request. A key handled before that request draws the dirty frame without
presenting it (window.rs:7249-7252) and reaches submit (view.rs:3758) with slash_shown_open = None, so
hold_unseen_default (view.rs:5249) is skipped, lost_pick_conflicts is false, and by_completion runs Completed::run,
sending `/model pro` with the chips. If the key instead causes the first draw after the update, the deferred close has
not run yet, the menu is still open and the shown choice runs correctly. R-51AQN requires a default that moved since the
shown frame to be refused rather than replaced, and R-DT3YT says a control acts on what was shown; R-51AQN also says
Enter sends an intact advertised completion, which governs the settled state.
a_withdrawn_agent_command_named_like_a_choice_lets_the_menu_show_the_choice (tests.rs:21722-21783) checks that the menu
closes but presses no key before the next shown frame. How to verify: send the advertised metadata, let the deferred
close run, and raw-dispatch Enter before show_next_frame. Fix: when this close happens, keep the shown default as
something to be answered (as Slash::lose or moved_default does), so Enter refuses until a frame without the menu is
shown.

Confidence: confirmed by source reading; not executed.

Possible cover: R-51AQN's sentences on completed agent commands named like a choice, which do not address the unshown
frame. R-5NHH8 (CONTRACT/helm-connection.md) labels actions in the sub-second window before the screen updates as
accepted, but its detail is only "Accepted: confirmed by the maintainer on 2026-10-10." with no reason, and R-51AQN
refuses the neighbouring cases in the same window. R-XRNS6 (CONTRACT/helm-connection.md), summary: "A key or click may
act before a frame shows an arriving background update, but destructive confirmations, launches that retire a session,
and Restart with act only on the action and consent already shown." An agent changing its command list is such an
update, and a prompt is none of the listed exceptions, so this is the strongest general cover. Its detail gives no
reason. Against it, R-YT23K (same file): "Guards the spec names explicitly ... still hold against early input". R-51AQN
names a guard for a moved default in an open menu, but says nothing about a menu the app closes itself under an unseen
update.
