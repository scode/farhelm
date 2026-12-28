### What this was about

If you moved from Discard to an approval card, pressing Escape or losing the card could put focus back on Discard. A
fresh Enter could then erase unsaved edits or a recording.

### Things you should know

Farhelm now skips Discard when returning focus, even when the button looks like an ordinary action. In the Settings
close question, focus returns to Keep editing. On a recording it goes home to the session. Other safe controls such as
Continue still get focus back. Deliberate Discard, ordinary dialog dismissal and Mac Tab order are unchanged.

### Open questions and possible follow-ups

None.

### PRs

- [#7108](https://github.com/scode/farhelm/pull/7108/changes) keeps focus off Discard when leaving an approval card.

### Checks run, reused and skipped

- On Linux at `84ff973ea080`, the Settings regression passed alone (run `8d960204-9057-4967-872e-dee2e3bcd5f9`), then
  all 355 selected tests passed (run `6a6830fa-f6de-41a2-b79b-91ae7372cb7a`,
  `cargo nextest run --locked -p farhelm-gui --lib -E 'test(a_card_) | test(discard) | test(approvals::region_tests::) | test(focus_tests::) | test(prompt_tests::) | test(layers_tests::)'`).
  Both isolated Settings runs used the same command with
  `-E 'test(=settings::tests::a_card_skips_discard_in_settings)'`.
- The first 355-test run (`8d498a79-af81-4922-9e24-b0f602982472`, same selection) exposed a wrong expectation about
  initial focus. The isolated rerun (`051cbe70-4f03-4b62-9aa8-b45fb9f241ad`) exposed another about which footer button
  was nearest. I corrected the test and positioned the card beside Close.
- The new tests check the Settings footer and close question, the recording bar and a recording notice. Review covered
  the other notice variants, custom agents, recipes, templates, checkout fields and host settings because they use the
  same button or question logic.
- Diff, formatting, changelog and test-delay checks passed. The spec checker reported 370 warnings and no errors.
- No checks reused. Skipped screenshot comparisons because appearance is unchanged and the full suite because the
  selected tests cover focus and activation.

### Review gate

Opus high found no behavior issue. I tightened the Settings assertion, clarified the changelog and comments and checked
each Discard action. Both parts of the full spec review were clean at `84ff973ea080`. No in-app text changed, so I
skipped wording review.

### Landing

Leaving an approval card no longer puts focus back on Discard.

This landed together with nine other plans. #7106 changes where Tab goes inside a card, which doesn't affect where focus
returns. Since this work was built, main had gained eight earlier plans (#7087, #7088, #7089, #7094, #7095, #7097, #7102
and #7103), a change to the plan review page (#7115) and planning text. One of them, #7103, makes the live recording's
buttons ignore repeated clicks. Both protections stay in place on the recording controls. An independent reviewer
compared all of these and found no conflict in behavior. The change went onto the new main as delivered. In the TODO
list it removes only this plan's entry.

I made two small edits to the text, and nothing in the app changed. The rule's list of places with a Discard button now
includes the one beside a field, and one link in a comment works again. I checked these locally.

The executor had already had the whole change reviewed against the rules. Because Discard throws work away, two
independent reviewers together read all of it again here against all the rules that apply to it. They found nothing that
had to be fixed.

They noted two things that remain:

- Cancel in the credential editor also drops what you typed, and focus can still return to it. I left it because this
  plan covers Discard buttons only.
- Only some of the Discard buttons have a test of their own. If a later change dropped the protection from one of the
  others, such as those for recipes and templates, no test would fail. I left it because all of them are protected now.

Neither has a TODO entry, so they need one if you want them changed. The only other things I left are three older style
warnings, described with the checks below.

On the test worker (arm64 Linux) I ran the unit tests of the desktop interface, the helm, the supervisor and the
protocol with all ten plans in place. All 13,727 that ran passed (`39a5e22c-e0a8-4677-bd8a-86560041d437`). So did 196
tests of the command line tool (`64a650e9-50a5-409d-b852-a76893956a49`). I fixed #7101 and #7113 and made small edits to
#7098, #7106 and #7108 during these checks (their own reports have the details). After the last edit I ran the desktop
interface's and supervisor's tests again on the final code, and all 10,346 passed
(`bd6579cf-3ca4-458c-ab38-2c4cd29e0b6b`). None of those changes touches the helm, the protocol or the command line tool,
so their results still count. The first run skipped 34 tests that are marked to be run separately, mostly benchmarks and
helpers that other tests start. Two of them need a real Mac.

On an x86_64 Linux test machine, all 96 tests of applying templates and dismissing upload messages passed on the final
code (`fa29555f-4ac3-4750-9b1c-eaed002dc829`). With my two fixes taken out, the four tests that cover them failed, as
they should (`9a5ae573-d6b4-4650-87b7-b46a3422ffe1`). An earlier version of the new chat test failed because its setup
never put a link under the button (`4332a463-af25-4cea-9d43-12f0221f5c71`). It failed the same way in a longer run that
I then stopped (`0a105c41-e118-4301-8a2e-cb73c97d8075`). I corrected the setup.

The reference screenshots all matched (`a9ebe206-3761-41f1-a3f5-c41e5ac8f138`). I made my last edits after that run.
They change tests, the limit raised in #7098 and the wording of one message. No screenshot shows any of these.

The Rust linter passed for the whole project, and again for the desktop interface on the final code. I allowed three
style warnings that were already on main: a type with one much larger case (`large_enum_variant`), a roundabout error
check in a test (`err_expect`) and a needless copy in tests (`cloned_ref_to_slice_refs`). I left them because they are
unrelated to this work. They have no TODO entry, so they need one if you want them fixed.

I skipped the end-to-end and installer tests because the unit tests cover the changed parts with stand-ins for the
hosts. I used no live hosts and ran nothing on a Mac because this round's test machines run Linux.

The spec check reported no errors and 369 warnings, all older. The formatting, whitespace, changelog, TODO and
instruction checks passed. The test delay check first stopped at its size limit. It passed after I raised the limit in
#7098, and its own tests passed too. While I was checking and merging, main gained a corrected Mac test of dragging the
window, the draft v0.48.2 release notes and planning text. None of that touches this work, so the results still count.
Apart from those, main now matches the tree I tested.

```sh
cargo nextest run --locked -p farhelm-gui -p farhelm-helm -p farhelm-supervisor -p farhelm-proto --lib
cargo nextest run --locked -p farhelm --bins --test spawn_cli
cargo nextest run --locked -p farhelm-gui -p farhelm-supervisor --lib
cargo nextest run --locked -p farhelm-gui --lib \
  -E 'test(upload_dismiss) | test(direct_sequence) | test(a_listed_model_takes_the_blame)
      | test(templates::apply_tests)'
python3 scripts/check-gui-goldens.py
cargo clippy --locked --workspace --all-targets -- -D warnings \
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
