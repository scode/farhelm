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
