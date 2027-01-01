# Show whether the agent has picked up a message

## What this was about

When you sent a message to a busy agent, Farhelm didn't say whether the agent had it or was still waiting for a tool
call or the turn. With Codex it was worse than silence. The message appeared in the conversation as soon as Codex
accepted it, even if Codex then dropped it because you stopped the turn. With Claude, a slow start put a warning in the
conversation after a minute, and a prompt blocked by one of your own hooks just ended without a word.

Now, a few seconds after you send it, a dim line under the message says what it waits for. The line disappears when the
wait is over:

- **Codex (Farhelm), message sent during a turn:** it stays dim at the end of the conversation with
  `Waiting for the current step · 12s` until Codex adds it to the conversation. Then it moves to its place there. One
  sent with Queue says `Waiting for the turn to end · 12s`.
- **Claude (Farhelm), message sent during a turn:** `Waiting for the turn to end · 12s`. Once Claude has the prompt but
  hasn't started, the line above the prompt editor says `Waiting for Claude`, and after 10 seconds
  `Not picked up yet · 12s` shows under the message. The warning after a minute is gone.
- **Antigravity (Farhelm), message sent during a turn:** `Sent, can't confirm pickup`, without a time, since Antigravity
  doesn't say when it reads one. It goes away when a later answer shows that Antigravity has read the message.
- **A Claude hook blocks the prompt:** an amber line that stays, `Blocked by a Claude hook:` and the hook's reason.

## Things you should know

- **Upgrade the helm and supervisors together.** As with every protocol change, a helm and a supervisor on different
  sides of it can't connect, so you can't reach a host's sessions until both are upgraded. Running sessions keep going
  meanwhile.
- **The hook line needs a session started or restarted after the upgrade.** A Claude session that was already running
  keeps the helper program it started with. There a blocked prompt still ends without an explanation.
- **Stopping Codex with an unread message now tells you.** You get Farhelm's existing warning that the agent may not
  have got it, and pressing Up in the prompt editor brings the text back. Before, the message stayed in the conversation
  as if it had been sent.
- **The 16-message limit is reached a little sooner with Codex.** Messages it accepted but hasn't added yet now count.
  So the seventeenth during one long step is refused with the usual words, and your draft stays in the editor.
- **You can't take back a message Codex has accepted,** and it doesn't count as queued, as before. Escape stops the
  turn.

**The comparison with the mock.** The mock is the [animated design](https://snippets.scode.org/s/farhelm-prompt-pickup/)
you approved and made part of being done. A name like `codex@14` means its Codex scene, 14 seconds in. I compared all 19
agreed frames with the real app side by side, at the wide and the narrow size, and again on the finished code. Every
frame matches in words, the row a line belongs to, place, alignment, mark, color, dimness and delays. The mock's five
other frames show ordinary turns before and after, where no line belongs, and the app shows none. What differs, per
frame:

| Frames                                          | Result                                                                                                      |
| ----------------------------------------------- | ----------------------------------------------------------------------------------------------------------- |
| `codex@5`, `codex@14`, `codex@24`, `codex@36.5` | Match.                                                                                                      |
| `codex@56`                                      | Matches, no trace of the wait. The app sums up finished work its own way and counts an edit as a tool call. |
| `turn@14`, `turn@24`, `turn@38`                 | Match.                                                                                                      |
| `turn@43`                                       | Matches. The finished turn's summary is the app's own (`Turn 39s`).                                         |
| `idle@5`, `idle@14`                             | Match.                                                                                                      |
| `idle@82.5`, `idle@88`                          | Match. My fixture makes the older answer above them 5 minutes old, where the mock has 4.                    |
| `hook@2.6`, `hook@5`, `hook@12`                 | Match.                                                                                                      |
| `agy@14`, `agy@40`                              | Match.                                                                                                      |
| `agy@24`                                        | Matches. My fixture is one second further on (`11s` and `16s`, where the mock has `10s` and `15s`).         |

Every frame also has the differences you asked for or left to the app: the Experimental notice and Codex's Queue button
stay, the strip, spacing, wrapping and spinner are the app's, `can't` has a plain apostrophe, and the sample text is
mine. One more that the plan doesn't name: the app draws prompt text in a very light gray (`#eaeaea`) where the mock has
white. That is how the app already draws every prompt, so I left it.

The delays felt right in the captures. Three seconds keeps the line away from a message that Codex or Claude takes at
once, and ten seconds doesn't accuse Claude of anything during a normal start. These are still pictures with made-up
events, so a day of real use is the better judge.

Codex still behaves as the plan describes. I read the source of the released 0.180.0 and of the newest prerelease,
0.181.0-alpha.34. Both take a waiting message just before the next request to the model, announce it only then, and drop
unread ones when the turn is interrupted. No real agent ran for any of this.

## Open questions and possible follow-ups

**The effort.** This plan was one step in making Farhelm's own conversation view for Codex, Claude and Antigravity easy
to follow. I recommend going on with that effort as planned, with no more work on pickup for now. Every agent now says
as much as it reports. The one thing missing, a time or a confirmation for Antigravity, needs Antigravity to report
reads. Look again when it does. Nothing learned here changes the order of what comes next, text selection and then saved
conversation history. Saved history should keep the blocked-prompt line, which is part of the conversation, and leave
out the waiting lines, which aren't.

- **The full-queue message says "queued" for a message that isn't.** It reads
  `Too many prompts are queued. Wait for some to finish and try again.` With Codex it can now count messages that Codex
  accepted and that don't show as queued. The wording review suggested "waiting". I left it because the plan says to
  keep today's words.
- **You can't read a hook's reason past 300 characters.** You accepted that with the mock. I left it alone.
- **If a Claude hook drops a message that arrives in the middle of a turn, Farhelm can't say so,** because Claude
  doesn't report it. Messages you send from Farhelm aren't affected, since it holds them until the turn ends. I left it
  because only Claude can change it.

## PRs

- [#7553](https://github.com/scode/farhelm/pull/7553/changes) makes the supervisor keep and report what each message
  waits for, and keeps a Codex message waiting until Codex adds it.
- [#7561](https://github.com/scode/farhelm/pull/7561/changes) says when a Claude hook blocked a prompt, and why.
- [#7562](https://github.com/scode/farhelm/pull/7562/changes) shows the waiting lines and `Waiting for Claude`.

## Checks run, reused and skipped

Everything slow ran on a rented Linux machine through the test recorder, with four test slots and no retries.

- **Supervisor and protocol, final code:** all 3,961 tests passed (d2348bb7-8f2c-4eae-8ff1-1bd8c6995542). So did the 37
  end-to-end tests for the agent conversation view (040148f5-80f1-4d59-87bf-3dfb56ef2e3c). One of them skipped its check
  under zsh, which that machine doesn't have. This plan doesn't touch it.
- **Desktop and its helm client, reused:** all 8,631 tests passed on the finished stack before the last review fixes
  (a36c6888-2ff6-4fa4-83bd-9b05055918f7). Since then only comments, tests and reference pictures changed in the desktop
  app. I reran the 1,602 tests of the conversation view after the test changes, and they passed
  (03b16d1c-0791-4c23-a14e-66ee473e2fb5).
- **The second PR without the third:** the 257 Claude tests (2a5c9ab6-b403-42db-ba70-a80cfad3fd0f) and 1,586
  conversation view tests (6c297054-466e-4975-89b0-bf226aba5879) passed, before the last review fixes.
- **Claude's helper program:** all 113 tests of its three versions passed on the final code
  (ddd7ab81-420d-492a-9ba2-2754ac0f534a).
- **Pictures:** I added 20 reference pictures for the new lines and looked at each one. None of the 900 existing ones
  changed. The pictures for the mock comparison came out identical on the final code.
- **Lint:** clean except for three lints that already failed on main when this plan started. Main has since fixed them
  (#7556), so the landing should run the full check.
- The test delay, spec, instruction file, changelog and formatting checks passed.

Two supervisor tests failed in an earlier full run (f35e1c77-6bb3-4c6b-a712-04d34d2c57d1) and passed in the final one.
One (`github_checkout_dispatch_paths_preserve_authority_and_require_configuration`) is a known flake that `FLAKES.md`
lists as open. The other (`claude_report_survives_the_former_claim_deadline`) failed once on a busy machine and then
passed 20 times alone and 4 times under load. I don't know why it failed. This plan doesn't touch what it tests, and one
failure isn't enough for a `FLAKES.md` entry.

I skipped real agents, which cost vendor turns and need separate permission, and Mac hardware, because the changed code
is shared and has nothing specific to the Mac.

```sh
cargo nextest run --locked -p farhelm-proto -p farhelm-supervisor --lib
cargo nextest run --locked -p farhelm --test e2e -E 'test(direct_agents::)'
cargo nextest run --locked -p farhelm-gui -p farhelm-helm-client --lib
cargo nextest run --locked -p farhelm-gui --lib -E 'test(direct_agent)'
node --test crates/farhelm-supervisor/src/direct_agent/claude-v1.test.mjs crates/farhelm-supervisor/src/direct_agent/claude-v2.test.mjs crates/farhelm-supervisor/src/direct_agent/claude-v3.test.mjs
```

## Review gate

**Code and look.** An independent Opus reviewer read each PR, and everything they found is fixed. The most useful catch:
a message that Codex took in the meantime would have kept a dictation from sending itself. The reviewers of the two PRs
that draw something also judged the captures against the mock and passed every frame.

**Spec compliance: reviewed, then verified via delta review, then corrected locally.** The review of the whole stack
found three things to fix. One was visible: a hook's own words were cut off at an indented line that starts with
`Original prompt:`. The follow-up review of those fixes found that one new test could pass by luck of timing, and one
rule sentence that promised too much. I fixed both as the reviewer proposed. That changed no behavior. The corrected
test then passed 20 times alone and 3 times on a busy machine.

**Wording.** The Gemini review had nothing against the new words in the app. I took its four suggestions for the
changelog and declined two about the full-queue message (see above).

**For landing.** Main changed how the code stores the conversation state sent to the desktop app
([#7556](https://github.com/scode/farhelm/pull/7556/changes), `DirectAgentOutput::Snapshot` is boxed). After the rebase
this stack needs the same mechanical change, mostly in tests, or it won't compile. Nothing changes for users.

### Landing

This was the only plan in the round. While it was being built, main gained Codex's own names on subagent rows (#7550),
clearer guidance when a host changes during Uninstall (#7551), prompt history that survives a cancelled input-method
edit (#7554), the sleeping-host label beside Restart and Replace (#7555), a correction to the rule about what Farhelm
may still send after an agent fails to start (#7548) and the cleanup that makes Clippy pass again (#7556). During the
landing it also gained Claude (Farhelm) starting in your home folder (#7564). The rest was planning, review notes and a
larger machine for the release tests (#7545, #7546, #7547, #7549, #7552, #7557).

**One of these would have been undone.** Claude (Farhelm) talks to Claude through a small helper program, and this plan
gives new sessions a new version of it. It was copied from the old one before #7564 fixed that one, so every new session
would again have refused to start in your home folder. I carried the fix and its tests over, and both changes now work
together (#7561). Another agent session pointed this out while I was landing. A side benefit: #7564 changed the old
helper in place, so a host that had run a development build with the earlier copy would have refused new Claude
(Farhelm) sessions until someone deleted that file. New sessions no longer use that helper, so they start.

The rest doesn't affect this plan. I checked everything main gained against it, and so did an independent reader. The
rebase had conflicts where this plan and main had edited the same text, and none needed a decision. I kept both sides'
wording in the rules and history, and both the subagent rows and the new waiting lines still refresh the conversation
view. The Clippy cleanup, which the executor expected to need changes across this plan, needed one in a test.

**I fixed a bug that this plan would have introduced for Codex messages.** If a host's supervisor is down for a while,
it can lose some of Codex's output. It then reads the conversation's history back from Codex. If you had sent a message
during the turn and the turn ended before that history was read, Farhelm decided too early that Codex had dropped the
message. It left it out of the conversation and warned that the agent may not have got it, even when Codex had read it.
Now the turn stays open until the history is read. Then the message appears where Codex read it, or you get the warning
because Codex didn't add it. The same change fixes an older problem in that situation: the rest of the turn's output
could appear below the end of the turn. And if the history can't be read at all, a turn that Codex had completed still
says so, instead of “Turn cancelled”.

One case still warns you about a message that Codex may have read. If you gave Codex a goal, it can start the next turn
by itself. If it does that before the history is read, Farhelm stops waiting and lists the message as uncertain, and
recovered output of the first turn can still appear below its end. I chose that because the new turn needs its own Stop
button and permission questions right away. It needs a goal, an unread message and lost output all at once, so it should
be rare. All of this is in #7553.

I had the whole change reviewed against the specs after the rebase, because its own review came before the conflicts and
the helper fix. That review found the lost-output bug above. I then had each round of fixes reviewed by fresh readers,
three times. The first found that my fix could hide a goal's next turn behind the finished one, without its Stop button
and permission questions. The second found the wrong “Turn cancelled”. Both are fixed, and the third found no more bugs.
I added the two test improvements it suggested.

I also repaired the opt-in test that runs this against the real Codex. It waited for the message to appear while a
command was still running, but with this plan it appears only after the command, so the test would always have failed.
It now waits for the waiting line first and then checks that the message appears once. I only compiled it, because
running it costs vendor turns and needs your go-ahead. There were three smaller fixes. Four comments named the previous
format of Farhelm's saved session state. The tests of the older helper now also run against the new version. And the
product history now records your decision to drop Claude's one-minute slow-start warning.

**Two other changes on main had left screenshots out of date.** The comparison of the app's screenshots failed for four
launcher and Settings scenes, in light and dark, that this plan doesn't change. Main had the same mismatch. Their new
text is intended: the “Host: Suspended” label beside Restart (#7555) and the home-folder wording (#7564). I looked at
each picture and refreshed them here (#7562), so the comparison passes again.

There are two leftovers. The first is the goal case above with one difference: Codex's reply accepting your message was
itself in the lost output, so Farhelm doesn't know whether Codex took the message at all. If Codex then starts a turn
for a goal, that turn has no Stop button until the history settles the question, and Farhelm declines its permission
requests without asking you. If yet another turn starts before then, the session fails. Main already behaves this way,
and it should be rare. I left it because fixing it means deciding how Farhelm shows a new turn while the earlier message
is still unsettled, which is beyond this plan. The second is that the docs website doesn't describe the new waiting
lines yet. Code changes don't edit those pages, so this is for the next docs refresh.

On Linux x86-64, with four test slots and no retries:

- The supervisor's and shared protocol's library suites, on the final code: 3,974 of 3,975 tests passed with no runtime
  skips (run `90d14c39-d4bc-42e5-9629-1f1eb98fd2fa`,
  `cargo nextest run --locked -p farhelm-proto -p farhelm-supervisor --lib`). The one failure is a known flaky test,
  described below. Only the screenshot list changed after this run.
- The desktop app's whole library suite and its client library, after the rebase: all 8,638 tests passed (run
  `480cbe03-b3a8-42de-9850-b185ad2a693e`, `cargo nextest run --locked -p farhelm-gui -p farhelm-helm-client --lib`). I
  reused this result. The landing's fixes after it don't touch the desktop app. Main's home-folder fix changed wording
  in Settings and the launcher, so I ran those 1,989 tests again with it, and all passed (run
  `fd7ef2ac-b880-4443-b12a-39c39a175b1c`,
  `cargo nextest run --locked -p farhelm-gui --lib -E 'test(settings::) + test(launcher::)'`).
- The end-to-end tests of agents in the Farhelm pane: all 37 passed (run `fc1a5fe9-784d-4c63-9a46-163edf5d16e3`,
  `cargo nextest run --locked -p farhelm --test e2e -E 'test(direct_agents::)'`). One of them skipped its zsh part,
  because that machine has no zsh. I reused this result too: afterwards only the ending of a turn in a failed Codex
  session changed, which the supervisor's suite covers.
- The tests of all three versions of the Claude helper program, as they landed: all 164 passed (run
  `1b17944e-7379-4530-b49b-b5bcc413198e`, `node --test` on the three `claude-v*.test.mjs` files).
- Clippy with warnings as errors, on main after the landing, for every crate except `farhelm-desktop`: clean
  (`cargo clippy --locked --workspace --exclude farhelm-desktop --all-targets -- -D warnings`).
- The first and second PR each compile on their own.
- The screenshot comparison, on the revision that landed: all 920 pictures match (run
  `0d6633f4-cf2b-4e88-8267-d2cc611313d0`, `python3 scripts/check-gui-goldens.py`). Before I refreshed the old pictures,
  it failed only on those (run `4ecab4de-8c33-4564-98bf-da0c30c15bcf`).

Each Codex fix has tests that fail without it: five for the lost-output bug (run
`80b00d37-36e3-458c-8f26-7354dd239b4a`), two for the goal turn and the order of the history (run
`22941d77-e88d-4912-bace-3db4253d0c10`) and two for the wrong “Turn cancelled” (run
`c4f06b40-609c-4e09-921e-c5c54361c97b`). I took each fix out on purpose for these runs.

The failure is `github_checkout_dispatch_paths_preserve_authority_and_require_configuration`, which this plan doesn't
touch. `FLAKES.md` and `TODO.md` already have it, with a known cause. It also failed in an earlier run of the same suite
(run `8598c4d8-bd75-444c-b055-3b7d6c21210b`). Run alone, it passed after each failure (runs
`fea37860-b74f-4174-8f9c-c8f5dc1bda40` and `d9a72fd3-3294-4003-8eb6-b15f317ae292`).

`cargo fmt --check`, the test delay check, the changelog format check, `python3 -B scripts/spec-for check`,
`python3 -B scripts/todo-picker.py check`, `python3 scripts/check-agents-md.py` and `dprint check` on the changed
Markdown all passed.

I skipped real Codex and Claude sessions, which need your go-ahead. I didn't repeat the user-facing text review, since
the landing changed no wording in the app.
