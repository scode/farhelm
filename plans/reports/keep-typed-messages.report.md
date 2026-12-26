## What this was about

When a chat lost its connection, Farhelm could drop a message, return one the agent might already have read, or lose the
warning on Restart. Two messages with the same text could have different files and different outcomes. The host now
records what happened to each message by ID. The app keeps its copy until it can account for that send. It never resends
one on reconnect.

## Things you should know

- Press Up to recall the text of messages the agent missed or may have missed, including after Restart or reopening the
  app. Check the conversation before resending anything marked uncertain. Add files again. A files-only message gets a
  warning with a count and has no text to recall. Up restores text alone. After Restart, the host may still have the
  recording path, but it saves no extra copy of the audio for recovery. Attach the file again if available or record it
  again if it is gone. Escape can return a waiting prompt with its files and recordings directly to an empty editor. If
  a draft is in the way, the returned prompt goes into history as text alone.
- The host keeps up to 128 undelivered messages per session, within 1 MiB encoded. A warning tells you when the oldest
  go. A message whose original row is already gone or whose text cannot fit can have a warning without recoverable text.
  With 64 sent messages still unread, the host refuses further sends.
- A successful `/clear` removes the old conversation's undelivered messages. While the agent opens a conversation, the
  app holds new messages, even if an earlier settings change finishes in the meantime. If the clear fails, they come
  back. Restart can now proceed while a clear holds messages, subject to the usual check for a working agent.
- Drafts and messages the host never saved survive switching sessions in the same window. Closing the app or resetting
  the window's connection to the helm can lose that local copy. Up still reaches local drafts before later sent
  messages, now even after switching away and back.
- An orderly supervisor stop tries to save outstanding input within the stop deadline. A crash or a host that never
  answers can still lose unsaved input. If the agent host disappears, its running supervisor can carry the messages into
  Restart. Rebooting the machine can lose them.
- Output already in transit can count as evidence that the agent read a message. Reloading a conversation without
  message IDs can show a possibly delivered message twice. The update treats writes already completed under older
  versions as read.

## Open questions and possible follow-ups

The old names for guessing delivery from timing and order are gone from the send path. The original reproduction
involving a missing take-back before a clear was already prevented by the busy check. The new record also covers another
viewer opening the conversation. Review caught a race with settings changes and a missing file count when a long reply
pushes an unanswered message out of history. Both are fixed. I recommend continuing with the queued slash-menu plan
alone next. It owns the meaning of a recalled command and the target of cutting the menu rule to a quarter of its
length. This work did neither. Wait for the Codex work before planning background clear, since that determines what can
be reused and whether preparing a second conversation can change the active one's settings.

The chat and Restart guides need a separate refresh. Code plans leave the published guides to that flow.

## Pull requests

- [#6763](https://github.com/scode/farhelm/pull/6763/changes) takes the new viewer's snapshot at takeover.
- [#6766](https://github.com/scode/farhelm/pull/6766/changes) keeps draft history across session switches.
- [#6769](https://github.com/scode/farhelm/pull/6769/changes) records which messages the agent read.
- [#6770](https://github.com/scode/farhelm/pull/6770/changes) lets Escape take back a message still on its way.
- [#6771](https://github.com/scode/farhelm/pull/6771/changes) settles the app's copy by message ID.
- [#6773](https://github.com/scode/farhelm/pull/6773/changes) brings back messages an agent missed.

## Checks run, reused and skipped

- Ran recorded `cargo nextest run --locked` selections on Linux with four slots and no retries. The takeover test failed
  on the old snapshot (`bf8a61e6-a44a-444f-b953-d90cc06ad97d`) and passed after the fix
  (`e9dd492f-3c00-4883-ae75-5a55789be51e`). A deliberate change from uncertain to undelivered failed the generated test
  on seed 2 (`e5e00e0a-12ea-4d61-ace4-62c8939479d3`). The unmodified test passed
  (`f13ad1f3-cc8d-4f1c-8ef5-ac5589e649f0`). No mutation remains.
- The combined library and end-to-end run at `90446fa1` covered the supervisor, protocol, helm client, GUI and Farhelm
  executable (run `22bf6b29-abf7-4e7c-9243-2009097c65a0`). Of 1,990 tests, 1,988 passed. Two Restart tests looked for
  warnings in the history prepared for a future Restart. They now inspect a new viewer's snapshot. Both passed along
  with replay and split recovery in `ab358bb5-cc66-44c5-a39c-df9a179280b7`.
- Reused the end-to-end results at `90446fa1` for takeover and restarting a session with waiting messages. Later changes
  affect warnings, file counts and when the app holds a send during a clear. Those have separate tests. The worker
  lacked zsh, so the login protocol test skipped that shell. The change leaves shell startup alone.
- At `cf2ec99a`, all 1,954 selected library tests passed (`4d88fc17-2a1b-4b2f-ae00-48dfb933f83f`), including recovery
  after a long reply and the race between a settings change and a clear. The additional upgrade test passed at
  `f26c74dc` (`b0b30fe7-7749-47ac-bd6f-89bcd0805f57`). It removes the message from an older session's saved transcript
  and verifies the file count survives two restores.
- Ran `cargo fmt --all -- --check`, the test-delay checker, instruction and spec checks, and changelog format checks. No
  errors. Existing citation warnings remain.
- Skipped the full workspace battery and live vendor tests. The selected tests exercise the relevant boundaries,
  including stopping and restarting a real host with a scripted agent.
- Reused `cargo clippy --locked --all-targets -- -D warnings` at `f26c74dc` for the supervisor, GUI, protocol, helm
  client and Farhelm executable. Only notice wording and its string expectations changed afterwards. Cargo warned about
  existing duplicate homepage and repository URLs.
- After the wording changes, 1,953 of 1,955 selected tests passed at `8fa54579`
  (`e68a6707-3fab-47f2-9f64-b9db64b5090d`). Two Guarded session tests expected the old warnings without periods. Both
  passed after updating the expected strings at `b6ec9387` (`c03a914a-e6fc-410e-94d6-f250aca70dd3`).

## Review gate

Each draft received a separate Opus High code review. I addressed the findings, including how to distinguish output from
an earlier turn and how to preserve warnings when a restart reads an old session. Some code reviewers read only part of
the specs. The separate spec reviews covered all assigned rules. The whole stack was reviewed, then verified by a
two-part delta review at `b04c5b41` after fixing the settings race and counts for files missing from history. I added
the suggested upgrade test. The Gemini 4 Neon High wording review raised nine points. I addressed all nine, including
clearer warnings about possible delivery and how many files to attach again. I checked the final text and test changes
locally against the reviewed rules.

### Landing

#### What else landed

This plan landed alone in its round. Since it was started, main had gained these PRs: #6745 to #6750, #6752, #6757 to
#6762, #6764, #6765, #6767, #6768, #6772 and #6774. Two of them met this plan's work in the same code:

- #6749 shows how full an Antigravity (Farhelm) agent's context is, beside the prompt. The number comes from the agent's
  own reports. I checked that such a report never counts as a sign that the agent read a message, and that a session
  saved with a reading, before this plan's update, keeps it afterwards.
- #6745 lets the default text in a form span several lines. Only its tests needed changes to fit this plan's code.

A test from #6748, which dims a form's buttons while they can't be used, also needed a change. It is one of the failed
tests described below.

Where both sides had changed the same rule or code, I kept both.

#6796 landed while this plan was landing, between its fourth and fifth PR. It moved 518 review findings into a new list
of small improvements. One of them, about a note that didn't mention Up, is solved by this plan, so I removed it there.
I made my text fixes to two others in their new place.

#### The landing's review

Four reviewers split the written rules between them, and each also read the code for bugs. A fifth read the plan against
everything main gained. None found an order of events in which a working host loses, repeats or resends a message,
beyond the gaps the rules accept and one very narrow case with two `/clear`s, described under Leftovers. Nothing needs a
decision from you.

What I changed:

- **Tests that no longer fit** (#6771). Some of main's newer tests did not compile against this plan's code, and three
  others failed. In each case the app and the host were right and the test was not. One of the three was older than the
  plan: its stand-in agent never confirmed a first message. After reconnecting, the app now gives such a message back to
  the text box, so the recording that followed waited there instead of sending itself. The stand-in now confirms the
  message.
- **A rule that promised too much** (#6773). It said that an orderly stop of the supervisor saves all unsaved input,
  even while the supervisor is reconnecting to the agent's host. During that time only messages are sure to be saved.
  The rule now says so.
- **A new test** (#6769), which all four rule reviewers suggested: a session saved before this update, with a context
  reading and an open message, keeps both.
- **Small text fixes.** Four comments about saved formats (#6769), the name of a test beside a rule (#6771), three
  review findings that described how messages worked before this plan, and line breaks in eight files of rules and
  history (all #6773). The three findings stay open, since their main points still hold and fixing them was not part of
  this plan: when an agent fails at its very first start, its first message still can't be recalled, because a warning
  quotes only its beginning and that session has no text box for Up; nothing in the app shows that a waiting message can
  be taken back; and some errors still blame "the agent's host", which reads like a computer.

None of this changes what the app or the host does. Three fresh reviewers checked these changes. They found my new
sentence in the rule about stopping too narrow, a wrong count in a comment and one more outdated comment, all of which I
corrected. No reviewer read those last corrections or my final fix to the test with the recording. They changed only
text and tests, and the checks below ran on the result. I had also added a guard against a host that contradicts itself,
described under Leftovers. The lead reviewer pointed out that the project's rules say not to add code for that, so I
took it out again.

#### What changed in the report

- "An orderly supervisor stop tries to save outstanding input within the stop deadline" is too broad. If the supervisor
  stops while it is reconnecting to the agent's host, it saves your messages. But a change of model that hadn't been
  saved can be lost without a warning, and a message you had just taken back can be waiting again. The rules already
  accepted both.
- Its test results are from before the landing's rebase, and the commits it names are too. The PRs' commits have new
  ids. The results below are from after the rebase.
- Its count of 1,954 tests is a selection. The desktop app alone has about 6,400, and one that the executor did not run
  failed on the plan's own work. That is the test with the recording, described above.
- The PRs are no longer drafts.

#### Leftovers

From the executor, still open:

- The guides about chat and Restart need a refresh. Code changes don't edit those pages. The reviewers named the places:
  "Queued prompts" in the page about stopping and restarting, the page about what survives what, the page about working
  in a session, and the Antigravity page. The first two say that waiting messages are dropped with a warning, while now
  Up brings them back. The other two say that `/clear` discards waiting messages, which was already wrong before this
  plan, and they don't mention that Escape can take back a message still on its way. Nothing tracks this.
- The order the executor recommends for what comes next is for you to judge: the slash-menu plan alone first, then
  background clear after the Codex work.

Raised by reviewers, and left by me:

- Messages can be missing from Up in one very narrow case: a second `/clear` starts before the host has saved the result
  of the first, and the host is then lost. It needs all of that within one save. Closing the gap would change how saving
  works, for something this unlikely. Nothing tracks it.
- If a Delete fails and the supervisor stops right afterwards, a warning about an unsaved permission answer or setting
  can be lost. Messages are kept. The rules already accept that such warnings can be lost, so there is nothing to fix.
- If a host refuses a message and later reports the same message as received, the app can crash. A correct host never
  does that, and the project's rules accept what a broken host can do to the app, so I left it.
- The supervisor's tests build one source file of the app directly, to check both sides together. The list of which
  module uses which doesn't show that. It affects tests only, and moving the file would fail the build at once.

#### Checks

Checks run now. What landed is the content of commit 0a737a1c. Merging gave the commits new ids. #6796 arrived in
between, so the last two PRs were rebased once more. Outside the plans and the lists of review findings, main is
identical to 0a737a1c. After that rebase I ran only the checks that read those lists:
`python3 -B scripts/spec-for check`, `python3 -B scripts/todo-picker.py check`, `python3 scripts/check-agents-md.py` and
`dprint check` passed. Some checks ran on earlier states of the landing. Between the first of them, 2bea1615, and what
landed, only tests, comments, rules and other texts changed, so nothing the app or the host does is different. The last
one, 87fdf553, differs from 0a737a1c only by a sentence in each of two review findings. One state in between, a5ff34b6,
still had the guard in the app that I later took out. Only the host's tests for directly integrated agents ran on it.

On the test worker (Linux on arm64):

- On 87fdf553, all unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; all 6395 passed, 19
  are ignored by design (run 8a1da4bb-ab23-4623-b3b3-45b392904c2f).
- On 87fdf553, the workspace's lints, `cargo clippy --locked --workspace --all-targets --keep-going -- -D warnings`;
  passed.
- On 2bea1615, the two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`. Of 49
  steps in the first, 48 passed, and the one that pastes is always skipped on Linux (run
  655fc898-7333-4007-9e8b-4e5df2ca243c). Every step of the second passed (run 202660a8-5f0e-4909-a520-886ab54e795b).

On two rented cloud machines (Linux on x86_64):

- On c601b764, all tests except the app's, `cargo nextest run --locked --workspace --exclude farhelm-gui`; 7756 passed,
  180 are ignored by design (run b3e8792e-98b5-4021-9a17-8ca0ab8f5fc0). One of those that passed checked nothing,
  because it needs zsh and the machine had none.
- On a5ff34b6, the host's tests for directly integrated agents, with the test the landing added,
  `cargo nextest run --locked -p farhelm-supervisor --lib -E 'test(/^direct_agent::/)'`; all 512 passed (run
  8b3bc93f-9b52-4440-afaf-dcb2011ac359).
- On 2bea1615, the app's reference pictures, `python3 scripts/check-gui-goldens.py`; all match (run
  cb9b5544-6258-4feb-adf3-dd8bf2fd775b). An attempt before that lost its connection to the machine and compared nothing.

On the development machine, all on 87fdf553, these passed: `python3 -B scripts/test-gui-agent.py`, the tests of the tool
with which agents drive the app, 98 of 98 (run 66d3342e-2905-4305-9cd3-bb4e3872442b);
`python3 -B scripts/check-gui-lints.py`; `python3 scripts/check-crate-layering.py`; `python3 -B scripts/spec-for check`
(0 errors); `cargo fmt --all --check`; `python3 scripts/check-agents-md.py`;
`python3 releasing/check-changelog.py format`; `python3 -B scripts/todo-picker.py check`;
`python -B scripts/check-test-sleeps.py` with the isolated interpreter; and `dprint check` (Markdown formatting) on the
changed files, after I fixed line breaks in eight of them. I repeated the ones that read those files on 0a737a1c.

Runs that failed on the way, all because of tests. All but the unreliable test are fixed:

- The app's unit tests had 3 failures on 2bea1615 (run 672c5cdd-68be-464e-ab3d-8e811535c744). With two of them fixed,
  the test with the recording still failed (run 6bd06dbe-18ff-4b9f-8bec-c3e867800fe7), and it failed again after a first
  fix that was incomplete (run 6bb3e7c0-788f-4a4f-9a7a-c8ad278ba5d0).
- One test of the tool with which agents drive the app failed in one run, which I made without keeping a record of it,
  and passed in the next. It checks that a stopped process is gone, but looks before the system has cleared it away. I
  reproduced that on purpose (run e8eeebf9-9d34-43fb-b789-a5825ade9675). It is older than this plan and has nothing to
  do with it. I will add it to the project's list of unreliable tests.
- Three test runs stopped because tests didn't compile: once because of main's newer tests, twice because of mistakes in
  tests I had just written (runs 593daf05-c451-4462-ab15-e86485926495 and 544cb8b7-e85d-4f8c-8b41-b8f73a66b854). The
  workspace's lints failed twice for the same two reasons.

Skipped:

- The user-facing text review. The landing changed no words the app shows.
- Trying the changes by hand, on Linux or on a Mac. The tests draw the real window in a simulation, and the suites above
  drive the real app through its basic steps.
- Real agents. They cost money and need their own request. The tests use stand-ins.
- The project's own on-demand CI. Landing does not require it.
