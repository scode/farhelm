### What this was about

A remote agent might ask you to open a preview at `localhost:8123`. On Linux, opening that link would reach whatever is
listening on port 8123 on your own computer. The old card offered to allow all local-network links from the host without
explaining where this one would go.

### Things you should know

As agreed, the card names the remote host and port, keeps the full link visible and warns that opening it reaches this
computer. Open waits for the usual pause and opens the original link once. Deny opens nothing. Neither choice saves
permission.

This applies to remote loopback links with a nonzero port, including the default HTTP and HTTPS ports. Port zero and
local sessions keep their usual cards. Public-link permission alone doesn't cover local-network links. You can still
grant local-network access in host settings, and existing grants still work without a card. Linux gains no tunnel.
Clicking links in a terminal or transcript works as before.

### Open questions and possible follow-ups

The Mac tunnel card explains where Open goes but omits why allowing public links alone still leaves a prompt. That
omission predates this change. The plan explicitly preserves the Mac warning, so I left it for separate review.

### PRs

- [#7109](https://github.com/scode/farhelm/pull/7109/changes) limits Linux approval of remote localhost links to Open
  and Deny.

### Checks run, reused and skipped

- Ran `cargo nextest run --locked -p farhelm-gui --lib -E 'test(approvals::)'` on Linux. All 150 tests passed at
  `2cb48152` (`6f4e48e9-f7ca-4b31-a90f-176877f9d2d9`). With the added check of visible and accessible text, all 151
  passed at `1944a5b5` (`08a835ad-6b5c-4f42-8973-691d16804f7f`). These cover the pause and both platforms' answer sets
  using injected platform choices. After the wording edit, all 151 passed again (`657080be-1710-446e-b2b7-c01a87c81f60`,
  `5c3d728e`, identical tree to `4cba0175`).
- Checked existing helm tests for one-time opening, denial and saved permissions by inspection. The helm didn't change.
  No native Mac run or broader GUI suite because the change is confined to the approval card and no screenshot fixture
  shows this request. No earlier runtime results needed for the final run.
- Spec, instruction, changelog, Rust and Markdown formatting and test delay checks passed. Reused the delay, Markdown
  and changelog checks from `1944a5b5` because only a Rust string and its expected value changed. The spec checker
  reported 370 warnings. Those on touched files concern existing wording and links.

### Review gate

Independent code review led to clearer names and test diagnostics and a test of how the card displays and reads out a
host name containing a direction control. Full spec review passed at `1944a5b5`. The wording review led to “Allowing
public links doesn't cover local-network links.” I verified the correction and its test locally. No review finding
remains open for this change.

### Landing

On Linux, when a remote agent asks to open a localhost link, the card now warns that it opens on your own computer and
offers only Open and Deny.

This landed together with nine other plans. #7106 lets Tab reach a card's buttons on a Mac, and handles these two like
any others. Since this work was built, main had gained eight earlier plans (#7087, #7088, #7089, #7094, #7095, #7097,
#7102 and #7103), a change to the plan review page (#7115) and planning text. None of it changes approval cards. An
independent reviewer compared all of these and found no conflict in behavior. The only conflict was in the record of
past decisions, where I kept every entry.

I changed nothing in the PR. The executor had already had the whole change reviewed against the rules. An independent
reviewer read all of it again here against all the rules that apply to it, and found nothing to fix.

As the executor reported, the Mac card still doesn't say why allowing public links leaves this prompt in place. The
executor left it because the plan keeps the Mac warning as it is. It has no TODO entry, so it needs one if you want it
changed. The only other things I left are three older style warnings, described with the checks below.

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
