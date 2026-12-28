### What this was about

When work summaries shared the left edge with replies, it was easy to miss the next update. In Codex (Farhelm) and
Antigravity (Farhelm), the triangle now starts four text cells to the right of a reply bullet. The summary, guide, tool
calls and their output move together. Reply bullets stay in one column.

### Things you should know

The indent gives way as the pane narrows. At 320 logical pixels the old layout has all its space back. Failure counts
stay amber. You can still click the blank margin to open a group and copy the full summary without extra spaces. This
leaves the agents' own terminal interfaces alone.

### Open questions and possible follow-ups

I recommend stopping here on reply scanning. In the side-by-side images of successive updates, I could follow the
bullets past both short summaries and open drawers. The compact pictures were unchanged. I saw no reason to change
wording, color or vertical spacing. The assigned TODO is gone.

### PRs

- [#7127 — Indent work groups in agent replies](https://github.com/scode/farhelm/pull/7127/changes)

### Checks run, reused and skipped

Linux development runs used the test recorder. The GUI tests used `cargo nextest run --locked -p farhelm-gui --lib` with
the following filters.

- `-E 'test(/direct_agent::tests::work::/)'` passed 21 of 22 (a565df5d-7807-49b5-9f75-64cf4fd789c7). An old double-click
  test aimed at a fixed distance from the pane edge and missed the shifted URL. It now uses the preceding URL's measured
  position. The rerun with
  `-E 'test(/direct_agent::tests::work::showing_every_line_holds_back_the_link_that_takes_its_place/)'` passed
  (19b3be39-0ebc-4098-8a06-eabce088f876).
- `-E 'test(/direct_agent::/)'` passed all 1,211 selected tests (5720aa66-3b4b-4c13-b627-440f32da3cd7), including
  transcript grouping, resize and zoom, clipped links, selection, keyboard scrolling, reconnect and accessible labels.
- `python3 scripts/check-gui-goldens.py --jobs 16 --update` rendered all 826 pictures twice
  (d9bf470d-55c4-4322-81fc-9c4fef5d644d and f74a43ba-8828-40f9-bdd5-4b39cda36671). I inspected all 80 changed pairs.
  Only wide agent scenes changed. The final render matched the first byte for byte.
- Formatting, diff, instruction, changelog and test-delay checks passed. I reran the interrupted portion of the static
  checks. The spec checker reported no errors and 370 warnings, including existing wording and routing warnings. The
  final suite and render cover 76d8c19a. Only the resulting picture references changed afterward. I skipped unrelated
  workspace tests because the change is confined to desktop transcript layout.

### Review outcome

Opus High reviewed the change. I removed an unnecessary text measurement, made the reconnect test verify a new
connection, clarified which sessions the changelog describes and updated the reviewed pictures. The whole-plan spec
review was clean at eaf21bd6. The only change to the contract was the planned inset. I skipped the wording review
because no in-app text changed.

### Landing

Work summaries in chats are now indented, so the bullets of the agent's replies stand out in one column.

This landed together with four other plans. #7119 and #7120 change the same chat view, and all three still work
together. Since this work was built, main had gained the ten plans of the previous round (#7098, #7100, #7101, #7104,
#7105, #7106, #7108, #7109, #7111 and #7113), the finished v0.48.2 release notes, changes to how plans are reviewed
(#7138 and #7140), planning text and product council records. #7101 and #7111 change links and downloads in chats, which
the indent doesn't affect. An independent reviewer compared the five plans with each other and with what main had when
this round started, and found no conflict in behavior. I checked my own later fixes and what main gained after that (the
finished release notes, #7138, #7140, planning and council text) myself. That later text changes no app code. The
conflicts were in the TODO list, where I removed only this plan's entry, in the written rules for chats, where I kept
every plan's text, and in the reference screenshots. This plan moves rows in scenes that #7120 also changes, so I drew
those screenshots again with all five plans in place. I looked at all 80 that changed. Only the work rows had moved.

I changed nothing else in the PR. The executor had already had the whole change reviewed against the rules. One
independent reviewer read all of it again here with all the rules that apply to it, and found nothing to fix.

This landing adds no follow-ups about the change itself. I also left three older style warnings, described with the
checks below.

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
