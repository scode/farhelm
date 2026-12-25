# One host's unanswered SSH sign-in blocks starting sessions on every other host

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user starts an update on one machine, which asks for a password or a one-time code. While they look for it they go
back to work, and Farhelm refuses to start or restart any session on any machine. The explanation is 'Wait for the host
change to finish'. It names neither the machine nor that their own answer is missing. The block lasts until they answer
or cancel, or for about two and a half minutes per question.

## Details

`host_change_in_flight` in `crates/gui/farhelm-gui/src/hosts.rs:1334` asks whether any key holds work that
`changes_host_registry` (`crates/gui/farhelm-gui/src/operations.rs:348-384`: probe, setup, Update, uninstall, adopt and
others), whatever the host. `hold_setup_sign_in` (`crates/gui/farhelm-gui/src/operations.rs:1355`) keeps the key held
while a sign-in question waits, and `any_in_flight` (1026) does not exclude such holds.
`crates/gui/farhelm-gui/src/hosts/setup_sign_in.rs:20-23` renews the time limit with each new question.

The refusal text is `HOST_CHANGE_IN_FLIGHT` (`crates/gui/farhelm-gui/src/launcher/launch.rs:395`), used by the launcher,
the session menu (`crates/gui/farhelm-gui/src/session_list/menu.rs:875-877`) and the header's controls. Without a
sign-in the wait is short, because checks answer within 20 seconds and accepted runs reply at once.

The question itself is easy to find in the attention list, but nothing links the refusal to it. Verify: hold a host key
with `hold_setup_sign_in` and read `launch_wait`. Fix: leave out holds that only wait for a sign-in answer, or limit the
exclusion to the same host. At least name the host and say 'Answer the SSH sign-in for <host>'.

Suggested bucket: `other`, because the block is temporary and the sign-in row is visible, though people whose hosts ask
for codes meet it often.

Confidence: Confirmed from source.

Possible cover: R-0762X specifies that launches and host changes exclude each other and gives no reason for other hosts.
The plan `host-commands-do-not-wait.md` moves host checks out of the ordered lane but keeps session starts unavailable
'until the host change is finished, as today'.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was built or run. The
code on the main branch of 2026-12-24 still behaves this way.
