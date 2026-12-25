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
