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
