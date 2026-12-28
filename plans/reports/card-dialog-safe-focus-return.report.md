### What this was about

Clicking Tunnel and open on an approval card could leave Delete selected underneath the warning. A second Enter after
dismissing the warning, after the request expired or after Allow finished saving could delete the session. The
maintainer chose the same protection for all three exits and for both keyboard and mouse entry.

### Things you should know

A card's dialog closing over a confirmation or menu now returns to the previous control only if it is still there and
safe. Otherwise focus goes to a safe choice such as Cancel. Focus skips Discard in Settings even though the button looks
neutral. If a control disappears during that first redraw, the same protection applies. Later, unrelated focus loss
still uses the usual nearest control.

Add host still refuses to open over another dialog. It can open over an interrupted session's inline Replace question.
Closing Add host there returns the keyboard to the session card and leaves Replace unanswered. You can still
deliberately select Delete and press Enter.

### Open questions and possible follow-ups

The shortcuts guide describes the usual Escape behavior. At the next docs refresh, mention that returning from a card
can select Cancel instead. Website documentation is outside this code plan. No product decision remains.

### PRs

- [#7131 — Return focus safely after approval card dialogs](https://github.com/scode/farhelm/pull/7131/changes)

### Checks run, reused and skipped

Recorded Linux development runs used `cargo nextest run --locked -p farhelm-gui --lib`. Two earlier launches ended
before returning test results or recorder IDs. Neither counted as evidence.

- The focused regression run on c6b8be25 passed 9 of 9 with
  `-E 'test(/a_card_dialog|a_card_warning|an_expiring_tunnel_warning|a_card_never_returns_to_a_danger_menu_item|a_card_skips_a_danger_item_outside_the_tab_order/)'`
  (1a9fe82c-e967-4863-bb87-babb9b54646f).
- After review, on a2729fe4,
  `-E 'test(/layers_tests::|focus_tests::|approvals::|prompt_tests::|hosts::|terminal::tunnels|components::tests::select|sign_in::/)'`
  passed 942 of 942 (d07ae078-f952-40b0-8576-651c92d7cf9d), including the real Add host and tunnel flows, keyboard
  activation, expiry, a delayed save and focus after redraw.
- On ec2b5866,
  `-E 'test(/terminal::attached::.*(warning|consent|tunnel)|settings::.*(discard|warning)|session_list::.*delet/)'`
  passed 219 of 219 (4c447180-55bf-4b04-a438-51e8e1fc5531) to check ordinary warnings and deliberate actions outside the
  card path.
- Formatting, diff, instruction, test-delay and changelog checks passed. The spec checker reported no errors and 369
  warnings. I reran the static checks after an interruption. The runs on a2729fe4 and ec2b5866 still apply to 85004aa9
  because only comments changed after review. I skipped screenshot comparisons because drawing is unchanged and
  unrelated workspace suites because only desktop focus behavior changed.

### Review outcome

Opus High found no blocking defects. I clarified the focus rules in the code and added coverage for clicking Add host
over Replace and for returning to a harmless link by keyboard while the card survives. The whole-plan spec review found
three stale comments at 2078e2cd. I corrected and verified them locally at 85004aa9. The spec checker and review scope
comparison found no new obligations. No in-app wording changed, so I skipped the wording review.

### Landing

When a dialog opened from an approval card closes over a confirmation, the keyboard now goes to a safe choice such as
Cancel, never to Delete.

This landed together with four other plans. #7122 and #7125 add a menu for links in chats. It uses the same focus rules,
and both still work together. Since this work was built, main had gained the five plans of the previous round (#7114,
#7119, #7120, #7123 and #7127), the v0.48.2 release notes, changes to how plans are reviewed, planning text and product
council records. #7123 changes the approval card for Stop, which this doesn't affect. An independent reviewer compared
the five plans with each other and with what main had when this round started. Its one finding was that some tests in
#7130 used an outdated format number, which I fixed. I checked my own later fixes against the other plans myself. The
only conflict was in the TODO list, where I removed only this plan's entry and kept the others.

I corrected two code comments about where focus goes and changed nothing else. I checked those locally.

The executor had already had the whole change reviewed against the rules. Because it changes a product-wide rule, two
independent reviewers together read all of it again here. They found nothing to fix.

They noted one case that remains. If the keyboard was on the Discard button of a kept recording when you clicked the
card, it goes back to that Discard when the dialog closes. That button isn't part of a confirmation, and the plan keeps
ordinary returns as they were, so I left it. It has no TODO entry, so it needs one if you want it changed.

As the executor reported, the keyboard shortcuts guide still says that Escape always returns focus to where it was. I
left it because guides are updated in a separate docs refresh. No note or TODO entry tracks it. I also left three older
style warnings, described with the checks below.

On the test worker (arm64 Linux) I ran the unit tests of the desktop interface, the terminal grid, the helm, the
supervisor and the protocol with all five plans in place. All 13,910 that ran passed
(`8d30fc68-ef05-4be2-9724-05f33faab7b5`). It skipped 34 tests that are marked to be run separately, mostly benchmarks
and helpers that other tests start. Two of them need a real Mac.

After that I made the fixes in #7122, #7125, #7128 and #7130 and corrected comments in #7131. I then ran every
supervisor unit test on an x86_64 Linux test machine, and all 3,042 passed (`42abf66e-e6bf-4f08-9dfd-4f2ea651548f`). The
desktop interface and terminal grid tests also ran again on the worker with the final code, and all 7,483 passed
(`d2d703f4-5c5a-4b80-a758-dfdebb60bb0f`). The helm and protocol code didn't change after the first run.

I ran the tests for my fixes and their neighbours on an x86_64 test machine, and all 679 passed
(`4840f2d4-1c5e-4145-80c7-637bd4cc08d0`). With each part of the fixes in #7122, #7125 and #7128 taken out in turn, the
test meant to catch it failed, as it should (`85a69c59-a00a-49fa-aa12-fd456f9dc42e`). One of these tests never finished
and was stopped at its time limit, probably because the app kept redrawing. I didn't try this with the fixes in #7130.

Earlier runs of these tests had failures. In the first (`b2c3f148-286f-4980-8814-0a412139bcc0`), one of my new tests had
a mistake in its setup, and the other found the ignored click described in the notes on the link menu (#7125). In the
second (`52633728-8b63-40b6-ae7f-6fa866e851e4`), a check in one of my tests was too strict. A full run on the worker
(`0ea5e6a2-97f9-4b2f-8245-35ed5491ab25`) had started before I corrected the test of the context meter, and only that
test failed. It passes in the later runs.

All 282 command line and end-to-end tests that I selected passed (`cc8621f9-d4da-45ef-a6a7-63964769cb33`). They ran
before my fixes.

The reference screenshots all match on the final code (`b360a6a3-5cf0-44e4-b71e-34fdd492d2ff`).

The Rust linter passed for the whole project on the final code. I allowed three style warnings that were already on
main: a type with one much larger case (`large_enum_variant`), a roundabout error check in a test (`err_expect`) and a
needless copy in tests (`cloned_ref_to_slice_refs`). I left them because they are unrelated to this work. They have no
TODO entry, so they need one if you want them fixed.

I skipped the remaining end-to-end tests and the installer tests because the unit tests cover the changed parts with
stand-ins for the hosts. I used no live hosts and ran nothing on a Mac because this round's test machines run Linux.

The spec check reported no errors and 369 warnings, all older. The formatting, whitespace, changelog, TODO, instruction
and test delay checks passed. While I was testing, main gained only planning text and TODO entries. After the last test
runs I changed one code comment in #7122.

```sh
cargo nextest run --locked -p farhelm-gui -p farhelm-grid-model -p farhelm-helm \
  -p farhelm-supervisor -p farhelm-proto --lib
cargo nextest run --locked -p farhelm-supervisor --lib
cargo nextest run --locked -p farhelm-gui -p farhelm-grid-model --lib
cargo nextest run --locked -p farhelm --bins --test spawn_cli --test e2e \
  -E 'not binary(e2e) | test(direct_agents::) | test(host_creates::) | test(host_tabs::)'
python3 scripts/check-gui-goldens.py
cargo clippy --locked --workspace --all-targets -- -D warnings \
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
