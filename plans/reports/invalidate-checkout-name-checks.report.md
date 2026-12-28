### What this was about

A template sequence could switch hosts or environments and back before the launcher redrew. If a folder check was still
running, its reply could then pick a checkout folder, add an unnecessary number or show an error for a choice the user
had already left.

### Things you should know

Switching away now retires the check immediately, even if the final destination looks identical. The launcher checks
again on return. A launch waiting on the old check stops, so the user can review the fresh folder and launch again.
Reapplying the same numbered base on the same host and repository without a detour keeps the number.

### Open questions and possible follow-ups

None.

### PRs

[Discard stale checkout previews after destination changes (#7102)](https://github.com/scode/farhelm/pull/7102/changes)

### Checks run, reused and skipped

- The initial checkout selection passed 194 tests (`60ef1bef-fe2e-4df9-b89d-8c0dd4253138`). With the regressions in
  place, all 1,568 launcher and template tests passed (`c291d11c-0580-43de-b21b-ad65275e231a`). They cover free, taken
  and failed replies before and after redraw, including a waiting launch. I reused the run at `dc713f5a` for `75bc2769`
  because only the spec routing changed.
- Initial worker command was
  `python3 scripts/record-test-run.py --kind development --runner nextest --selection checkout1 --concurrency 4 -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/launcher::checkout_tests::|templates::apply_tests::|launcher::draft::/)'`.
- Final worker command was
  `python3 scripts/record-test-run.py --kind development --runner nextest --selection checkout2 --concurrency 4 -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/launcher::|templates::/)'`.
- Diff whitespace, rustfmt, dprint, instruction links, changelog format and spec checks passed for the code and its rule
  references. The spec checker reported 370 warnings, seven naming touched paths. None concerned the new trigger or
  regression tests. The test-delay check timed out once and passed on retry.
- The failure depends on reply ordering in the launcher. Deterministic tests exercise both orders, so I skipped manual
  platform checks, live remote sessions and unrelated suites.

### Review outcome

Code review found no behavioral issue. I clarified the preview comment and changelog, labeled regression cases and
linked them to the existing rules. No in-app wording changed, so the wording review was skipped.

The whole change was reviewed, then verified via delta review. The spec checker now includes the rule about template
edits when checkout preview invalidation changes.

### Landing

When a template switches to another host or sandbox and back, the launcher now ignores a folder check that was still
running and asks again.

This landed together with seven other plans. None of them changes the launcher. Since this work was built, main had
gained three earlier plans (#7090, keeping the typing line in view, #7091, clearing setup advice when you adopt a
replacement host, and #7092, when Farhelm offers to forget a container host), the v0.48.1 release notes and planning
text. #7090 changes the text field that the launcher also uses, but nothing about folder checks. An independent reviewer
compared all of these and found no conflict in behavior. Apart from the test described below, the change went onto the
new main as delivered. In the TODO list it removes only this plan's entry.

I changed one test and nothing in the app. The test for a launch that is waiting on the old check edited the launcher's
setup directly, which no user can do. So it expected the message for a launch overtaken by something else, while a user
would see the plain line saying that their own change canceled it. The test now applies a template the way the launcher
does and expects the plain line. I checked that it fails when the fix is taken out.

The executor had already had the whole change reviewed against the rules. Two independent reviewers together read all of
it again here and found the problem with the test. Two fresh reviewers then checked the new version and found nothing
more to fix. The run without the plan's fix is `7c0ad811-adde-478e-95df-f1192a01e57e`.

This landing adds no follow-ups about the change itself. The only other things I left are three older style warnings,
described with the checks below.

On the test worker (arm64 Linux) I ran the unit tests of the desktop interface and the helm with all eight plans in
place. All 10,169 that ran passed (`f5c0b8ad-0740-4a9d-a096-75c5b6691abe`). I then made a small fix to #7087 and rewrote
a test in #7102 (their own reports have the details). After that I ran the desktop interface's tests again on the final
code, and all 7,273 passed (`8f41601f-77b1-4311-acd3-ef66c07672de`). Neither change touches the helm's code, so its
results still count. The first run skipped 21 tests that are marked to be run separately, mostly benchmarks. Two of them
need a real Mac.

The Rust linter passed for the desktop interface and the helm, and again for the desktop interface after those changes.
I allowed three style warnings that were already on main: a type with one much larger case (`large_enum_variant`), a
roundabout error check in a test (`err_expect`) and a needless copy in tests (`cloned_ref_to_slice_refs`). I left them
because they are unrelated to this work. They have no TODO entry, so they need one if you want them fixed.

I skipped the reference screenshots. None of them shows the new messages, and the controls that do appear in them, such
as Send and Cancel on a live recording, look the same as before. I skipped the protocol tests because no plan changes
that code, and for the supervisor I ran only its tests of direct chats, which include code that #7088 changes. I skipped
the end-to-end and installer tests because the unit tests cover the changed parts with stand-ins for SSH and the hosts.
I used no live hosts and ran nothing on a Mac because this round's test machine is a Linux machine with simulated hosts.

The spec check reported no errors and 370 warnings, all older. The formatting, whitespace, changelog, TODO and test
delay checks passed. While I was checking and merging, main gained only planning text, including #7107 and #7110, so the
test and linter results still count. Apart from that text, main now matches the tree I tested.

```sh
cargo nextest run --locked -p farhelm-gui -p farhelm-helm --lib
cargo nextest run --locked -p farhelm-gui --lib
cargo nextest run --locked -p farhelm-supervisor --lib -E 'test(/direct_agent::/)'
cargo clippy --locked -p farhelm-gui -p farhelm-helm --all-targets -- -D warnings \
  -A clippy::large-enum-variant -A clippy::err-expect -A clippy::cloned-ref-to-slice-refs
cargo clippy --locked -p farhelm-supervisor --all-targets -- -D warnings \
  -A clippy::large-enum-variant -A clippy::err-expect -A clippy::cloned-ref-to-slice-refs
python3 -B scripts/spec-for check
python3 -B scripts/todo-picker.py check
python3 releasing/check-changelog.py format
python -B scripts/check-test-sleeps.py
dprint check <changed Markdown files>
cargo fmt --check
git diff --check <base> <tip>
```
