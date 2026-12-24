# A crash just after the app starts its supervisor can make a later update refuse to open

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The Mac app starts a background supervisor and then writes down that it did. If the app dies between the two, the
supervisor keeps running, but Farhelm no longer knows that it is its own. While it runs, a later update that changes the
protocol refuses to open every time, and tells the user to stop a supervisor 'you started' that they never started.

## Details

Bucket: `high`. Farhelm would not open at all after such an update, and the message sends the user looking for something
they never started. The trigger is a crash in a very short moment, but the route is established and the state persists
while that supervisor runs. No data is lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `desktop-1/f4`. Source and contract analysis only, unless the text says otherwise.

Coverage check when recorded: The full-disk and I/O-error route to the same state is covered by R-DCCV6 ('A full disk is
included, and accepted outcomes include losing durable state') and is left out. For the crash route, R-93MYF's summary
says 'A crash between spawn and record write leaves a supervisor the app treats as foreign: reused while it answers, not
replaced on an update until it exits (accepted gap).' Its detail says only 'The record is written right after the
spawn', with no reason, and neither mentions that a protocol change then refuses every launch with wrong advice.
(crates/farhelm-desktop/INTERNALS.md R-93MYF; CONTRACT/global.md R-DCCV6)

Location: `crates/farhelm-desktop/src/lib.rs:1444` (the spawn and the record), `crates/farhelm-desktop/src/lib.rs:1639`
(the message)

`SpawnInputs::spawn` starts the supervisor detached, so it outlives the app, and then writes `desktop-supervisor.json`
with `record.write`. If the app is killed or crashes between the two, the supervisor runs with no record. The function's
doc comment says so: later launches treat it as not the app's own, 'reused while it answers, and not replaced on an
update until it exits'.

What follows on later launches:

1. `own_supervisor` (`lib.rs:1133`) finds no record and returns `None`. `plan_local_supervisor` (`lib.rs`, from
   about 923) then chooses `Reuse` for a supervisor that answers.
2. While the app and that supervisor speak the same protocol this works, but the old supervisor stays in place through
   updates.
3. After an update that changes the protocol, the helm reports a version mismatch for this machine.
   `local_supervisor_refusal` (`lib.rs:1608-1645`) turns that into a startup refusal. Since this launch did not spawn
   the supervisor, it says 'Stop the supervisor you started for {dir} (for example a `farhelm supervisor run` still
   running in a terminal), then start Farhelm again.'

Every launch is refused the same way until that supervisor exits, for example at a reboot. The user has no terminal to
find, and the message doesn't say that Farhelm may have started the process itself or give its process number.

The doc of `ManagedSupervisor::write` (`crates/farhelm-supervisor/src/managed_supervisor.rs:201-205`) shows that the
consequence is known: 'a record lost to a crash would make the app treat its own supervisor as foreign and never replace
it on an update.'

How to verify: start a supervisor in a state directory the way the app does, without its record, with a program that
speaks another protocol, and launch the app on that directory.

Fix: write a record of intent before the spawn, or have the supervisor make itself recognizable as started by the app,
so that the next launch can claim it. R-5CNBG and R-8TBZK (`crates/farhelm-supervisor/src/installation/CONTRACT.md`)
limit what may authorize stopping a supervisor, so either way the live process must still be checked. A smaller fix is
to reword the message for the case where the user started nothing, and to name the process.

Confidence: confirmed from source; not executed. The trigger is rare, since the record is written directly after the
spawn.
