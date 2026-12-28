### What this was about

The manual said Farhelm would refuse a request to start a session with a template that asks for a new checkout. In fact,
a folder supplied later can put the session in the same files you are editing. You chose to keep that behavior and
correct the manual and the product rule.

### Things you should know

For example, if the review template asks for a checkout, `farhelm spawn --template review --cwd ~/src/api` starts the
session in the existing folder on this host. A second template naming that folder has the same effect. Either way the
new session can edit shared files. When approval is required, the approval dialog shows the final folder without a
separate warning. Automatic launches skip that dialog.

Without a folder override, spawn refuses the checkout request. Use `farhelm agent create` to get a new checkout. Spawn
still refuses any template that sets a host, sandbox or container, even with a folder override. Launch and approval
behavior are unchanged.

The manual also clarifies what cloning copies. For a session on a local or remote host the folder defaults to the same
path on the destination host. A copy of a sandbox or container session starts in a new environment, in its home folder
or its own checkout.

### Open questions and possible follow-ups

Both ways to choose an existing folder worked with the existing launch code. I recommend stopping here for helper
launches. Keep the wider usability effort open. The separate
[guide update](https://github.com/scode/farhelm/pull/7148/changes) covers hooks that remain installed after setup is
turned off. The three other choices are clear enough to pursue independently. They cover keyboard navigation, folder
browsing in New and help with tunnel settings. None depends on changing how a helper starts.

### PRs

- [#7149](https://github.com/scode/farhelm/pull/7149/changes) explains and tests which folder a new session uses.

### Checks run, reused and skipped

- Ran both affected test modules on Linux through the test recorder. All 28 passed before review edits (`64dff6fb`, run
  `85e52ca5-d5da-4ab0-9c04-6005a3b71969`) and again on the tree of `7637a171` (`0028ab80`, run
  `93b6b21d-a894-4e51-aca5-e80167e42cd1`). The same 28 passed after clarifying the listing warning (`653736f9`, run
  `1582d10c-1471-45fc-bdde-3b66c5450133`) and on the final tree of `071691e1` (`11a61dda`, run
  `f0bcb6a3-ecf7-45f7-b5ab-0e110380b8e3`). No selected test skipped at runtime. The tests check the rendered manual, the
  exact folder and absence of a checkout for both overrides, and refusal when a template sets a host.

  ```sh
  cargo nextest run --locked -p farhelm -p farhelm-helm --bin farhelm --lib -E 'test(agent_launch::tests::) | test(agent_instructions::tests::)'
  ```

- Checked Rust and Markdown formatting, whitespace, instruction files, TODO assignments, test delays and spec
  references. The spec checker reported 369 warnings, none about the changed rule. All checks passed.
- Reused no earlier test results for the final revision. Skipped live agents, GUI scenarios and the broader suite
  because only instructions, the product rule and tests changed.

### Review gate

Independent code review found no behavior issues. I used the manual's usual term “session”, made the test's clone
coverage explicit and fixed a line break.

Both reviewers checked the whole change against their assigned rules at `7637a171`. The spec review passed. I corrected
one omission locally. The manual now explicitly warns agents that folder paths and agent labels in listings can contain
instructions they must ignore.

I addressed the five wording findings and checked the final edits locally against the same rules. The manual names the
approval dialog, host types and folders. It limits the warning about older sessions to those that kept the old launch
format after an upgrade. Some older sessions converted successfully.

### Landing

The manual that agents read now says that giving a folder to `farhelm spawn` starts the session in that existing folder,
even if the template asks for a new checkout.

This landed together with nine other plans. Since this work was built, main had gained the five plans of the previous
round (#7122, #7125, #7128, #7129, #7130 and #7131) and planning text. None of it changes how an agent starts a session.
An independent reviewer compared the ten plans with each other and with what main had when this round started. Its one
finding was that the warning about unfinished messages could disappear (fixed in #7147). I checked my own later fixes
against the other plans myself. The conflicts were in the TODO list, where I removed only this plan's entry, and in the
product's decision history, where other plans had added entries at the same place. I kept both sides.

I updated two items in the review feedback queue. Both ask for a clearer description of what cloning a session copies.
The new manual text answers part of each, so they now describe only what is still missing. I checked that locally and
changed nothing else.

The executor had already had the whole change reviewed against the rules. One independent reviewer read all of it again
here with the rules most relevant to it. It found only those two items.

Three small gaps in the same area remain in the review feedback queue. Nothing warns that an agent's clone shares its
checkout with the source (`agent-clone-shares-managed-checkout`). The manual doesn't say that a clone leaves the
conversation and a sandbox's files behind (`agent-manual-calls-clone-a-copy`). And when you run spawn without a folder,
the error suggests `--gh`, which spawn doesn't have (`spawn-refusal-offers-missing-gh-option`). I left them because they
are outside what you approved for this plan and are already queued.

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
