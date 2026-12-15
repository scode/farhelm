### What this was about

Four trailing-review findings about a direct agent's prompt editor, triaged as `fix code` and planned together because
they all concern what comes back into the editor when you move through the prompt history (Up and Down), when a prompt
is handed back to you (taken back from the queue, refused, or cut off by a reconnect), and what the editor keeps for the
session when you switch away and back.

- Commands with hidden characters came back half escaped. A direct agent can offer a multiword command, or one whose
  name holds an invisible or direction-changing character. After you ran one, recalling the prompt with Up or getting it
  back after a reconnect escaped only the first word, so hidden characters later in the name reached the editor
  unescaped, even after the agent stopped offering the command.
- Look-alike command names were mixed up. An agent can offer both a name holding a hidden character and one spelled with
  that character's escape notation, which is how the editor shows the first. Recalled, the two looked the same, and the
  finding said Enter on one could send the other.
- A recalled setting could replace your draft. Recall a bare `/model` or `/effort` with Up, press Enter (which fills in
  the setting's choices), then Down: your own text came back on screen, but switching to another session and back opened
  the editor on the setting command, and your unsent prompt was gone.
- A late upload could replace your draft. Type a prompt, attach a file, press Up to look at a waiting prompt; if the
  agent then failed to start and the upload finished afterwards, the session kept the recalled prompt with the file, and
  your own prompt was gone.

The maintainer's triage decision for all four was to fix the code under the existing rules (the rule that a history walk
never touches the kept draft, and the rules on escaping agent-controlled text). There was no size limit on the fixes; a
fix that turned out much more complex than planned was to come back to you as a block instead (none did).

### Things you should know

- Restored command names. For each agent session, and only until the Farhelm UI is reloaded or reset, the editor now
  remembers which command each of your 64 most recent prompts was sent under (or that it was typed as plain text). A
  recalled or handed-back prompt's whole command name comes back escaped, exactly as Tab would write it; a prompt you
  typed comes back byte for byte. History without such a record (prompts from before a reload, sent from elsewhere, or
  beyond the 64) falls back to the commands the agent offers now. For an older prompt that starts with a `/` command
  name, when nothing proves where the name ends and something hidden follows it, the whole stretch a name could fill (up
  to the first tab or line break, at most 256 bytes) comes back escaped, which can include your own hidden characters in
  older history; Enter then sends that prompt as shown, notation included. That is the plan's approved handling of old
  history it cannot read with certainty (show hidden characters rather than guess a command name), and it applies only
  to prompts with no record. Such an older prompt is still sent to the agent, not run as a Farhelm command, while its
  first word is intact: deleting or editing its arguments never lets Enter run Farhelm's own `/clear` in place of
  sending it (the whole-stack review caught that case before delivery). Editing an old `/model <value>` prompt down to
  `/model` plus any single word still opens Farhelm's model choices, as it always did for a prompt that reads as a
  setting.
- Look-alike names. The "Enter sends the other command" half of that finding was already fixed by this stack's first PR,
  while the agent still offers both commands: a name is read back as the agent's command only through its record of the
  exact name Farhelm wrote. The display half is fixed: the two names now show differently in the editor, and each
  recalls and re-sends as itself, through Up, a reconnect and Ctrl+C, for prompts the editor has a record of while the
  agent still offers both. Two exceptions, both under the follow-ups: the agent withdrawing the hidden-character
  command, and older history without a record, for commands the agent no longer offers. The escaping rules' promise that
  the two names never look alike was narrowed to match: it now covers names Farhelm places from its own record or from
  the commands the agent offers now, and says an older prompt with no record shows as it was sent, so look-alikes can
  still look the same there.
- Drafts during a history walk. While you are looking back through the history, whatever the editor does on its own (a
  setting filled in, a file finishing its upload, a chip removed) keeps your own draft for the session, with the current
  attachments, never the entry on screen. A prompt handed back to you while you are looking back now goes to the history
  instead of joining your draft, as it does when your editor already holds text. And when the prompt you were looking at
  goes away (the agent failed to start and dropped its waiting prompts, or the prompt was taken back elsewhere), Down
  now brings your draft back. Before, Down did nothing there: after a restart the editor came back on the gone prompt,
  and the only way out was to edit it, which made it your draft in place of your own text.
- The fix for the upload finding landed in the setting-command PR, because both bugs went through the same save path.
  The upload PR pins that case with tests and adds the restart fix above. Another possible fix was to end the history
  walk when the agent fails to start; this stack does not, because the editor is not shown while the failed session is
  open, so nothing can be typed into it, your kept draft is already correct, and keeping the walk is what lets Down
  bring your draft back after a restart.
- The restart fix also fully fixes a separate queued review finding (Down doing nothing after a failed start emptied the
  history), which was scheduled in the pending plan `direct-agent-surface-and-composer` (its 13th planned PR). That
  finding left the review queue with this stack, and its triage outcome is archived as fixed here, so that planned PR
  has nothing left to do; that plan's file still lists it (follow-up below).
- The plan predates the move of direct-agent prompt queueing into the supervisor, which landed just before this stack
  started. Waiting and in-flight prompts are now part of the history the editor walks; the findings' line numbers and
  their "queued locally" premise were out of date, and the fixes were built against the current code.

### Open questions and possible follow-ups

- Recalling a prompt does not always run the same command again. If the agent stops offering a command whose name holds
  a hidden character but still offers its look-alike (the name spelled in escape notation), the recalled prompt shows
  the name escaped, which is the look-alike's spelling, and Enter runs the look-alike. Options: accept it (what you see
  is exactly what is sent, and the original command is gone anyway), or refuse to send such a prompt with a notice (new
  behaviour, one more refusal case for an agent that offers two commands spelled to collide). Recommended: accept it,
  since the case needs an agent that offers such a colliding pair and then withdraws one.
- Leaving a history walk any way other than Down loses the draft you had before the walk: sending a recalled prompt,
  running a recalled `/model <choice>` or `/clear`, or pressing Ctrl+C on a recalled entry all end the walk without
  putting your draft back or into the history. This is old behaviour and was outside these findings, but the rule says
  leaving a walk restores what you had typed. Either the editor keeps that draft (for example in the history, as Ctrl+C
  does with an ordinary draft), or the rule is narrowed to Down and the loss becomes an accepted gap. Recommended: keep
  the draft in the history, matching what Ctrl+C already does with an ordinary draft; narrowing the rule would make
  silent loss of typed text official. That is your call.
- While looking back at a recalled prompt that has no text (a prompt of attachments only), Escape and Ctrl+C treat the
  editor as empty even when your draft is not: Escape takes back a waiting prompt or stops the turn, and Ctrl+C stops
  the turn instead of clearing. Old behaviour; possible follow-up.
- After a failed start and a restart, the editor still comes back showing the waiting prompt the failed run dropped,
  because the history walk survives the failure on purpose (that is what lets Down bring your draft back). Pressing
  Enter there sends that prompt to the new run, and typing into it makes it your draft, as editing any recalled entry
  does. Sending takes your own key press, so it is not an automatic resend, and it predates this stack. Possible
  follow-up: when a restart brings the editor back, end the walk and show your draft right away. That keeps the draft
  without needing Down; the cost is that the dropped prompt is no longer on screen to send again. Recommended, as a
  small change.
- A file that finishes uploading after the agent failed to start is now kept with your draft, but it is still not shown
  (no chip, no notice) while the failed session stays open. That is a separate queued review finding, scheduled as the
  12th planned PR of the pending plan `direct-agent-surface-and-composer`, and this stack leaves it to that plan.
- The pending plan `direct-agent-surface-and-composer` still lists the empty-history fix this stack delivered as its
  13th planned PR. Its executor would find the finding gone from the queue and the work done. Recommended: drop that
  step from the plan in a revision before it is picked, so nobody spends a PR on it; leaving it costs only the
  executor's time to notice.
- In older history (from before a reload, sent from elsewhere, or beyond the last 64 prompts), a prompt sent under one
  of two look-alike commands that the agent no longer offers still looks the same as the other when recalled. Possible
  follow-up.
- The remembered commands stay in memory until the UI is reloaded or reset, including those for sessions you delete.
  They are small (64 entries per session) and never written to disk.

### PRs

- [#5615](https://github.com/scode/farhelm/pull/5615/changes) escapes the whole command name when a prompt comes back
  into the editor, and keeps an edited older prompt from running as a Farhelm command (finding
  `trailing-slash-hidden-recall.md`).
- [#5617](https://github.com/scode/farhelm/pull/5617/changes) keeps look-alike command names apart when recalled
  (finding `trailing-slash-literal-escape.md`).
- [#5620](https://github.com/scode/farhelm/pull/5620/changes) keeps your draft during a history walk when a setting
  fills in or anything else changes the editor on its own, which also fixes the late upload (finding
  `trailing-recalled-command-draft.md`).
- [#5630](https://github.com/scode/farhelm/pull/5630/changes) pins the late-upload case with tests and lets Down end a
  walk whose prompt went away (finding `trailing-startup-history-upload.md`, plus the separately queued
  `trailing-startup-empty-history.md` described above).

### Checks

Rust tests ran through the recorder
(`python3 scripts/record-test-run.py --runner nextest --kind development -- cargo nextest run -p farhelm-gui --lib -E <filter>`),
narrowed to the direct-agent editor and the per-session drafts store, which is all the stack touches.

- Run on the final code (since then only one code comment and the triage archive record changed, so these still apply):
  the direct-agent and drafts modules, 350 of 350 passed (run 8568e908); `cargo fmt --all -- --check`,
  `cargo clippy -p farhelm-gui --all-targets -- -D warnings`, `python -B scripts/check-test-sleeps.py` (0 delays without
  a rationale), `python3 releasing/check-changelog.py format`, `python3 -B scripts/spec-for check` (0 errors; its
  warnings predate the stack).
- Run per PR while building, each new test shown failing without its fix first:
  - escaping the whole command name: failing runs dc16bad9, 9c418e4b and others while developing; module runs ade3ce30,
    a06fd2e1, 8c53d65e; the later fix that keeps an edited old prompt a prompt failed without it (cf466734) and passed
    (4cda42b8, module run fb8ae21d);
  - look-alike names: failing 0be4fb70, passing 8890d219, module runs 19a8e0a0, f900e9d5, 9911f82b;
  - recalled setting: failing 31378807 and 3b2aaa62, passing f2d4df29 and a196a9ec, module runs 3bd5b964, 1e23620c;
  - late upload: failing 0e4cd680 (with the previous PR's save-path change disabled) and a673a6e4, passing 6ad40a59,
    module runs 3e9b5622, 0dee4489.
- Earlier failing runs are kept as development evidence; none is a flake.
- Skipped: the rest of the Rust workspace, the JavaScript, desktop, installer and provisioning tests. Nothing outside
  the GUI's direct-agent editor and its in-memory drafts changed: no wire message, database, supervisor or helm code.

### Review gate

Every PR had an independent code review by a fresh Opus 5.5 reviewer at high effort, and every finding was fixed or went
into the follow-ups above.

- Escaping the whole command name: the first review found a blocking problem. The first fix escaped everything a name
  could cover for every prompt, including ones you had just sent or typed, so your own hidden characters in arguments
  (an emoji joiner, a direction mark) came back escaped and would have been sent as notation. The PR was reworked to
  remember which command each prompt went out under, and a second fresh review found no blocking issue; its findings
  were fixed.
- Look-alike names, recalled setting: no blocking findings; the fixes added tests and tightened wording, and one editor
  case found there (a prompt handed back during a walk over an attachments-only entry joining your draft) was fixed. One
  item from each went to the follow-ups above (the withdrawn look-alike, and leaving a walk by running a recalled
  command).
- Late upload: one blocking finding, the dead walk after a restart described above, fixed in that PR.

Spec-compliance review, per PR and on the whole stack:

- Escaping the whole command name: reviewed, then verified via delta review (a code fix the review asked for was checked
  by a fresh delta review, which came back clean).
- Look-alike names, recalled setting, late upload: each reviewed, then corrected locally (rule wording brought in line
  with the reviewed behaviour, no behaviour change).
- Whole stack: reviewed, then verified via delta review. The full review found the edited-older-prompt case (deleting
  the arguments of an old prompt whose argument held a hidden character could make Enter run Farhelm's own `/clear`),
  fixed in the first PR with tests, and the over-broad "look-alikes never look the same" promise, narrowed as described
  under look-alike names above. A fresh delta review of those fixes came back clean, with record-only notes that are in
  the follow-ups above. After it, only one code comment changed.

### Landing

#### What else landed, and how it met this plan

Since this plan's stack was based, main gained no other plan. Besides bookkeeping it took the v0.47.0 release notes and
a fix to two supervisor test fixtures on macOS. This plan was the only one in the round, and the stack rebased without a
conflict; each PR's own changes were identical before and after.

The cross-plan review, the monitor's and an independent one, found two interactions, both fixed in the landing:

- **The release.** v0.47.0 contains this stack's base, so all four bugs shipped in it. Three of the stack's release-note
  drafts told the release curator the bug never shipped in a stable release (and could be folded into the slash-command
  menu's entry), and the fourth said it was not verified. The landing replaced those sentences in each PR's draft with
  "shipped in v0.47.0", so the curator writes each as a fix of released behavior.
- **Two review findings queued after the stack was based.** A trailing code review recorded two problems this stack
  fixes: a recalled or put-back prompt whose agent command name has a space leaving hidden characters unescaped (fixed
  by the first PR's whole-name reading), and a prompt put back after a reconnect replacing your draft while you look
  back through the history (fixed by the third PR, which counts a history walk as an occupied editor). The landing
  removed both from the review queue in the PRs that fix them (#5615 and #5620), so they do not reach triage.

#### Reviews at landing

The spec-compliance review ran on the rebased stack as one reviewer. It found the stack's rule edits as planned and
asked for two wording fixes in this work, neither changing behavior:

- The desktop app's rule on reading a recalled prompt's command name said the editor keeps a record for each of the 64
  most recent prompts. It keeps one per distinct prompt text, the newest send deciding, so the rule now says that (in
  #5617). The difference shows only when the same text was sent twice, once under an agent command and once typed: the
  recalled earlier prompt then reads as typed. What is sent stays the same either way.
- The desktop app's rule on prompts cut off by a reconnect still said such a prompt comes back into any empty editor.
  Since #5620 a history walk counts as an occupied editor, so the prompt is named in the note and kept in the history
  instead; the rule now says so (in #5620).

Both fixes follow from code and rule detail already reviewed in this stack, routed no new rules and pass the spec
checker, so they were corrected locally without another review: reviewed, then corrected locally. The review also
recorded, for the record only, the old gap the report already raises (leaving a history walk other than with Down drops
the draft you had), and that the claim reason for the drafts store's file predates this stack.

#### Things you should know

Nothing in the executor's report became untrue at landing, apart from the release-note drafts' claim above. The report's
follow-ups stand as written, including the recommendation to drop the empty-history step from the pending plan
direct-agent-surface-and-composer before it is picked.

#### Checks

Checks run now, on the plan's rebased stack before the landing's fixes:

- On the arm64 Linux test worker: `cargo clippy -p farhelm-gui --all-targets -- -D warnings` (clean), and through
  `python3 scripts/record-test-run.py`, the desktop app's direct-agent and drafts tests
  (`cargo nextest run -p farhelm-gui --lib` filtered to those two modules, a0839f37: 350 passed).
- Locally: `python3 -B scripts/spec-for check` (0 errors); `cargo fmt --check`; `dprint check` on the changed files; the
  changelog lint; `python -B scripts/check-test-sleeps.py` (0 unexplained).

Checks run now, after the fixes: every local check in the previous item again, and the spec routing of the fixes against
the reviewed head (nothing newly routed).

Reused: the worker's clippy and test runs above. The fixes changed only spec text, release-note drafts and the review
queue, which neither builds.

Skipped: the rest of the Rust workspace and the JavaScript, desktop, installer and provisioning tests. The stack changes
only the desktop app's direct-agent editor and its in-memory drafts, and what main gained since its base (release notes
and two supervisor test fixtures) shares no code with it.
