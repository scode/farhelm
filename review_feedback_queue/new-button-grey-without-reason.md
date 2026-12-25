# New and Start a session go grey without saying why

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Farhelm allows one launch at a time and no launch while a host is being added, set up, updated or removed. During that
time the sidebar's New button and the Welcome page's Start a session button are grey. Hovering New still says "New
session: start an agent or a command on any host", Start a session repeats its own label, and Cmd+N on a Mac does
nothing. Creating a sandbox or container, or a host update that waits for an SSH password, can hold this for minutes.
The user cannot tell a wait from a fault. Clone and Replace with, greyed for the same reason, do say what they are
waiting for.

## Details

The heading's New is built at `crates/gui/farhelm-gui/src/session_list.rs:1387-1399` with
`HoverHelp::tooltip(launcher::entry::NEW_SESSION_HELP)` and `.disabled(!new_available)`; the help never changes.
`crates/gui/farhelm-gui/src/welcome/content.rs:82-92` does the same with the fixed help "Start a session". For Cmd+N,
`main_view.rs:377` calls `session_list::open_new` (`session_list.rs:1452`), which ignores the false that
`launcher/entry.rs:140` returns.

`entry::new_available` (`launcher/entry.rs:79-81`) is false while `launch::busy` or `hosts::host_change_in_flight`
(`hosts.rs:1334`) holds. An environment launch counts until its run ends (`launcher/launch.rs:229-235`), and a setup or
Update that waits for an SSH sign-in stays in flight while the question is open.

The words already exist. `launcher_wait` (`session_list/menu.rs:890`) returns "Wait for the pending launch to finish" or
"Wait for the host change to finish", and its comment says it exists "so a greyed launcher trigger always says why". The
progress pill at the bottom of the window partly explains the launch case, though nothing connects it to the button.

Fix: use the words of `launcher_wait` as the help and accessible description of both buttons while they are unavailable.
Draw them so that the keyboard can still reach the reason, since a disabled button leaves the Tab order, and show the
same words when Cmd+N is refused. To verify, put a create in flight and read the help of both buttons.

Confidence: confirmed from source. Suggested bucket: `other`, because the harm is a missing explanation and waiting ends
it. `high` is defensible because this is the app's main action and the only explanation offered is misleading.

Possible cover: R-07QD0 and R-VM3S6 say that these controls are disabled together, and R-0762X that launches and host
changes exclude each other. None mentions or accepts the missing reason.
`switcher-launch-rows-silent-while-launcher-busy.md` is the same silence in the quick switcher, and
`environment-launch-blocks-all-launches.md` is about the block itself.

Found by the whole-product user-experience review. Source reading only; nothing was run.

Suggested bucket: `high` instead of `other`, because a host change can disable the app's main action for minutes without
a reason. An unanswered sign-in holds it for two minutes per question (`crates/farhelm-helm/src/ssh_sign_in.rs:24` and
`hosts/setup_sign_in.rs` in the app).

The template list and the quick-launch keys are silent in the same state. The reason should name the host and the
sign-in that is waiting. It would be better to let New open and refuse only Launch. The plan `host-commands-do-not-wait`
says that such a refusal comes "with the reason shown", which is not so today. R-XTSRJ is the rule to compare.
