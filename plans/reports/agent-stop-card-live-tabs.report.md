### What this was about

When an agent asked to stop another session, the approval card gave you no way to tell whether you would interrupt a
task or close a terminal running a build. The card now shows the target's status and open terminal tab count, even if
the session is filtered out of the sidebar. It marks last-known or unavailable information. When the displayed facts
change, all answers pause for another 700 milliseconds.

### Things you should know

If the card showed zero tabs when you approved, Farhelm checks again before stopping anything. It refuses if a tab is
open or it cannot verify that all tabs are closed. This also applies to a last-known zero and either Always allow
choice. A refusal can leave the permission you granted in place.

Approval still covers the session, including a replacement program. A positive count lets Stop close all tabs, even ones
opened later. An unavailable count gives no protection against closing tabs. A future request covered by a standing
grant has no card and no zero-tab check. The separate Restart dialog is unchanged.

### Open questions and possible follow-ups

No decision needed. The supervisor can report an empty list when it cannot read the launch directory. The existing Stop
check refuses to proceed if it cannot verify that zero. Changing the supervisor protocol was outside this plan.

### PRs

- [#7123 Show live status and tab count on agent Stop requests](https://github.com/scode/farhelm/pull/7123/changes)

### Checks run, reused and skipped

Two combined builds were interrupted before tests (5dc7e72b-0c29-4ea9-841c-08a133e3e68e and
83e6db2b-4b42-4190-81a1-a65c255ac796). Both ran
`env CARGO_BUILD_JOBS=2 python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Stop approval status, zero-tab consent and dispatch' --concurrency '4 nextest slots; retries 0' -- cargo nextest run --locked -p farhelm-gui -p farhelm-helm -p farhelm-proto -p farhelm --lib --bins -E 'test(approvals::) | test(agent_requests::) | test(agent_instructions::) | test(stop_approval_follows) | test(session_list::status) | test(sounds::owner)'`.
I then ran each selection separately. No runtime skips.

- Protocol at f346fa96, 14 passed, 472 filtered (28aa9ea1-3e26-4d06-9f90-c34376b22ae2).
  `env CARGO_BUILD_JOBS=2 python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Stop card wire compatibility' --concurrency '4 nextest slots; retries 0' -- cargo nextest run --locked -p farhelm-proto --lib -E 'test(approvals::)'`
- Helm at 9d9cada6, 231 passed, 2,667 filtered (293c7028-a5b0-418a-8b10-b4cda7a464df).
  `env CARGO_BUILD_JOBS=1 python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Stop approval status, zero-tab consent and dispatch' --concurrency '4 nextest slots; retries 0' -- cargo nextest run --locked -p farhelm-helm --lib -E 'test(approvals::) | test(agent_requests::) | test(stop_approval_follows)'`
- GUI at 66a191b7, 165 passed, 7,112 filtered (62758895-79d8-4ba8-a5a0-110a548a7aa2).
  `env CARGO_BUILD_JOBS=1 python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Stop approval status, zero-tab consent and dispatch' --concurrency '4 nextest slots; retries 0' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(approvals::) | test(session_list::status) | test(sounds::owner)'`
  The first run of this same command failed because a new test used the main window shortcut in a smaller test window
  (869f4154-fb60-4199-a22d-a5a0b10e9e4f). Using Tab passed alone (c09f6a83-6943-47f0-829d-840d1f78f7d4) using the same
  command with `-E 'test(stop_requires_the_rearmed_card_to_be_shown)'`, then in the selection
  (99c2aa06-453e-4239-960a-2cc27eee0ed1). A later run of the selection was interrupted before returning a result or
  recorder ID. The run listed here passed after retry.
- CLI at 66a191b7, 14 passed, 165 filtered (381d3811-8900-49a6-b392-6f5e479591aa).
  `env CARGO_BUILD_JOBS=1 python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Stop approval status, zero-tab consent and dispatch' --concurrency '4 nextest slots; retries 0' -- cargo nextest run --locked -p farhelm --bin farhelm -E 'test(agent_instructions::)'`
- The terminal-covered-link comparison showed the expected new rows in both themes
  (3cf13755-8076-47ee-88e2-650d24d0b5ce). Only those two pictures changed in the 826-picture update
  (0061e0bb-067b-46ee-a115-29e29f359aef). Inspected and published both. Both themes matched after the wording edits
  (f3c31fe9-be99-4b49-beac-222230a6a1f5). Both comparisons ran
  `env FARHELM_GOLDENS_DIR=<refs> python3 scripts/record-test-run.py --kind development --selection 'GPUI app goldens: terminal-covered-link' --concurrency 'one renderer process per CPU' --keep-farhelm-env FARHELM_GOLDENS_DIR -- python3 scripts/check-gui-goldens.py --jobs 16 --scene terminal-covered-link`.
  The full update used `--selection 'GPUI app goldens'` and replaced the scene selector with `--update`.
- Formatting, diff, instruction, TODO, changelog and delay checks passed. Spec checks reported 370 warnings and no
  errors. No new warnings on touched files. The earlier CLI run used the same command before wording edits
  (2720784b-6569-4c46-be28-65d941a601f9). The selected runs still cover the same code. Later edits were in other crates,
  test formatting or the screenshot manifest. I checked existing supervisor coverage for open, unverifiable and closed
  tabs by inspection. No supervisor changes.

### Review gate

The Opus review prompted matching the explanation to the heading for agents and shells and checking the two changed
pictures. Four reviewers checked the spec at f73c09a4. I corrected one comment locally. The wording review led to a
clearer explanation when zero tabs are open, simpler last-known labels and clearer agent instructions. I verified these
changes locally and checked that the delivered revision ac7c6062 matches the tested tree.

### Landing

When an agent asks to stop a session, the approval card now shows what that session is doing and how many terminal tabs
would close.

This landed together with four other plans, and none of them changes approval cards. Since this work was built, main had
gained the ten plans of the previous round (#7098, #7100, #7101, #7104, #7105, #7106, #7108, #7109, #7111 and #7113),
seven earlier plans (#7087, #7088, #7089, #7094, #7097, #7102 and #7103), an SSH test (#7095), the v0.48.2 release
notes, a corrected Mac test, changes to how plans are reviewed (#7115, #7138 and #7140), planning text and product
council records. #7106, #7108 and #7109 change approval cards too: where Tab goes, where focus returns and the warning
about localhost links. All of them still work together. An independent reviewer compared the five plans with each other
and with what main had when this round started, and found no conflict in behavior. I checked my own later fixes and what
main gained after that (the finished release notes, #7138, #7140, planning and council text) myself. That later text
changes no app code. The only conflict was in the TODO list, where I removed only this plan's entry and kept the others.

I changed one test and nothing in the app. The new lines make the Stop card taller, so in the small window of an older
test the card touched the chat's answer buttons, and that test checks a card that doesn't. I gave the test a taller
window. In a small window you may now see the card overlap those buttons. They were already held back while any card
waits, so no answer is lost.

The executor had already had the whole change reviewed against the rules. Because it affects what you agree to when a
session is stopped, four independent reviewers together read all of it again here. They found nothing to fix. Two fresh
reviewers then checked the test change and found nothing to fix either.

Four things remain:

- When a tab opened after the card showed zero, Farhelm refuses the Stop and tells the agent to "reload this window". An
  agent has no window. I left it because the text is shared with the app's own Stop button. An item in the review
  feedback queue already asks for new wording there (`stop-refusal-advises-reloading-window.md`), but it doesn't mention
  that agents now see the text too.
- If you chose Always allow on that card, the permission stays after the refusal. The agent's next Stop then shows no
  card and closes the open tab. The report mentions both halves of this. I left it because the plan accepts it, and the
  agent manual tells agents to check for tabs first.
- As the executor reported, the card can show zero tabs when the host can't read its list of tabs. Farhelm then refuses
  the Stop. The executor left it because fixing it means changing how hosts report tabs.
- The guide to approving agent requests doesn't mention the new lines yet. I left it because pages like this are updated
  in a separate docs refresh. No note or TODO entry tracks it.

The second and third have no TODO entry either, so they need one if you want them changed. I also left three older style
warnings, described with the checks below.

On the test worker (arm64 Linux) I ran the unit tests of the desktop interface, the helm, the supervisor and the
protocol with all five plans in place. All 13,769 that ran passed (`569817f5-ce45-4e54-9caf-14f9905847ac`). After that I
only changed the missing-file reminder in #7119, its tests and some rule text. I ran the desktop interface's tests again
on the final code, and all 7,373 passed (`7c5cc59a-caaa-4e89-b871-8869d0c5f3e2`). The first run skipped 34 tests that
are marked to be run separately, mostly benchmarks and helpers that other tests start. Two of them need a real Mac.

All 196 tests of the command line tool passed (`cb102589-f115-4388-b067-4a72d013d2fc`). They ran before my fixes, which
don't touch that tool.

An earlier run of the unit tests had one failure (`d777f482-11e2-4445-909f-b31822784c86`): the older test that #7123's
taller Stop card affected. It's fixed in #7123.

I also ran the reminder's tests on an x86_64 Linux test machine. They passed on the final code, and four of the five new
tests failed with parts of the fix taken out, as they should (`8fbf51d0-77e4-4720-be38-dc56a80e461c`). The fifth failed
on the earlier mistake it guards against (`1dc2e627-4788-4ca8-b604-5e57999c9e51`). My first versions of these tests
failed on mistakes in their own setup (`bc4c6b76-b8d4-4201-b556-b2dd9a8acf5f`, `30357c7f-98a7-4dee-b5b5-ff8f987383c1`,
`8e8eeb9a-6003-4ee1-adbe-c43d5f4f4a51`, `bd17d0b8-b181-4a4f-bf4f-8d0cb7eff11b`, `5cb38ba1-3def-4e50-8df5-038e177a7fc0`,
`6d395bd2-7419-49e3-a140-33623225d727`, `ff8f0fca-6fa6-4a90-bd0e-553f5c5d9a0c`, `0fc56741-7c2c-482a-abb8-dbffec26a267`,
`14b3cab8-91bb-424b-bd02-7575ad99a312`, `0810969a-06dc-4081-9efd-b2056f81b58b`, `682d8dec-7b19-49b5-9ef4-ba6022111b0d`
and `e94d86e7-70a7-4a83-a1d0-348e93bb43bb`). I corrected them. The first of these runs also hit the Stop card failure
described above. Three more runs failed while I worked on the fix. In one, the test showed that an earlier version left
too little room (`c760452f-aba7-4b50-91ab-6a4d077f2a68`). One ran on a half-finished edit
(`63b53e10-d663-492f-9096-039bea88f90e`). In the third, the smallest window had so many notices that they don't fit even
with the list at one line, and the test now allows for that (`35de6226-cdb8-476d-952e-3e9a2a3daa09`).

The reference screenshots all match on the final code (`f8e11b1d-cabb-4cb1-b4aa-9589851cb35e`).

The Rust linter passed for the whole project, and again for the desktop interface on the final code. I allowed three
style warnings that were already on main: a type with one much larger case (`large_enum_variant`), a roundabout error
check in a test (`err_expect`) and a needless copy in tests (`cloned_ref_to_slice_refs`). I left them because they are
unrelated to this work. They have no TODO entry, so they need one if you want them fixed.

I skipped the end-to-end and installer tests because the unit tests cover the changed parts with stand-ins for the
hosts. I used no live hosts and ran nothing on a Mac because this round's test machines run Linux.

The spec check reported no errors and 369 warnings, all older. The formatting, whitespace, changelog, TODO, instruction
and test delay checks passed. After these runs I only reworded one code comment and one rule, and moved the five PRs
onto a newer main that had gained only planning and council text. The code is otherwise identical.

```sh
cargo nextest run --locked -p farhelm-gui -p farhelm-helm -p farhelm-supervisor -p farhelm-proto --lib
cargo nextest run --locked -p farhelm --bins --test spawn_cli
cargo nextest run --locked -p farhelm-gui --lib
cargo nextest run --locked -p farhelm-gui --lib \
  -E 'test(a_long_draft_and_reminder) | test(missing_file) | test(a_long_reminder) | test(the_note_and_a_long_refusal)
      | test(a_refused_drop_and_an_unsent)'
python3 scripts/check-gui-goldens.py
cargo clippy --locked --workspace --all-targets --keep-going -- -D warnings \
  -A clippy::large-enum-variant -A clippy::err-expect -A clippy::cloned-ref-to-slice-refs
cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings \
  -A clippy::large-enum-variant -A clippy::err-expect -A clippy::cloned-ref-to-slice-refs
python3 -B scripts/spec-for check
python3 -B scripts/todo-picker.py check
python3 releasing/check-changelog.py format
python3 scripts/check-agents-md.py
python -B scripts/check-test-sleeps.py
python -B scripts/test-check-test-sleeps.py
dprint check <changed Markdown files>
cargo fmt --check
git diff --check <base> <tip>
```
