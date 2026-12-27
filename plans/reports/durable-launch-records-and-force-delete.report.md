## What this was about

A power loss just after launch could leave a partial record. Farhelm couldn't tell what it had started, so even after
rebooting you could be stuck with a session you couldn't delete. An agent or terminal that stopped answering could leave
you in much the same position.

Farhelm now saves the launch files to disk before starting the program. On startup it removes records it can identify as
belonging to a previous boot, even if their contents are unreadable.

## Things you should know

Delete one stuck session in the app. If Farhelm can't verify what's still running, it can ask to stop the agent or shell
and close all the tabs. If the launch record is unreadable, a different warning explains that Farhelm can stop only what
it can identify. An untracked shell or host process may keep running after the session disappears.

Both warnings start on Cancel, even with Skip session confirmations on. Cancel keeps the reason for the refusal. If
you've moved on or the refusal comes after the 20-second wait, there's no question. Check the notices bell for a late
answer and use Delete again if needed.

Neither override applies to bulk Delete, Replace, agent commands or sessions with their own sandbox or container. For
those sessions, delete the whole sandbox or container from Hosts. A verified frozen tab already covered by a warning can
still be closed without a second question. Neither warning authorizes stopping another session's process or guessing at
an unknown process. A folder in place of the record still needs manual repair because deleting a record never authorizes
removing the contents of a folder.

Two limits were accepted during planning. Startup never clears records written by older versions because they don't say
which boot they belong to. Use the damaged-record warning if needed. Downgrading on the same boot can end tabs opened by
the new version and leave processes behind on Delete. The older version doesn't recognize the new names. The maintainer
accepted that risk for unsupported downgrades.

## Open questions and possible follow-ups

No outstanding decisions. I left a note for the next user guide refresh because code plans leave those pages to the docs
flow.

## PRs

- [#6967](https://github.com/scode/farhelm/pull/6967/changes) saves launch files before use and recognizes earlier
  boots.
- [#6978](https://github.com/scode/farhelm/pull/6978/changes) distinguishes the two kinds of refusal and checks consent
  on the host.
- [#6981](https://github.com/scode/farhelm/pull/6981/changes) limits the offer to timely replies to a single Delete.
- [#6986](https://github.com/scode/farhelm/pull/6986/changes) adds the warnings and updates Settings.

## Checks run, reused and skipped

I ran focused Linux tests through the recorder with four nextest slots and no retries. No runtime skips.

- I reused the 484 passing tests at `393f6b55` for durable writes, startup, recovery and launch. Later changes kept the
  write and boot logic intact. The run includes a fixture fix to wait until the forked program identifies itself before
  checking its command line.
- At `eec77a2d`, 242 tests passed for host cleanup, protocol and end-to-end recovery, 376 for helm routing and replies,
  and 729 for the GUI, including cancellation, warning placement and keyboard actions.

- The first screenshot comparison caught the new help text. I checked the full render and updated four references. Both
  Settings views passed a fresh light and dark comparison at `df911d7e`. Only the references and comments changed after
  the last runtime tests.

Rust and Markdown formatting on the changes, the sleep checker, changelog and instruction checks and `git diff --check`
passed. The spec checker found no errors and 384 warnings. I skipped unrelated workspace tests and a physical power cut.
The focused tests exercise write failures, interrupted startup, reboot and restored state without risking real sessions.

Recorded commands and run IDs (selections abbreviated):

- `cargo nextest run --locked -p farhelm-common -p farhelm-supervisor -p farhelm --lib --test e2e -E …` for launch and
  recovery, `937f8414-b7a7-4ab8-9c24-522f786768c5`.
- The same with `-p farhelm-proto` and the deletion filters, `e8306983-d279-42ff-9699-3f8d872268d3`.
- `cargo nextest run --locked -p farhelm-helm -p farhelm-proto --lib -E …` for Delete and Replace,
  `b71ee34e-e343-4aa1-80e3-69f0ec7c8039`.
- `cargo nextest run --locked -p farhelm-gui --lib -E …` for prompts, menus, header and Settings,
  `8fb60974-0533-4f7c-9c7f-5165d6ec4abc`.
- `python3 scripts/check-gui-goldens.py --scene …` for the initial difference (`db5bdb1f-650c-451d-a980-8857f391c80f`),
  then `--update` across all scenes (`bb867bd7-1072-4839-8ba3-1ca533c37944`) and
  `--scene settings-sessions --scene settings-save-failed-unseen` (`7bf0c235-5663-4686-a1a9-b4c1c1cf449d`).

## Review gate

An independent Opus High reviewer checked each PR. I resolved the findings before submission. Whole-stack spec review
caught missing warnings, ambiguous session IDs and gaps in the rules. Independent delta reviews checked the fixes and
the screenshot update. I corrected two comments locally after the last pass. The Gemini 4 Neon High wording review led
to eight corrections, including removing contradictory recovery advice for sandbox sessions.

### Landing

This was the only plan in the round. Since it was based, main added another confirmation after a reconnect and a warning
about losing the ability to resume an interrupted session. Both still apply. A reconnect can narrow which sessions you
delete again. A refusal on an individual session offers at most one override. I moved the deletion change to protocol
version 127 because main already used 126 for reporting failed input.

Independent reviewers checked the changes against main and the full stack against the specs. Two further reviews covered
the fixes. I shortened the warning so the session title stays visible even with both the resume and checkout warnings. A
separate wording review led to one more edit to explain which processes Farhelm can stop.

The host now checks for open tabs and a recent timeout talking to the system service manager before offering another
confirmation for an unconfirmed start. If a tab's saved record becomes unreadable after startup, Farhelm still checks
the terminal it knows about. It leaves another session's terminal alone and refuses the deletion. After a database
restore, a stale Delete that assumed the agent had exited can no longer stop a newer agent whose launch Farhelm couldn't
save. I verified the final clarification to the cleanup rule and comments locally against that case.

I ran the launch, deletion and recovery selection on Linux with four slots and no retries. All 4,885 tests passed at
`b719d51d`, with no runtime skips. The first run had two failures. Both reproduced in isolation. One caught the restored
agent problem above. The other expected the restart advice never to mention Farhelm, even when directing people to the
app. The corrected test checks that it gives the recovery steps without suggesting an update.

- `cargo nextest run --locked -p farhelm-common … --lib --test e2e -E …` covered the common library, supervisor, helm,
  protocol, GUI and CLI packages for launch, protocol, prompts, restart, reconnect and deletion. Initial run
  `dfd84a04-31f8-4d1b-ac76-c8ba54cdeb99`, final run `28b9ffa0-61e5-4367-9832-94c6b4a80160`.
- `cargo nextest run --locked -p farhelm-supervisor --lib -E …` reproduced both failures in
  `8d57eb27-8941-4bf2-98c6-792f3af5429f`. Adding the helm and GUI for the fixes gave 17 passes in
  `5a39dc8e-6459-4093-9ce4-4f70aea58948`.
- `python3 scripts/check-gui-goldens.py` passed before and after the wording changes, runs
  `6d755e1c-755b-42c6-802a-909569a7e021` and `09cbc5f7-a40a-4907-a942-4344e28952ba`. The second run at `b81bc786` still
  applies because only the cleanup rule and comments changed afterwards.

Rust and Markdown formatting, whitespace and test-delay checks passed. I reused the instruction and changelog checks
from `6d9d9e23` because their inputs didn't change. I skipped unrelated workspace tests and a physical power cut. The
selected tests simulate failed writes and recovery without putting live sessions at risk.

After the final rebase onto main, `python3 -B scripts/spec-for check` reported 0 errors and 376 warnings. Only
documentation and review records had moved on main, so the runtime results still apply.
