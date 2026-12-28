### What this was about

Up could put a draft's files on an older prompt. A prompt that came back while you were typing could lose its files
altogether.

### Things you should know

Up brings back each message with its own files and recordings, even if you sent only files. Down takes you back to the
draft you were writing. Edit or send a recalled message and you can still find that draft with Up. Files that finish
uploading follow the draft they belong to.

Check the chips before sending again. If the host couldn't keep a complete message, Farhelm names missing files or gives
a count if the host kept no names. If the host lost the text and this window has no copy, Up won't offer the files as a
message on their own. Nothing is resent automatically.

### Open questions and possible follow-ups

The Antigravity and Stop, Restart and Resume guides still suggest adding all the files again. They should say to add
only missing files. The docs refresh owns those pages.

### PRs

- [#7119](https://github.com/scode/farhelm/pull/7119/changes) Recall each prompt with its own attachments.

### Checks run, reused and skipped

All 231 selected supervisor tests passed at `457cd4a2` (`a48bf03a-615e-426c-be97-7264b9bf9cdd`). I reran both selections
after the wording changes.

```sh
python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Supervisor prompt recovery' --concurrency '4 nextest slots, zero retries' -- cargo nextest run --locked -p farhelm-supervisor --lib -E 'test(/^direct_agent::runtime::tests::/) | test(/^direct_agent::prompts::/)'
python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Prompt history, uploads, recordings and session switches' --concurrency '4 nextest slots, zero retries' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^(direct_agent|drafts|terminal::attachments|terminal::set|voice)::/)'
```

The GUI runs passed 1,577 tests at `7922d2fb` (`d397b1bf-febe-44ec-991e-4d83faa32e6a`) and 1,581 at `06188415`
(`29eec816-d0e9-4411-8c09-9aa6fe58a3fa`). A new test at `27abe0c1` tried to read a private field. That build failed
before tests ran (`c50d4f4f-a078-4899-b411-6589b71bb50b`). I checked the recording offsets in saved drafts instead. All
1,585 selected GUI tests passed at `42104cee` (`35bbecf5-8c4b-4808-ab5f-e24377cc7c12`).

The cases include explicit sends, identical messages with different files, uploads finishing after an edit or session
switch, missing names, closed chats, forms and permission requests. I skipped the full workspace and live agents because
the change uses existing host messages and the tests control when each reply arrives.

On the final revision `d2290e2c`, all 231 supervisor tests in the selection passed
(`dca11410-b174-4290-a8e5-2363339249a6`) and all 1,585 selected GUI tests passed
(`54a9d691-a8c8-4c69-af72-4d7b2bf8b832`). No earlier run substitutes for these. Rust formatting for both packages,
Markdown formatting, diff whitespace, test delays, changelog format and instruction checks passed. The spec checker
reported zero errors and 370 warnings.

### Review gate

Opus High found cases where a late upload could miss the editor or hold a form back, and where replacing a session
warned about losing text for a draft with only files. I fixed those and checked the missing-file reminder in a narrow
pane. The spec review found missing links to the Replace and Restart to update rules, and imprecise wording about
recordings and file lifetime. I corrected them. Both follow-up reviewers verified the corrections. The wording review
led to two more edits, one to clarify the host's advice and one to identify missing files in the reminder. I checked
these locally against the reviewed behavior and reran the tests.

### Landing

Up now brings back each message with its own files and recordings, and your unfinished draft keeps its own.

This landed together with four other plans. #7120 and #7127 change the same chat view, and all three still work
together. Since this work was built, main had gained the ten plans of the previous round (#7098, #7100, #7101, #7104,
#7105, #7106, #7108, #7109, #7111 and #7113), four earlier plans (#7094, #7097, #7102 and #7103), an SSH test (#7095),
the v0.48.2 release notes, a corrected Mac test, changes to how plans are reviewed (#7115, #7138 and #7140), planning
text and product council records. #7101 and #7103 stop repeated clicks on the upload message and the recording buttons
from reaching the chat. Both protections stay in place. An independent reviewer compared the five plans with each other
and with what main had when this round started, and found no conflict in behavior. I checked my own later fixes and what
main gained after that (the finished release notes, #7138, #7140, planning and council text) myself. That later text
changes no app code. The only conflict was in the TODO list, where I removed only this plan's entry and kept the others.

I fixed the reminder that names files Up can't bring back. As delivered, it showed one line and nothing told you that
more names were hidden, although the plan's rules say it isn't cut off. Now:

- It shows every name while the pane has room. When it doesn't, the list scrolls and a small scrollbar shows that there
  is more. You can also reach it with Shift+Tab from the prompt.
- A long list gives up its space first. A permission request, a form and your draft keep theirs, and a strip of the
  conversation about one line high stays in view.
- In a very small window the list can shrink to one line. It never takes room from the Queue button or your draft. If
  everything else in the pane still doesn't fit then, which takes many notices at once, the bottom is cut off. That
  could already happen before this work.

I added five tests for this. Four fail when a part of the fix is taken out. The fifth guards against a mistake in one of
my earlier versions, and it failed on that one. I also corrected three sentences in the rules and code comments, and
removed a leftover line that the Rust linter refused.

The executor had already had the whole change reviewed against the rules. Because it changes product-wide rules, three
independent reviewers together read all of it again here, and two of them found the cut-off reminder. Three fresh
reviewers then checked my first fix. All three found that a very long list could still hide the conversation beside a
recording or an upload message. Two more checked my second fix and found that it could push the Queue button or your
draft out of a very small window. I fixed both, but two more checks each found another combination of notices that still
cut off the Queue button. Those fixes had estimated how much room the other notices need. The final one measures the
space that is really left, so it holds for every combination. The last check found no fault in how it works, only two
sentences in the rules and comments that promised slightly too much. I corrected those myself.

A few small things remain:

- If a file from an earlier message finishes uploading after you typed and sent the same text again, Replace or Quit can
  warn once more than needed. It is very rare and nothing is lost, so I left it. The queued plan `visible-quit-warnings`
  reworks these warnings and may cover it.
- If a recording finishes uploading while its message is recalled in the prompt, the cursor jumps to the start of its
  text, so what you type next goes in front of it. I left it because nothing is lost and you can move the cursor back.
- As the executor reported, the Antigravity and Stop, Restart and Resume guides still say to add all the files again.
  The guides to working in a session and to keyboard shortcuts don't describe the new recall yet. The executor and I
  left these because guides are updated in a separate docs refresh.

The cursor jump and the guides have no TODO entry, so they need one if you want them tracked. I also left three older
style warnings, described with the checks below.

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
