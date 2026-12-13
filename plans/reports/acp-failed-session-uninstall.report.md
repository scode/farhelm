### What this was about

An Antigravity (ACP) session runs its agent over the agent's protocol rather than in a terminal. Farhelm calls such an
agent "directly integrated"; Antigravity (ACP) is the only one today, so this report uses the two interchangeably. When
that protocol fails, the session shows Error with the cause, and the agent's process may still be running, idle. Until
now the session list could not say when that process had since ended, so a failed Antigravity session the user had
stopped still counted as possibly running everywhere:

- Uninstall of its host refused, naming the session, and the only way past that was deleting the session.
- Delete and Replace asked as if the agent might still run, and said so.
- A marked Restart/Replace left the session out as something that might still run.
- `farhelm agent delete` refused it without `--stop-if-running`.

The maintainer chose the fix at planning: have the session report, on that Error, whether its agent has ended. The
maintainer also approved new wording for two rules. The consent rule for these failed sessions now says that Stop,
Delete and Replace have to prove they target the same failed run only while the agent is not shown as ended, and follow
the ordinary rules for ended sessions once it is (R-9BG71). Replace's known gap says that when the session changes
between the launcher opening and the new session being created, Replace can end up with both sessions running; the new
wording adds "an ended Error session restarted before the new one is created" to the cases that can do that (R-2PHC8).
And the maintainer merged in a second TODO item: declare that the shared protocol crate helps decide the Uninstall
check, so a change there is reviewed against Uninstall's rules.

The plan built one PR. A failed Antigravity session now lists its agent as ended only on firm evidence: the agent's
background process is gone, Farhelm saw the agent exit while it still trusted its connection to it, or the launch failed
before any background process started. Everything else still reads as "may still be running": a background process
Farhelm cannot currently read, one whose connection Farhelm has stopped trusting for good, and sessions cached by an
older helm. Once a session shows its agent ended, it keeps showing Error with its cause, and:

- Uninstall no longer counts it (an open tab still does).
- Delete from the row menu with no tabs open asks nothing, and Delete and Replace say the agent "failed and has ended".
- A marked Restart/Replace replaces it like any ended session.
- `farhelm agent delete` deletes it without `--stop-if-running`.

A Stop, Delete or Replace the user sent while the session still showed the agent as possibly running still goes through
if that same run has ended by the time it is handled, rather than failing as "a different agent run".

### Things you should know

- One case now refuses where it used to succeed. Take a stopped, failed Antigravity session with a shell tab whose
  terminal stopped answering (its terminal process is stuck or wedged, so Farhelm cannot tell whether the shell in it
  still runs). Before, confirming Delete also closed that stuck tab. Now a fresh Delete refuses, exactly as Delete of
  any exited session with such a tab does, and keeps refusing until the tab's terminal answers again or its process is
  gone. I did not find a gentler way past it in the app for exited sessions in general, so a user who hits this is in
  the same spot as with any exited session holding a stuck tab. This follows from the approved consent wording above
  ("once the listing shows the agent has ended, Stop, Delete and Replace follow the ordinary ended-agent consent
  rules"). A Delete already sent before the agent's exit was seen still closes the tab as before. The old behavior never
  shipped: Antigravity (ACP), the only directly integrated agent, has not been in any release yet, so no user loses
  anything, and the changelog rightly does not mention this case.
- The plan expected one of Delete's checks to become unnecessary, and I kept it. A Delete the user sent while the agent
  still looked alive can arrive after the agent's background process has vanished. At that point the session list would
  already offer a fresh Delete with the ordinary checks for an ended session, and this check holds the late request to
  those same checks, rather than the looser one meant for a failed agent that might still run. The plan's other cleanup
  went ahead: the stand-in run identities Farhelm made up for a launch that failed before starting anything are gone.
- The helm and the supervisor accept a queued bulk Replace whose run ended while it waited, so a run that ends on its
  own does not make it fail as "something changed". The desktop app is stricter while the row is still waiting in its
  batch: if the row changes to "has ended" before it is sent, the app counts it as a change and asks again. The session
  list's rule asks for exactly that: any change to a waiting row, including whether its agent is shown ended, needs a
  fresh answer (R-5939G).
- The protocol version stays at 105. 105 has not shipped (the newest release ships 99), so this joins it.
- The plan said to declare the Uninstall product area (`hosts-provisioning`) "only" on the shared protocol crate. The
  spec review found that three supervisor modules now decide the same answer: its session-status module, its
  direct-agent runtime, and its core, which records that a launch failed before any background process started. So I
  declared the area on those three modules as well, and a change to any of them is now checked against Uninstall's
  rules. I read the plan's "only" as limiting which of that crate's other spec warnings to fix, not as forbidding this.
  All three spec reviewers on the final pass agreed the declarations are accurate.
- `cargo clippy --all-targets -- -D warnings` fails on main itself, before this change. The helm has a settings-save
  function for push notifications that only tests use, which trips the dead-code lint. Clippy shows no other warning
  with this change applied.
- Docs pages changed: "Manage hosts" (Uninstall) and "Stop, restart and resume" (Delete). The existing unreleased
  Antigravity changelog entry was amended rather than adding a new one. The unreleased changelog entry about failed-run
  consent got a note for whoever curates the release: the run check it describes now applies only while the agent may
  still be running.

### Open questions and possible follow-ups

- The stuck-tab Delete refusal above. I recommend keeping it: it is what the approved wording says, it needs a tab whose
  terminal is wedged, which is rare, and it makes a failed session behave like every other ended session. Reverting
  would mean giving ended failed sessions a consent rule of their own again. If stuck tabs blocking Delete is a problem
  worth solving, it is one for every exited session, not just these.
- Uninstall's refusal now says only "Stop those sessions and close their tabs"; the extra note telling the user to
  Delete a failed session is gone. That is right whenever Farhelm sees the agent exit. In the rare case where Farhelm
  cannot read a failed agent's background process, or has stopped trusting its connection to it for good, it never shows
  the agent as ended, so Stop leaves the session counted and Delete is the way past it, which the refusal no longer
  says. I recommend a small follow-up that adds "or delete them" to the refusal: one line of wording, and it keeps the
  rare case from being a dead end.
- Fix main's clippy failure (the unused notification-settings save in the helm). I recommend a small separate PR, either
  removing the function or marking it test-only. It blocks the `-D warnings` gate for every change until then.
- A review-feedback queue item about direct-agent host bugs
  (`review_feedback_queue/trailing-direct-agent-host-connection-and-shutdown-bugs.md`) still mentions a function name
  this PR removed, in a suggested fix. It does not change what the item asks for. Its wording can be refreshed when that
  item is next worked on.

### The PRs

- PR 01 (#5437): report whether a failed Antigravity (ACP) agent has ended, and treat it as ended everywhere once it
  has.

### Checks

Run on earlier revisions through the test recorder (four nextest slots, no retries), and reused for the final code as
"Reused" explains:

- `cargo nextest run -p farhelm-supervisor --lib -E '<direct-agent, status, handler and direct runtime tests>'`: run
  9d37e0af, 307 passed. An earlier run, 1f0fea0d, had the 3 expected failures from the new behavior before those tests
  were updated (kept).
- `cargo nextest run -p farhelm-proto -p farhelm-helm --lib -E '<all protocol crate tests, and the helm's Uninstall, sessions, agent-request, session-cache and aggregate tests>'`:
  run d7e960e9, 752 passed.
- `cargo nextest run -p farhelm-gui --lib -E '<session list, Replace with and session header tests>'`: run c6de331b, 716
  passed.
- After the code review fixes,
  `cargo nextest run -p farhelm-helm -p farhelm-gui --lib -E '<the helm's agent-delete guard test, the app's bulk start and sounds tests>'`:
  run b93ffc87, 55 passed.
- After the code review fixes,
  `cargo nextest run -p farhelm --test e2e -E '<the failed-run guard test, the launch-error status tests, the rename test>'`:
  run 0d5aae20, 12 passed.

Run on the final code:

- `cargo nextest run -p farhelm --test e2e -E 'test(/^direct_agents::/) | test(/^launch_sentinel_error_status::/)'`: run
  1d77f968, 31 passed. This is every end-to-end test of a directly integrated agent's sessions (21) and every test of a
  launch that failed before starting (10). I chose it after the code review showed that the earlier targeted runs had
  missed an end-to-end test of a failed session's Stop. The only other end-to-end tests that name these agents check how
  a launch is built, which this change does not touch.

- `cargo fmt --all -- --check`: clean.
- `python3 -B scripts/spec-for check`: 0 errors, 238 warnings, the same count as main.
- `python3 releasing/check-changelog.py format`: ok.
- `python -B scripts/check-test-sleeps.py` (in its isolated environment): 315 test delays inspected, none without a
  reason.

Reused:

- Runs 9d37e0af, d7e960e9 and c6de331b ran before the code review fixes; b93ffc87 and 0d5aae20 ran after them. Every
  change after each run touched only other tests, code comments, spec text and changelog text, so each still covers its
  selection.
- `cargo clippy --all-targets` and `cargo clippy -p farhelm --bins` ran after the code review fixes and showed only the
  pre-existing warning above. Later changes were comments, spec and changelog text, which clippy does not judge.
- `cargo check -p farhelm-desktop`: clean, before the code review fixes, which did not touch code the desktop app builds
  against.
- `cd website && bun run build`: ok, after the docs changes, which did not change afterwards.

Skipped:

- The full workspace test battery, and the desktop app's own tests. This change is a status field and guard choices for
  failed directly integrated agents. The unit runs above cover every module that reads or sets the field, and run
  1d77f968 covers every end-to-end test of these agents' sessions. The desktop app's session list is the shared GUI
  library code, whose tests ran (run c6de331b).
- The installer and provisioning suites: the Uninstall check that changed is the helm's, and its tests ran.
- CI: on demand only, not requested.

### Review gate

The code review (one fresh reviewer) found one serious problem: an existing end-to-end test would have timed out. It
waited for the session's pre-exit status after a Stop, and the session now reports its agent ended instead. That test
now checks both paths described above, the fresh Delete that refuses and the earlier Delete that still goes through. The
review's three smaller findings were also fixed: a missing test and doc for `farhelm agent delete`, a missing test for a
marked Replace, and an undocumented difference between the app's queue and the helm. So were its four wording nits.

The spec-compliance review ran three times, each time from scratch with fresh reviewers. The first pass asked for five
fixes, none needing you:

- a helm rule about Replace that still promised to check the request targets the same agent run even for rows whose
  agent had ended;
- two rule sentences that said more than the code does;
- a docstring restating the supervisor's rule instead of citing it;
- the missing product-area declaration described above.

Declaring that area changes which spec rules the review has to cover, so the review ran again. The second pass asked for
one more fix to the same helm rule (for a Replace of several sessions at once), two formatting fixes, and the same
declaration on the supervisor's core. That declaration changed the rules to cover once more, so a third pass ran on the
final code and specs, and it came back clean: nothing to fix and nothing needing you. So the specs were reviewed and
corrected after the first two passes, and reviewed clean at the final revision. The only change after the third pass was
the changelog curation note mentioned above.

### Landing

#### What landed with it

This plan was the only one in its round. Since its stack was based, main gained no code. It gained documentation and
spec text only:

- two consent rule wordings aligned with shipped behavior: what Delete does with processes that kept running after the
  hangup signal once a session shows its agent ended, and what a refused Restart leaves behind;
- an accepted gap in the desktop app's direct-agent rules about a prompt held behind an unfinished `/clear`;
- new "Plan decisions to revisit" entries in TODO.md.

An independent review read main's changes against this plan and found no interaction. The one that touches it agrees
with it: once a stopped, failed Antigravity session shows its agent ended, a Delete with ended-agent consent also kills
any process that kept running after the hangup signal, as it does for any ended session.

The rebase conflicted only in the product spec's change history, where both sides had added an entry with the same date
to its consent section. The resolution keeps both. The PR's own changed lines are identical before and after the rebase.

#### Fixes made at landing

The spec-compliance review asked for three text fixes. None changes what the app does, and each brings text in line with
unchanged code and rules, so they were closed locally without another review pass:

- The helm's comment on Uninstall's session check said that when Farhelm cannot read a failed agent's background
  process, or has stopped trusting its connection to it for good, "Delete is the way out". For a background process
  started by a newer Farhelm, or one Farhelm cannot tie to the session, the supervisor refuses Delete too. The comment
  now says such a session stays counted after a Stop, and that when Farhelm has given up on the process for good, Stop's
  refusal names whatever way out exists.
- The protocol rule on the Delete guard said every terminal session's Error "reads as not ended". The code counts a
  terminal agent's Error as ended, as the same paragraph's last sentence says. The sentence now says that an Error on a
  terminal session never reports whether its agent has ended (that report is only for directly integrated agents), and
  always counts as ended.
- The supervisor's direct-agent rule gave two opposite answers for an agent whose background process was already gone
  before Farhelm read any of its state. The sibling rules, the code and the tests all count the agent as ended then, and
  the wording now says so.

#### Review

The spec-compliance review ran in three parts on the rebased stack. The rule changes match the wording you approved at
planning (the same-run proof for a failed direct agent's Stop, Delete and Replace, and Replace's known gap), and the
other rule edits follow from that approval. None needs your approval.

The first reviewer of the part that also reviews the change as a whole had its working context condensed mid-review and
did not re-read the rules afterwards, so its review counted as incomplete. A fresh reviewer redid that part and found
nothing to fix. The incomplete review's one finding, the terminal-session sentence above, was checked against the code
and fixed anyway. The other two fixes came from the other two parts. None of the three fixes was reviewed again.

#### Things the report should now say differently

- The report says that when Farhelm cannot read a failed agent's background process, or has stopped trusting its
  connection to it for good, "Delete is the way past it". That holds only for some of those cases. When the agent's
  background process was started by a newer Farhelm, or Farhelm cannot tie that process to the session, Delete is
  refused too. Stop's refusal then tells the user to update Farhelm on that machine, or says that Farhelm will leave the
  process running. So the suggested follow-up of adding "or delete them" to Uninstall's refusal would be wrong for those
  cases. If it is taken up, the refusal should point at the session's own Stop refusal instead.
- Apart from that, nothing in the report became untrue. Its checks still cover the merged code, as the checks below
  explain.

#### Checks

Since the stack was based, main gained only Markdown files, and the landing fixes changed only a code comment and rule
text. So no runtime test ran at landing. The executor's runs still cover the merged code:

- the supervisor's direct-agent, status, handler and direct runtime unit tests: run `9d37e0af`;
- the protocol crate's tests, and the helm's Uninstall, sessions, agent-request, session-cache and aggregate tests: run
  `d7e960e9`;
- the desktop app's session list, Replace with and session header tests: run `c6de331b`;
- the helm's agent-delete guard test, and the app's bulk start and sounds tests: run `b93ffc87`;
- every end-to-end test of direct agents' sessions and of launches that failed before starting: run `1d77f968`;
- clippy (it shows only the failure main already has, the unused notification-settings save in the helm), and the docs
  website build.

Locally, on the rebased tip before and after the landing fixes:

- `python3 -B scripts/spec-for check`: 5 errors and 238 warnings. The warnings match main's count, and the fixes added
  none. All 5 errors were already on main before this plan: rule IDs cited in TODO.md and in another queued plan's
  Decisions that only that plan's unmerged PRs define. This plan adds no error.
- `cargo fmt --all -- --check`: clean.
- `dprint check` on the changed Markdown, MDX and TOML files: clean.
- `python3 releasing/check-changelog.py format`: clean.
- `python3 -B scripts/check-test-sleeps.py`: no unexplained test delays.
- `python3 scripts/check-agents-md.py`: 0 errors.

Skipped: clippy and builds after the landing fixes, since they changed only a doc comment. The full workspace battery
was skipped for the reasons the report gives. Hosted CI runs only on demand and was not run.
