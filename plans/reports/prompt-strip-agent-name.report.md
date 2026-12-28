### What this was about

Two agents can use the same model. The prompt strip emphasized the model and gave no clue which agent would take the
next message before settings arrived. As requested, the strip now leads with the session's agent. Codex or Antigravity
appears in bold green, followed by Model, Effort and Permissions in matching light text.

### Things you should know

The name comes from the launch, so a pending model change leaves it in place. A picked command still comes first and
names its owner separately. Switching sessions or replacing one takes the new launch immediately. Reconnecting keeps the
name even if the session briefly drops out of the list.

With less room the logo moves above the name. The queue count and settings labels stay visible. At maximum zoom in a 320
px pane with a picked command, three settings and 16 queued messages, even a shortened name won't fit. The strip still
announces the full name to a screen reader.

### Open questions and possible follow-ups

I recommend stopping here. A pending choice stays distinct from the agent taking the message, and the name survives
ordinary compact layouts. The most crowded case shows the limit of two rows. Keeping the name visible there would take
room from other controls or the draft, outside the agreed layout.

The “Work in a session” guide still lists only the three settings and says pending choices appear below the editor.
Codex shows them in the strip above the editor, beside the agent name. Leave both corrections for the next docs refresh.
This plan covers the desktop strip only.

### PRs

- [#7120](https://github.com/scode/farhelm/pull/7120/changes) identifies the session agent above the prompt.

### Checks run, reused and skipped

- On Linux, ran `cargo nextest run --locked -p farhelm-gui --lib` for direct agents, session panes and agent mappings.
  At `d73a5171`, 1,644 of 1,645 passed (`a512bcbc-0df9-40d2-9cea-c91b3ea5b2ed`). One new test expected the strip to stay
  at the same screen height when steering appeared. It now checks the agent's position within the strip. The same
  command filtered to `the_strip_follows_the_hosts_selection`, `the_strip_names_the_pick_even_when_the_pill_is_cut` and
  `the_agent_name_leaves_permission_answers_uncovered` passed (`b270f05b-2e31-4ba0-918d-218929bda615`). All 1,646 passed
  at `90370db2` (`fc62dc91-2ee4-4c41-b9a0-c22d8a435133`).
- Rendered 826 screenshots with `python3 scripts/check-gui-goldens.py --jobs 16 --update` at `3a2d294d`
  (`903a0ece-5782-41c2-9051-5ddae14c8253`). Reviewed the strip in all 192 changed pictures and compared wide and narrow
  views in both appearances with the approved mockup. Only screenshot references and a written rule changed afterward,
  so the renders, Rust formatting, changelog and delay checks still apply. Rechecked instructions, Markdown formatting
  and specs at `406adece`. The spec check passed with 370 existing warnings. The written rule has no effect on the
  tested code.
- GUI Clippy completed with one existing warning. Treating warnings as errors failed on the protocol's large output enum
  and, with dependencies excluded, on an unnecessary clone in an action note test. Both sites match the base revision
  and are unrelated to the strip, so I left them alone. Some worker commands were interrupted before returning results.
  The final run covered all 120 GUI lint examples and 16 checker tests.
- Skipped live agent and launcher runs. Pane tests use the replacement sessions published by a simulated helm to verify
  the first frame before settings arrive. Launching and the protocol are unchanged.

### Review gate

Independent review led to aligning the green point with its outline, keeping the command and agent together in the
existing accessible text formatter and testing name truncation and hover help over permission requests.

The full spec review found one missing exception for reconnects. The written rule now lets the same session view keep
its last known agent and logo only while its listing is absent. Both reviewers verified the correction in a separate
delta review. The in-app wording review found no issues.

### Landing

The strip above the prompt now starts with the name of the agent that will get your message.

This landed together with four other plans. #7119 and #7127 change the same chat view, and all three still work
together. Since this work was built, main had gained the ten plans of the previous round (#7098, #7100, #7101, #7104,
#7105, #7106, #7108, #7109, #7111 and #7113), three earlier plans (#7097, #7102 and #7103), an SSH test (#7095), the
v0.48.2 release notes, a corrected Mac test, changes to how plans are reviewed (#7115, #7138 and #7140), planning text
and product council records. None of it changes this strip. An independent reviewer compared the five plans with each
other and with what main had when this round started, and found no conflict in behavior. I checked my own later fixes
and what main gained after that (the finished release notes, #7138, #7140, planning and council text) myself. That later
text changes no app code. The conflicts were in the TODO list, where I removed only this plan's entry, and in the
written rules for chats and the product's decision history, where #7119 and this plan both added text. I kept both.

I made one small edit to a rule and nothing in the app changed. The rule said that the logo moves above the name
whenever space is tight. It does that only once the strip is already on two rows, and the rule now says so. I checked
this locally.

The executor had already had the whole change reviewed against the rules. Because of the conflict in the rules, two
independent reviewers together read all of it again here. They found nothing that had to be fixed.

As the executor reported, the guide to working in a session still lists only the three settings and says that pending
choices appear below the prompt. The reviewers found that the Antigravity guide lists only the three settings too. I
left both because pages like these are updated in a separate docs refresh. No note or TODO entry tracks them. I also
left three older style warnings, described with the checks below.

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
