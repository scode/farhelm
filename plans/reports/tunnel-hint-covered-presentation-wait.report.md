### What this was about

When you hover a link in a terminal or in a directly integrated agent's transcript, and the link can go somewhere its
text does not say, Farhelm shows a preview of where it really goes. That covers hyperlinks a program emits, `localhost`
addresses of a remote session on a Mac, and file paths a click downloads. A click counts only after the preview has been
on screen.

"On screen" used to mean any first appearance, even one behind an approval card or cut off by the window's edge. If the
card then went away and you pressed a key, such as Cmd for the click, Farhelm could draw the uncovered preview without
showing it yet. A click at that moment opened the link, or the tunnel, or saved the file, although the destination had
never been readable. The gap lasted about one screen redraw.

In triage you chose to fix this the same way for all link previews: only a frame that shows the whole preview counts,
and a preview that gets covered or cut off has to be shown whole again.

### Things you should know

- That is now how it works, for all three kinds of preview, in terminals and in agent transcripts. A tooltip, the launch
  indicator or the pending shortcut indicator over the preview counts as covering it, as they already did at the moment
  of the click.
- What you see changes only in that short moment. A click on a file path that comes too early does nothing. One on a
  link gets the message it already had: "Can't open link: the full link preview isn't visible. Enlarge the window and
  hover again." Hovering again helps; enlarging the window does not when the cause was an approval card. No text in the
  app changed.
- The five rules named in the plan now say this (R-7RPY1, R-M5XPE, R-SZ05K, R-PZMVY, R-E8249). I also added a clause to
  the shared rule about what counts as shown (R-TS3VJ), which would otherwise have been wrong about link previews. It
  describes the same decision and adds nothing to it.
- The module file that holds the remote `localhost` rule (R-SZ05K) is at its size limit, so I shortened that rule's
  explanation to make room. Apart from the change above, its requirements are the same.
- The plan outlined checking whether the preview is whole only when a frame reaches the screen. I also check each time
  the preview is drawn, because a preview covered for a single frame could otherwise be replaced before the check runs
  and still count as seen. One of the new tests fails without the second check.
- The change extends the changelog entry of the earlier fix in this area, which has not been released either.

### Open questions and possible follow-ups

No question needs an answer. Two leftovers:

- The message for a link click that was merely too early could have its own wording, without the advice about the
  window. I left it because it is a choice of wording this plan did not cover. The report for #5965, the earlier fix in
  this area, already raised it.
- One rule about timers (R-S3PJN) still describes the signal that something has been shown as if only prompts used it.
  That was out of date before this change and affects no behavior. I left it because the rule is outside what this plan
  changes.

### The PRs

- [#5996](https://github.com/scode/farhelm/pull/5996/changes): a link preview counts as shown only once it has been seen
  whole.

### Checks

- Run: 1,495 tests of the desktop app's terminal, agent transcript, question, focus, layer and approval code, all
  passing (recorder run `105009fb-8d2e-4bf7-b78b-2ec3d2f6d1a4`, `cargo nextest run -p farhelm-gui --lib --locked` with a
  filter). Four of them are new. After that run I removed an unused attribute from a test and re-ran the new tests
  (recorder run `247badf8-4d5a-4384-b1a2-85bd371222d6`). Otherwise only rule files and the triage record changed, which
  cannot affect the tests.
- Run: the four new tests against the old behavior, where all four fail (recorder run
  `4ed48da0-1651-4d7a-a463-77a8b0c2e54b`), and without the second check described above, where one fails (recorder run
  `f4b1e12e-4ea0-484b-b233-545e4f8a79bf`). Those failures were intended.
- Run: formatting, clippy, the desktop app's lint check, the test sleep check, the changelog format check, the spec
  structure check and the TODO check, all clean, except that the Markdown formatter still complains about older entries
  in the triage archive, as it did before this change. Those are frozen, so I left them.
- Skipped: tests of other crates and the rendered golden scenes, because nothing outside the desktop app's code changed
  and no drawing did. Skipped: a try on a real Mac. The tests use the app's real drawing and input code with a simulated
  window, and the moment in question is too short to hit by hand.

### Review gate

- Code review (Opus, high effort): no defects. Two small suggestions, both applied.
- Spec-compliance review: reviewed clean, then corrected locally: an outdated file size in a note, and two more
  references from rules to the tests that prove them. Neither changes a rule's meaning, so I did not review again.
- User-facing text review: skipped, because no text in the app changed.

### Landing

#### What else landed

This plan was one of five that landed together, in this order: link previews that count only once seen whole
(`tunnel-hint-covered-presentation-wait`, #5996), slash menu clicks after a dropped connection comes back
(`slash-click-reconnect-presentation`, #5999), the slash menu's "Choose again" note
(`slash-moved-default-pre-refusal-frame`, #5998), Enter after dictating to a terminal (`terminal-dictation-and-links`,
#5997), and plain text that screen readers can read (`screen-reader-labels`, #6000).

Several fixes for questions, switches and the slash menu reached main after this plan was built. They also wait until
something is on screen, and use the same signal for it. None of them changes when a link preview counts as seen. The
rebase had conflicts in the triage records and in two texts that describe that signal. I kept what both sides say.

#### The landing's review

Two reviewers, each with a part of the rules, checked the rebased change against the specs and for bugs. Four more
reviewers checked how the five plans and the recent changes on main work together. The first of them didn't read
everything it was meant to, so three others covered the rest. They found nothing to fix here.

One leftover in the executor's report is settled. It says a rule about timers (R-S3PJN) still describes the signal as if
only questions used it. Another change on main has corrected that rule. The rest of the report still stands, except that
its test runs were made before the rebase. The runs under Checks replace the passing ones. The runs that show the new
tests failing without the fix were not repeated.

#### Leftover

**A link click that comes too early still gets the advice to enlarge the window.** The message is "Can't open link: the
full link preview isn't visible. Enlarge the window and hover again." Hovering again is enough. This is the open point
in the executor's report. I left it for the executor's reason: better words for this case are a choice the plan didn't
cover.

#### Checks

Checks run now, on Linux, on the round's five plans together. The code that landed is the same as in commit f70b15ad.
The commits on main have other IDs. The library suites ran just before the landing's two fixes, on commit 45d0da19. The
app's code there is identical: the fixes changed one entry in the rule history and the setup check of one reference
picture. The lint and the reference pictures ran on the landed version.

- The whole desktop app library suite, `cargo nextest run --locked -p farhelm-gui --lib`, in two halves on two boat
  sandboxes: 5006 passed in all (runs 2aaf8c43-ec3c-43d5-bc93-a3a4a37fae40 and a9cde7e1-a636-404f-b8d6-26ece3b525dd).
  The 4 other tests in the suite are ignored by design.
- The tests of Farhelm's changes to the GUI library,
  `cargo test --locked --manifest-path vendor/gpui-pre/Cargo.toml --features test-support --test native_key_metadata --test driver_record --test hitbox_occlusion --test reduce_motion`,
  on a boat sandbox: 9 passed (run b7f1d5e8-b765-4528-99a0-a0449670ae4e). The patch file for this round's change to that
  library matches the checked-in code.
- The supervisor and protocol library suites, `cargo nextest run --locked -p farhelm-supervisor -p farhelm-proto --lib`,
  on a boat sandbox: 2567 passed (run f6a9b4ff-a873-474e-ae39-4ffcbed81301). The 13 others are ignored by design.
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed, on a boat sandbox.
- `python3 scripts/check-gui-goldens.py`, which compares every scene of the app with its reference picture: all match
  (run 1eb699cc-dd57-4a5c-8f55-ff5a2f34ba35). An earlier run of some of the scenes (run
  edbd34fd-908b-4342-bd95-e713d2338258) failed only on the setup check described in the notes for
  `screen-reader-labels`, before the landing corrected it.
- `cargo fmt --all --check`, `python -B scripts/check-test-sleeps.py` with the isolated interpreter,
  `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
  `python3 -B scripts/spec-for check`, `python3 -B scripts/check-gui-lints.py`, `python3 scripts/check-agents-md.py` and
  `python3 -B scripts/test-gui-agent.py` passed on the landed version.

Not a clean pass: `dprint check` on the changed Markdown files reports only an older entry in the archive of triage
decisions. That file's older records are not edited, so it was left alone.

Skipped:

- The helm library suite, the end-to-end tests, the smoke test that drives the real app, and the installer and
  provisioning tests, because this round changes only the desktop app and its copy of the GUI library.
- A Mac and a real screen reader. The landing has neither.
- On-demand CI. Landing does not require it.
