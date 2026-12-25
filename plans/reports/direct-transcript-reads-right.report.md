### What this was about

In the Farhelm interface, some replies did not show what the agent wrote or did. A reply line of three backticks, a
command and three backticks disappeared, and the rest of the reply was drawn as code. An edit to a large file could show
lines nobody touched as removed and added. A message that the host refused cut a reply in two, and a prompt that a newer
one overtook said `Turn complete` while the agent was still working on it. On 2026-12-24 you decided to fix all thirteen
of these findings, each with the smallest correction that makes it true, and approved the new wording of five rules.
This plan does that.

### Things you should know

**Reading replies**

- A line that starts with three or more backticks opens a code block only if there are no more backticks later in that
  line. Only a line with at least as many backticks closes it.
- Inline code in double backticks shows the backticks inside it. One link without its closing parenthesis no longer
  turns off the formatting in the rest of the line.
- A table indented by four or more columns, the same on every line, is drawn as a table at that indentation. The
  indentation never takes more than half of the room, and a copy leaves it out.
- A prompt sent with a recording has no stray `\r` row after its instruction.

**Links and clicks**

- In a line with two labels side by side, a path in the second one is shortened like any other.
- If a wider pane pulls a scrolled table back, a link that ends up under the resting pointer waits until the pointer
  moves. Clicking a refused file link again shows the same explanation again.

**Refusals, thoughts and turns**

- When the host refuses something you sent while the agent writes, the reply or thought goes on in one piece, with the
  refusal below it. The app and the host mark such refusals with a new kind of message. No release has shipped the
  current version of their protocol, so its number did not change.
- After a reconnect, a thought you opened can be closed again. That happens when the app can't tell which thought it
  was: the start of its turn is no longer in what the host sends, or the thought is in a loaded history from which
  earlier output was dropped, or which a Restart or a `/clear` followed. One click opens it again. The `/clear` case
  came up during the work and was not in the approved rule. It is now in the detailed rule for the app (R-W4Y0S).
- `Turn complete` goes away as soon as a prompt follows, also when the turn really came to nothing.
- An ordinary notice that arrives while the agent thinks no longer changes the `Thinking` heading to the words for
  finished thoughts.

**Long edits**

- An edit to a large file shows only the lines the agent changed. If the change itself is too long, its first lines are
  shown and a line below says: "This edit is too long to show in full. Any +/− counts above only include the lines
  shown."
- Edits recorded before the update can still show untouched lines as changed, because the part that was cut away then is
  not saved anywhere.
- If the first changed line is enormous on both sides, and the two differ only far into the line, no changed line is
  shown, only the message quoted above. I left it so because it takes a single line of more than about 16 KB on each
  side, and the message still says that something is missing. The rule now states it (R-BGGMT).
- One agent call can hold several edits, and Farhelm keeps at most 64 of them. The review found that a saved session
  holding a call with 512 edits would have lost them all after the update and shown a notice instead. That was unlikely
  given the limit of 64, and it is now fixed and tested.

### Open questions and possible follow-ups

Three findings had gained points after you decided on them. Your decisions don't cover those points, so each finding
stays in the review queue with only that part:

- **Code blocks fenced with tildes** are still shown as plain text (`one-line-code-fence-hides-reply-text.md`). The plan
  left tildes out.
- **An overtaken prompt whose turn did some work** can still get a heading such as `Worked for 12s`, although the agent
  may be working on it still (`overtaken-prompt-shows-turn-complete.md`). You decided only about `Turn complete`.
- **A call with more than 64 edits** still drops the rest without a word, and an edit that is too long doesn't use room
  that shorter ones in the same call leave over (`cut-diff-shows-untouched-lines-changed.md`).

### The PRs

- #6246: double-backtick code, unclosed links, and the stray row after a recording's instruction.
- #6248: one-line and nested code fences.
- #6252: indented tables.
- #6269: labels side by side, table links under a resting pointer, and repeated clicks on a refused file link.
- #6271: a refusal no longer splits a reply or a thought.
- #6275: thoughts that a reconnect can't identify are closed.
- #6278: `Turn complete` before another prompt, and the `Thinking` heading below a notice.
- #6279: edits to large files.

### Checks

Run now, on this Linux machine, with the stack rebased onto the `main` of 2026-12-25:

- `cargo nextest run -p farhelm-gui -p farhelm-proto -p farhelm-supervisor --lib`, limited to the Farhelm interface
  (`test(direct_agent)`): 1535 of 1536 passed; run `58b68ecc-67f7-492a-a530-f623cdf10285`. The one failure was my new
  test for the message about edits that are too long, which didn't set up the case it was meant to test. After
  correcting it I ran `farhelm-supervisor` again, the only part that changed: 537 passed; run
  `2ee4d137-7a41-4a92-8563-096b0ce16aa6`.
- `cargo nextest run -p farhelm --test e2e -E 'test(/^(direct_agents|direct_viewer)::/)'`: 34 passed; run
  `38413bca-0efb-476e-bdcf-98ca1d4ced4b`. After that run, only a code comment about that message and the message's test
  changed. One of the tests skips a part that needs zsh, which this machine doesn't have.
- The app's reference pictures of the Farhelm interface (`check-gui-goldens.py --scene 'direct-agent-*'`): all match;
  run `17b5896a-2ea2-4843-87b8-8563fb333f96`.
- Clippy for the app, the helm, the supervisor, the `farhelm` command and the messages between them, tests included:
  clean. The changelog format check and the test sleep check: clean. The spec tree check finds one error, in the queue
  file of another plan on `main`.

Reused from before the plan was blocked on the wording review (you have not reviewed an earlier version):

- That a saved call with 512 edits is lost without the fix: the new test fails without it, run
  `a05feb25-ac6a-41d3-9282-20786ac81663`. The rebase didn't touch that code.

Skipped, with the reason:

- The other reference pictures and the rest of the unit and end-to-end tests: the changes to the app are in the Farhelm
  interface, with one exception: the explanation for a refused file click in the terminal now comes from a different
  part of the app. The terminal's own tests passed with that change (run `f277a59f-d203-4401-8584-ddcbec449dbc`, where
  the one failure was a new test of the Farhelm interface that was itself wrong; it was corrected and passed in run
  `0e50c704-a017-4316-a079-2b735c7d31e8`).
- A conversation with a real Antigravity: it spends paid turns, and scripted agents cover these cases.
- The Mac, the installer and provisioning: nothing in the change is specific to them.

### Reviews

- **Code review** (Opus, high effort), once per PR, and once more for the rebase and the new sentence. Everything it
  found is fixed. It found no conflict with what landed on `main` meanwhile. The most important finding was in the PR
  about reconnects: when a loaded history was shown in full, every reconnect would have closed any section you had
  opened that holds only thoughts.
- **Spec-compliance review.** The first two PRs and the fourth change no rule and were not reviewed on their own. The
  third, fifth and seventh were clean, and the sixth was reviewed, then corrected locally. The review of the eighth
  found the lost call with 512 edits. The review of the whole stack then covered that fix, and asked for four
  corrections to rule texts and comments. Those were made and checked locally: they change no behavior and bring no new
  rules into play. After it came a few test references and wording fixes, checked the same way.
- **Rule texts that differ from the plan's.** None changes what you decided. Three rules gained a case that the plan's
  wording missed: a thought after a `/clear` (R-W4Y0S), a long unchanged line beside an insertion or deletion that is
  cut too, with the gap named above (R-BGGMT), and an edit with too many parts (R-PS4ZX). Two descriptions of how the
  app works now mention an indented table: what a row's height depends on (R-9AFFA), and when a link under the pointer
  is looked up again (R-NFHM0).
- **User-facing text review** (Gemini 4 Neon, high). It could not run on this machine, so this plan was blocked on it,
  and the landing monitor ran it for the whole stack. It had one finding, about the sentence below an edit that is too
  long. I took it, with one word changed: it suggested "The +/− counts above", but some calls saved by an older version
  show no counts, because their only edits come after the first 64 pieces, and no more than those are kept. "Any +/−
  counts above" is true for those too, and a test covers them. The answer to the block allowed such a correction without
  another review.

### Landing

#### What else landed

Five plans landed together in this round, and this one landed last. Before it came `direct-approvals-show-the-action`
(#6247, #6249 to #6251, #6270, #6272 and #6276), `containers-leave-nothing-behind` (#6234 to #6243, and #6307),
`files-arrive-whole` (#6281 to #6290) and `template-editor-refuses-bad-values` (#6302 to #6305). Two of them meet this
plan:

- `direct-approvals-show-the-action` also changes the Farhelm interface: it ends running steps and adds warnings. Its
  warnings stay in the conversation, so they are not mixed up with this plan's refusals, which don't. An approval still
  shows the whole edit, even where the conversation shows a shortened one.
- `files-arrive-whole` changes downloads from file links. A link that this plan holds back starts no download, so there
  is no notice for it.

Main had also gained work since this plan was built, and I read it against this plan:

- **Conversation history** (#6258, #6259, #6268, #6273, #6274 and #6277). #6259 keeps the history when a Restart
  interrupts the loading of a conversation. As after any Restart, a thought you had opened there can be closed again.
- **Dictation** (#6180, #6187, #6217 and #6244), **sandbox setup** (#6190, #6194, #6207, #6218, #6233 and #6245), and
  **export and import** (#6260 to #6267). They don't conflict with this plan.

The rest was bookkeeping of plans. What I merged by hand was lists of names in the code, history notes and open review
findings.

#### The landing's review

Three reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. They worked by reading. They found no bug, no broken rule, and nothing that needs a decision from you. One
followed the shortening of long edits through many cases and found none that shows an unchanged line as changed.

On their advice I corrected three open review findings that this plan had made partly out of date, in #6269 and #6279.
They stay open.

No on-screen text changed at landing, so the wording review was not repeated for this plan.

#### What changed in the report

- The spec check no longer reports an error.
- "More than about 16 KB on each side" is only right for a call with one edit. The edits in a call share the room, so
  with 20 edits a line of about 800 bytes is enough, and with 64 edits one of about 256 bytes. The two lines must also
  be equally long, and alike up to the point where they are cut. Then no changed line is shown, only the message that
  something is missing.
- The test results are from before the rebase onto this main. The run that showed that the test of 512 edits fails
  without its fix doesn't cover the merged code either, though the reviewer found that code intact.

#### Leftovers

The executor's three follow-ups still stand, with the reasons given in the report. Each is in the review queue.

From the landing's reviewers. I left all of these alone:

- **After a `/clear`, a thought can still open or close by itself in one rare case.** The new conversation has to show a
  thought before its first turn, and the app has to reconnect after that. The thought can then take over what you chose
  for an older one. I left it because the detailed rule accepts it (R-W4Y0S), and before this plan it could happen to
  more thoughts.

- **The message about a shortened edit can be out of sight.** It is the last line of the edit. While a long edit shows
  only its first 12 lines, you see "… N more lines" and the counts of added and removed lines, but not that the counts
  leave something out. You see it when you show the whole edit. I left it because the plan put the message there, and
  nothing shown is false.
- **While a code block arrives, its first one or two backticks can show for a moment.** They go when the third one
  comes. It was so before. I left it because it corrects itself at once.

#### Checks

Checks run now, on the five plans of this round together. What lands is the content of commit c269710b. Merging gives
the commits new ids. The first full set of checks ran on commit d1b61f48, all five plans rebased onto the newest main.
After it, the landing made the small fixes that the notes of these plans describe: an empty box over the terminal while
a recording uploads, and two refusals with a doubled full stop in the middle. So I ran the lints and the unit tests that
these fixes touch again, on commit f6110a3f. After that only words changed: two refusals about container hosts with the
tests that quote them, a comment, and two open review findings. One test also got a check for doubled full stops. So I
ran the helm's unit tests once more, on c269710b. The end-to-end tests and the reference pictures from before the fixes
still count, because the fixes don't touch what they cover.

On the test worker (Linux on arm64):

- On f6110a3f, with the fixes: `cargo clippy --locked --workspace --all-targets -- -D warnings` passed.
- On f6110a3f: the desktop app's unit tests, `cargo nextest run --locked -p farhelm-gui --lib`; 5623 passed, and the 19
  others are ignored by design (run c4cf9adc-0e7f-4bc8-9e2c-fe12e1a2237e).
- On commit 3e0188cf, which has all the fixes but not the last change of words: the two suites that drive the real app,
  `scripts/test-worker/test-worker.sh gui smoke lifecycle`. 48 of 49 steps of the first passed, and the step that pastes
  is always skipped on Linux (run 14c650ad-258d-470d-a5a3-c6f02d89a315). The second, which starts, updates and ends the
  app, passed (run afe72f47-6705-47b6-88c1-05a91eca3f37).
- On c269710b: the helm's unit tests, `cargo nextest run --locked -p farhelm-helm --lib`; 2496 passed, and the 2 others
  are ignored by design (run fce200f4-87f4-4ada-bc57-5f532db02903).
  `cargo clippy --locked -p farhelm-helm --all-targets -- -D warnings` passed too.
- On d1b61f48, before the fixes: the same lints passed, and so did
  `cargo clippy --locked -p farhelm --bins -- -D warnings`. The unit tests of the helm, the supervisor (the part of
  Farhelm on each host), the `farhelm` command and the code they share,
  `cargo nextest run --locked -p farhelm-proto -p farhelm-common -p farhelm-helm -p farhelm-supervisor -p farhelm -p farhelm-helm-client -p farhelm-desktop --lib --bins`;
  5864 passed, and the 15 others are ignored by design (run 884a6a4d-c941-454d-bc5e-1e44f609e5d9).
- On d1b61f48: of the desktop app's unit tests, 5620 passed and 2 failed (run 93128958-bc5a-4785-a4b4-2758c75f952a).
  Both failed because of the empty box, which is described in the notes of `files-arrive-whole`. It is fixed, and both
  pass now.

On a rented cloud machine (Linux on x86_64):

- On d1b61f48: all end-to-end tests except the one that builds a real container image,
  `cargo nextest run --locked -p farhelm --test e2e -E 'not test(/^podman_environments::/)'`; 657 passed, and the 114
  others are ignored by design or left out by that selection (run c51aedd7-e5c6-4f95-8223-04b40e2a9f52). Two of the 657
  checked nothing. One needs zsh, and the machine had none. The other is about a warning when Podman fails to stop a
  container, and it skipped itself again on f6110a3f (run 2e1ff54c-1903-4c0d-9e6e-90a0293195bb). See the next point.
- **Why that test skipped itself.** Before Farhelm uses systemd, it starts a small throwaway unit, kills it and waits
  until it is gone. If the kill comes before systemd has put the process into the unit, nothing is killed. Farhelm then
  waits 15 seconds and decides that systemd didn't answer in time. I confirmed this on the test worker with a script
  that does the same steps: the unit survived 82 of 100 kills sent as soon as systemd listed it, and none of 100 sent
  once systemd called it active. For a user, a first session could be refused after 15 seconds, and work on the next
  try; I conclude that from the code and haven't seen it happen. It is in main already, and no plan of this round
  touches it. I left it out of these plans for that reason, and will record it in `FLAKES.md` and `TODO.md` after this
  round. On c269710b, on the test worker, the test did run: 5 of 5 times alone (the first is run
  43a40099-45f1-4309-b2b8-ac263a2440d2), and in 2 of 5 runs together with the three others of its group (runs
  ce85036b-99d0-4b85-bed4-2e7931e28250 and b4c0f39b-b2e6-40a2-9e8f-6c7ed12dffd6). It passed each time.
- On f6110a3f: the helm's unit tests; 2496 passed, and the 2 others are ignored by design (run
  a7ce361d-5bc5-41cf-964f-29707587408d).
- On c269710b: the test that builds a real container image and runs containers with a real Podman,
  `cargo nextest run --locked -p farhelm --test e2e -E 'test(/^podman_environments::/)'`; it passed (run
  a2060bae-c517-4b9b-a0db-c35398bea784). So did the helm's 12 tests about forgetting a host (run
  c3839803-85a1-4911-bcbf-46aae207fd73).
- Before the first full set, `cargo check --locked --workspace --all-targets` failed once, because a new test did not
  fit main's version of the code it calls. It passed once that was right.

On the development machine:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py`, on d1b61f48; nothing differs (run
  42a51bf5-e676-4218-b700-95d1df1e45a6).
- These passed on c269710b: `python3 -B scripts/spec-for check` (0 errors), `cargo fmt --all --check`,
  `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `python3 -B scripts/check-gui-lints.py`, and
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter.
- `dprint check` (Markdown formatting) passed on the files that the landing changed. In the whole repository, it names
  only files that fail on main too.

Skipped:

- Anything on a Mac, because none was available. That matters most for `files-arrive-whole`, whose download mark has
  never been tried on one.
- Real agents. They cost money and need their own request. The tests use stand-ins.
- The new cases of `containers-leave-nothing-behind` on a real container host, such as a full disk or a removed host.
  The real Podman test covers the ordinary life of a container, not those.
- Trying the changes by hand in the running app. The tests draw the real window in a simulation, and the smoke test
  above drives the real app through its basic steps.
- On-demand CI. Landing does not require it.
