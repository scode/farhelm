# Dismissing 'Session didn't start' for a New launch silently blocks quick launches

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A launch from New fails after the user has moved on, and a banner offers to reopen it. If the user presses Dismiss, the
banner goes but Farhelm still holds the failed launch. From then on the quick-launch shortcut, the number keys, template
sequences and the template list do nothing and give no reason, until New is opened and brings the failed launch back.

NOTE: Narrowed on 2026-12-24 by the plan `menus-act-on-what-you-chose`. A failed Clone, Replace with or Restart with
used to block quick launches too, and each of those actions brought back whatever launch was waiting. Both are fixed.
That a waiting New form still holds quick launches back is now stated in R-BSNBS; that nothing says so after Dismiss is
what is left. The details below describe the code before that change.

## Details

Bucket: `high`. One click on an offered button leaves quick-launch shortcuts, template sequences and Cmd+J dead without
a message until New is opened. The reviewer said other because nothing is lost and opening New clears it; taken higher
because the user has no hint of that.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-launcher-launch-1/f1`, `gui-misc-2/f5`. Source and contract analysis only,
unless the text says otherwise.

Coverage check when recorded: R-G2CDR's 'While the notice is unopened' could be read to include a dismissed notice, for
New and Clone only. R-BSNBS accepts the closed Cmd+J list for 'a refused launch behind its notice'. Neither mentions
Dismiss or quick launches.

Location: `crates/gui/farhelm-gui/src/main_view.rs:634`

From source, not observed running.

1. come_back (crates/gui/farhelm-gui/src/launcher/launch.rs, from 1209) puts the launcher in the slot as Waiting::User
   and posts one of three notices: LaunchNotStarted, LaunchMayStillStart or EnvironmentLaunchUnknown.

2. The banner's Dismiss button (main_view.rs:634) calls only notices::withdraw. That removes the banner (notices.rs:202)
   and tells nobody else. The slot follows the UI session and store (launch.rs, slot()), not the notices, so the
   launcher stays held.

3. quick_launch_available (launcher/entry.rs:87) is false while the slot holds any launcher. It gates the quick-launch
   and number chords (templates/dispatch.rs:403), starting a sequence (templates/armed.rs:241), the Cmd+J list
   (session_list/quick_switcher.rs:394) and prepare_unseen (launcher/view.rs:365). A refused press is taken and nothing
   is shown.

4. new_available ignores Waiting::User, so New, Clone, Replace with and Restart with still work, but each calls
   open_waiting first and shows the old launcher.

The state ends when one of those four is used and brings the launcher back, or when the connection to the helm resets.

Why it is wrong: R-QAPWR says the chord starts the marked template when no dialog is open. The code's reason for
refusing is that the launcher waits behind its notice, where the user can see and open it; after Dismiss there is no
notice. The same reasoning is in R-BSNBS (templates/INTERNALS.md): 'a refused launch behind its notice'.

It also widens a separate defect: Replace with or Restart with chosen on one session opens a waiting launch for another.
After Dismiss nothing on screen says an earlier Replace with is waiting, however much later the user picks Replace with
on another session. Making Dismiss drop the waiting launcher closes only the dismissed route to that defect.

Tests: none found that presses Dismiss on a launch notice.
new_waits_for_a_pending_launch_and_then_brings_back_its_refusal and
clone_brings_back_a_refused_launch_waiting_behind_its_notice (entry_tests.rs) leave the notice up, and so does
a_press_waits_while_a_refused_launch_waits_behind_its_notice (templates/dispatch_tests.rs:1195), which checks the
refused chord only while the notice still offers the launcher.

Verify: refuse a create after the user moved on, click the notice's Dismiss, then press the quick-launch chord with a
marked template; no command is sent and nothing is shown.

Fix: make Dismiss on these three notices also drop the waiting launcher, through one function in launch.rs. If losing
the draft on Dismiss is unwanted, keep the launcher but stop it from blocking quick launches, and say in R-G2CDR what
Dismiss means.

Confidence: confirmed by source.

Possible cover: R-G2CDR (CONTRACT/launcher-flow.md): 'While the notice is unopened, New and Clone are not refused: each
brings back the waiting launcher'. A dismissed notice could be read as unopened, which would cover point 4 for New and
Clone, but it says nothing about quick launches or Dismiss. R-Y78T9 has a hidden quick-launch launcher consume the
chord, without mentioning a dismissed notice. R-BSNBS accepts the refused list only for 'a refused launch behind its
notice'.

That the launcher stays held is deliberate. The module docs say 'Dismissing the notice withdraws only the notice; the
launcher stays in the slot, and New (or Clone) brings it back' (`crates/gui/farhelm-gui/src/launcher/launch.rs:54`).
They don't mention what this does to quick launches.

Dropping the draft on Dismiss would lose the settings the user typed. An alternative that keeps them is to let a quick
launch after Dismiss bring the waiting launcher back, as New does, or to say why it was refused.
