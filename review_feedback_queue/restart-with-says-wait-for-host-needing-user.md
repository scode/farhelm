# Restart with… says to wait for a host that needs the user to do something

Reviewed commit: affc0f2aa40ec2f016bef5e6e69967426ef97296

## TLDR

The user opens "Restart with…" for a session whose host needs something from them, such as an SSH sign-in, an update or
a decision about its changed ID. The dialog says "This session's host is unavailable. Wait for it to reconnect before
restarting." Waiting doesn't help in those cases, and the dialog doesn't say what would.

## Details

Bucket: `other`. The Hosts panel shows the real state and the right advice, and nothing is lost.

Found while planning the triage outcomes and recorded at the maintainer's request on 2026-12-24. Source and contract
reading only; nothing was executed.

Coverage check when recorded: not covered. `woken-host-needing-user-told-to-wait.md` (`fix code`) is about nearly the
same sentence, shown after a launch has woken a host (`launcher/launch/wake_state.rs:237`). Its plan
`host-settings-keep-edits` changes only that one. The plan `sandbox-setup-recovers` edits the same function to refuse
sandboxes whose setup is unfinished, and doesn't touch the sentence. No accepted gap, TODO.md entry or BUGS.md entry
covers it.

Location: `crates/gui/farhelm-gui/src/launcher/request.rs:546` (`host_refusal`)

For "Restart with…", `host_refusal` gives this one sentence for every listed host that is neither connected nor a
sandbox or container that Launch can wake. That is right for a host that is connecting or can't be reached. It is wrong
for these states, which stay until the user acts:

- an SSH sign-in is needed;
- the host's ID changed, or its entry duplicates another host;
- another Farhelm manages the host;
- Farhelm stopped trying to connect, or deleting the environment failed.

A version mismatch or a host that reports no ID may also need the user. `remedy` in
`crates/gui/farhelm-gui/src/hosts/identity/phase.rs` has advice for each of these, for example "Choose Sign in to try
again."

What the rules say: R-0GZCQ asks for a concrete, actionable error. R-7H7DZ asks for a clear, actionable error when
versions don't fit.

Verify: `launcher/request_tests.rs:873` pins the sentence for one unavailable host. Extend it to a host that needs
sign-in and one with a changed ID, and check that neither says to wait.

Fix: use the wording planned for the woken host, "This host isn't ready and may need your attention. Open Hosts to see
why, then try again.", at least for the states above. Doing it in the same change keeps the two sentences alike. The
other option is to show what `remedy` says for the state.

Confidence: confirmed from source; not executed.

Possible cover: none found. The maintainer's decision of 2026-12-24 to correct every message whose advice can't work
points the same way, but it was made for a list that doesn't include this one.

The whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9 adds this: the same function gives
Replace with advice that cannot be followed at all.

The user opens "Replace with…" for a session whose SSH host is offline, or the host drops while the dialog is open. The
menu entry is enabled in that state. The host is shown as fixed text, because Replace with keeps the session's host and
folder. The main button is unavailable, and its hover help and the alert after a press say "Not launched. Choose a
connected host before launching". There is no host list to choose from. The message does not say that the session's own
host is the problem or that Clone is the way to another host.

`host_refusal` (`crates/gui/farhelm-gui/src/launcher/request.rs:531-554`) has separate words for Restart with because,
as its comment says, that mode holds its source's host. Replace with holds the host too (`Field::Host` in
`crates/gui/farhelm-gui/src/launcher/draft.rs`, R-8885F), but `request.rs:549-551` groups it with New and Clone. The
session menu blocks only Stop for a host that isn't connected
(`crates/gui/farhelm-gui/src/session_list/availability.rs:314`), and `open_replace_with` (`launcher/entry.rs:271`) does
not look at the connection. The held host text does show the state in parentheses, for example "host1 (Unreachable,
retrying)".

The fix belongs with this item's: give Replace with words for a fixed host, chosen by the host's state in the same way
as Restart with, and possibly name Clone. Don't copy today's Restart with sentence, which this item reports as wrong for
hosts that need the user. Suggested bucket: `other`; nothing is lost. Confidence: confirmed from source, not run.
