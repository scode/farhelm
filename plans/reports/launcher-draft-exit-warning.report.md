### What this was about

You could type a first message in New session, launch and switch away, then restart to update while the host was
refusing the launch. The only copy could disappear without warning. Quit, closing the main window and Restart to update
now ask before discarding edited first messages. The warning includes New session, Clone and Replace with, even if the
field is hidden or you dismissed a launch notice.

### Things you should know

One question covers both existing sessions and the launcher. It starts on Cancel, tells you how many first messages are
at risk and how to find them, and never quotes them. Cancel leaves the app open.

For example, “Discard unfinished messages and restart?” can say “The session launcher holds 1 first message.” and
“Farhelm is still waiting for the launch result. Cancel to wait for it.” **Discard and quit** confirms Quit or window
close. **Discard and restart** confirms the update. Either can lose the local copy. If the app exits while still waiting
for a host to wake, it never sends that launch. An already submitted launch can still succeed.

After Cancel, copy or edit Initial prompt in the session launcher. If hidden, choose a supported agent on the Agent tab.
For a refusal, use Open launcher on the notice. If you dismissed it, reopen New session or repeat Clone or Replace with…
on the original session after any pending launch finishes. If Farhelm kept a submitted copy because it couldn't identify
the session, use Copy first message in New session once any pending launch finishes. Check the session list before
resending.

I found that closing the window through the operating system could let a late refusal move focus from Cancel into the
launcher. Farhelm now treats that close as user input. A refusal leaves Cancel focused, and a successful New leaves the
current session selected. If the launcher is waiting for a result, cancel to wait. Confirming exits immediately. As
agreed, you may see the warning just before a successful launch. If the result changes the warning while you're reading,
the new warning must appear before a fresh press can confirm it.

Untouched template text, Undo back to it, blank text and a form you deliberately closed don't trigger a warning on their
own. A retained submission still counts. Its unchanged form doesn't add a second message. Editing the form does. Two
separate forms with the same text count separately.

### Open questions and possible follow-ups

One optional test would click Restart to update in the actual menu and have the host refuse immediately. The restart
test already covers a changed warning after pressing Tab. The real menu click itself counts as input, so I concentrated
the extra tests on the native close that missed that input.

The separate change to which existing sessions need a warning can land in either order. Both update the same exit rule.
Keep the launcher count alongside the session checks.

### The PRs

- [#7157](https://github.com/scode/farhelm/pull/7157/changes) protects edited first messages in the exit warning.

### Checks run, reused and skipped

On Linux the baseline passed 1,287 tests (`bcc83693-2d80-44ca-9c52-93ed77336e42`). The first integrated run
(`099d7c80-8a7d-49bd-9f09-1fedfe8ed18c`) was interrupted during evidence collection, so I did not count it as a pass.
Eight focused tests of launch recovery, wake and exits then passed (`e887a359-e958-4f54-b966-72a60e3c62aa`), followed by
all 1,294 selected tests on `98aeb1c0`, the tree at `30d29a14` (run `f3ecca05-c61c-431c-bbde-62ef37abd99e`). These
exercise real field edits, recovery after a refused launch, more than one draft, delayed replies and each exit with a
simulated updater.

I reproduced the focus jump in run `ba503f9c-c5cb-4870-b3ba-dd6046234909`. Both new tests passed after the fix
(`ab2945bc-4aaa-4f96-a44a-87d782d82007`). I then added focus and operations tests to the selection below. All 1,414
selected tests passed on `d24e6708`, the same tree as `cf8b06d0` (run `4395a112-4d36-4a44-a68c-a9faa4844afc`).

I reran this selection after the wording review. All 1,414 passed on the final tree (`49f68fd2`, identical to
`208db5c1`, run `fa4455ef-8b1e-40bb-9ac7-2ab297f534b3`). No earlier result substitutes for a final check.

`python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Launcher drafts, desktop exits, prompt and layers' --concurrency '4 nextest slots, 0 retries' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^(launcher::|desktop::|layers_tests::|prompt_tests::|drafts::|focus_tests::|operations_tests::)/)'`

Rust and Markdown formatting, whitespace, changelog, instructions, TODO, delay explanations and spec checks passed. The
spec checker reported 369 warnings. No screenshot scene shows this exit question. I skipped unrelated suites and a live
restart because the simulated window and updater let us verify exactly when quitting and restarting would occur.

### Review gate

Independent review caught a misleading suggestion that quitting while a host wakes could still start a session, recovery
advice that required opening New session before it was available, an outdated comment and missing retry coverage. I
corrected the wording and comment and added tests for wake and repeated submissions.

The full spec review found the focus problem above and two misleading comments. I fixed all three. Both reviewers of the
changes found no further issues at `cf8b06d0`.

I applied all four wording findings and verified the corrections locally. The warning now names the Agent tab, Open
launcher and New session, clarifies when to use Copy first message and shortens the explanation of a pending launch.

### Landing

Quitting, closing the main window and restarting to update now warn you when the launcher holds a first message you
haven't sent.

This landed together with nine other plans. Since this work was built, main had gained the five plans of the previous
round (#7122, #7125, #7128, #7129, #7130 and #7131) and planning text. None of it changes the launcher or this warning.
An independent reviewer compared the ten plans with each other and with what main had when this round started. Its one
finding was that the warning about unfinished messages could disappear (fixed in #7147). I checked my own later fixes
against the other plans myself. The conflicts were in the TODO list, where I removed only this plan's entry, and in the
product's decision history, where other plans had added entries at the same place. I kept both sides.

The plan about which existing sessions need this warning, `visible-quit-warnings`, was finished while this round was
running. It lands in the next round, where I will check the two together.

I fixed one problem in how this fits with the rest of the app. If the warning opened while the launcher was waiting for
a launch to go out, the launcher could hide itself and take the unanswered warning with it. The launch still went out
and Farhelm stayed open, but the question was gone. It now stays until you answer it. The code for this is in #7147, and
this PR adds the test.

I also corrected some rule text. Farhelm doesn't move the keyboard or switch sessions when a result arrives after you
have moved on to something else. This plan makes a request to quit count as moving on when it opens the warning, but the
shared rule still named only key presses and clicks. It now names the quit request too, and three other rules and a few
code comments refer to it instead of repeating it.

The executor had already had the whole change reviewed against the rules. Two independent reviewers together read all of
it again here against every rule that applies. They found the vanishing warning and the outdated rule. Two fresh
reviewers then checked my changes. They found no problem in the app, only the other rules and comments that repeated the
old wording. I corrected the ones that could mislead a reader and checked them locally.

One rare gap remains. Suppose a Clone or Replace is refused, you dismiss the notice, and the original session is then
deleted. The warning still counts your message, but its advice says to repeat the Clone or Replace, which you can no
longer do. I left it because it takes several unusual steps and needs a decision about where to show the message
instead. It has no TODO entry, so it needs one if you want it fixed.

On the test worker (arm64 Linux) I ran the unit tests of the desktop interface, the terminal grid, the helm, the
supervisor, the protocol and the command line program with all ten plans in place. All 14,119 that ran passed
(`3311c114-e0d6-4beb-a8d8-f6adf8b388a3`). It skipped 34 tests that are marked to be run separately, mostly benchmarks
and helpers that other tests start.

After that I made the fixes in #7147 and #7157 and corrected text in #7146 and #7149. The desktop interface and terminal
grid tests then ran again on the worker with the final code, and all 7,510 passed
(`68be0682-6617-43a2-a952-a50c43028811`). My fixes changed no code outside the desktop interface.

On an x86_64 Linux test machine I ran the desktop interface tests around my fixes. All but one of 2,511 passed
(`e03f916e-c5eb-42b8-a3b8-1f632916deb3`). The one was a new test of mine that started from a wrong assumption. I
corrected the test and it passed with its neighbours, 224 in all (`93a0ff78-510d-4716-b546-d5c9a3b153b4`). I then took
out the whole fix in #7147, and the tests in #7147 and #7157 that cover it failed, as they should. The tests in #7147
also failed when I took out only the main parts of how it hands the keyboard back, one at a time
(`a38d5578-f4b4-49a2-8eba-621be43c5450`).

Two earlier runs of these tests also failed because of mistakes in how my new tests were set up, not because of the fix
(`e9fc0845-053f-48b4-85da-c8ae64e10bfe`, `593a5973-279b-4ca2-86c7-918913fa932b`).

All 283 command line and end-to-end tests that I selected passed (`7a19f5f0-5567-405b-97f0-c54d2e76f777`). They ran
before my fixes. Both benchmarks of long chats passed (`a0cf2d3c-aa5f-4c2a-94bc-b26923f78127`), also before my fixes.

The reference screenshots all match on the final code (`28bd4eb5-775f-4392-922b-df7b4e7d61c9`).

The Rust linter passed for the whole project on the final code. I allowed three style warnings that were already on
main: a type with one much larger case (`large_enum_variant`), a roundabout error check in a test (`err_expect`) and a
needless copy in tests (`cloned_ref_to_slice_refs`). I left them because they are unrelated to this work. They have no
TODO entry, so they need one if you want them fixed. The linter also printed a few older warnings about unused
dependencies and package details, which don't make it fail.

I skipped the remaining end-to-end tests and the installer tests because the unit tests cover the changed parts with
stand-ins for the hosts. I used no live hosts and ran nothing on a Mac because this round's test machines run Linux.

The website built, including the check of its internal links, and its release notes tests passed. The spec check
reported no errors and 369 warnings, all older. The formatting, whitespace, changelog, TODO, instruction and test delay
checks passed. While I was testing, main gained only #7146 and #7152, which are part of this round, and planning text.
After the last test runs I changed two code comments in #7147.

```sh
cargo nextest run --locked -p farhelm-gui -p farhelm-grid-model -p farhelm-helm \
  -p farhelm-supervisor -p farhelm-proto -p farhelm --lib --bins
cargo nextest run --locked -p farhelm-gui -p farhelm-grid-model --lib
cargo nextest run --locked -p farhelm-gui --lib \
  -E 'test(desktop::) | test(layers) | test(prompt) | test(focus) | test(launcher::) | test(settings::)'
cargo nextest run --locked -p farhelm-gui --lib -E 'test(outlives) | test(layers) | test(exit)'
cargo nextest run --locked -p farhelm --bins --test spawn_cli --test e2e \
  -E 'not binary(e2e) | test(direct_agents::) | test(host_creates::) | test(host_tabs::)'
cargo nextest run --locked -p farhelm-gui --lib --release --run-ignored only \
  -E 'test(/rendering::benchmark_plain/)' --no-capture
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
