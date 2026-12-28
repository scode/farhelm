### What this was about

Turning off conversation hook setup stops future installation and updates. A hook already on a host can still tell
Farhelm which conversation to resume. The guides had implied that turning off setup would always disable Restart.

### Things you should know

The Grok, Antigravity and Agent hook injection guides now explain how to stop those reports. Turn off setup, then remove
Farhelm's Grok hook file or the whole Farhelm plugin folder on every host where you started that agent with setup on. If
you installed a reporting hook yourself, check it separately even on hosts where setup was never on. Removing Farhelm’s
files leaves those hooks alone. The same distinction applies if a host prevents setup. Antigravity (Farhelm) tracks
conversations without these hooks.

This changes only documentation. No host files or settings changed.

### Open questions and possible follow-ups

I recommend stopping here for this part of the user experience effort. The existing controls work as intended. The
Custom commands guide also mentions opting in without explaining what happens after opting out. I left that page for the
next docs refresh because the approved correction covers only the three guides above. It already links to the corrected
instructions.

### PRs

- [#7148 — Explain when installed hooks keep reporting](https://github.com/scode/farhelm/pull/7148/changes)

### Checks run, reused and skipped

I checked the three guides with setup on, with no hook installed, and with a hook left on disk after setup was turned
off. I also checked the host policy and manual hook cases against the product rules. Formatting, whitespace checks, the
spec checker and the website build including internal links passed. The spec checker reported 369 warnings. The only one
naming an edited file concerns an unrelated tunnel rule referencing the TODO list. No checks reused. I skipped runtime
tests because the change affects only documentation and its review mapping.

### Review outcome

Opus reviewed the guides. I clarified which hosts to check, when Grok's hint clears, and how to restore missing hooks.
Both parts of the spec review covered the full change together. I corrected the Antigravity wording locally and verified
it against the manual hook case. A manually installed hook can also supply a conversation ID. I skipped the in-app text
review because no app wording changed.

### Landing

The Grok, Antigravity and hook guides now explain that turning off hook setup leaves installed hooks working, and how to
remove them.

This landed together with nine other plans. Since this work was built, main had gained the five plans of the previous
round (#7122, #7125, #7128, #7129, #7130 and #7131) and planning text. None of it changes these hooks or guides. An
independent reviewer compared the ten plans with each other and with what main had when this round started. Its one
finding was that the warning about unfinished messages could disappear (fixed in #7147). I checked my own later fixes
against the other plans myself. The only conflict was in the TODO list, where I removed only this plan's entry and kept
the others.

I changed nothing in the PR. The executor had already had the whole change reviewed against the rules. One independent
reviewer read all of it again here with the rules most relevant to it and found nothing to fix. Plans normally don't
edit the guides, but you approved this one to change these three.

Two things remain:

- As the executor reported, the Custom commands guide still mentions opting in without saying what happens after opting
  out. The executor left it for the next docs refresh because the plan covers only these three guides. No note or TODO
  entry tracks it.
- The guides don't say whether an agent that is already running keeps using a hook after you delete its files. I left
  that because nobody has checked how Grok and Antigravity behave. It has no TODO entry, so it needs one if you want it
  looked at.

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
