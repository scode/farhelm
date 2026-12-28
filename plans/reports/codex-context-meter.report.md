### What this was about

Codex (Farhelm) sessions had no context meter. The maintainer approved using the last model call as a display estimate,
including instructions. The desktop now shows the percentage beside the prompt and exact counts on hover. A call using
42,000 of 100,000 tokens shows 42%.

### Things you should know

The percentage uses the whole reported window. It can lag while you type or while a turn runs. Codex sometimes reports
only an increment when filling a window. Farhelm hides the meter if the breakdown can't establish a normal call. The
estimate never drives model choice, permissions or dispatch.

A reading can survive idle time, a permission wait, reconnecting and a supervisor update. A fresh run or conversation
starts without one. If output goes missing or a goal starts before resume finishes, Farhelm can miss a temporary model
change. A report of the conversation defaults can't settle that. The meter can stay blank until Codex identifies the
turn's model or starts a new turn and supplies a usable reading. On the first update from an older version, Farhelm may
have to wait even if the loss happened on a previous turn. Older sessions didn't record which turn missed a model
change. When space is tight, saving history takes priority over saving the reading.

### Open questions and possible follow-ups

I recommend stopping here for this part of the direct-agent experience. Ordinary calls supplied the expected reading in
scripted sessions. Tests also showed that updates can keep it without another call. The remaining gaps follow from
missing evidence. Filling them locally would require guessing which model ran or estimating tokens, both outside the
approved approach.

### PRs

- [#7128](https://github.com/scode/farhelm/pull/7128/changes) shows Codex context usage and keeps it across supervisor
  updates.

### Checks run, reused and skipped

On Linux with systemd, the recorded nextest runs used four slots and no retries.

- `cargo nextest run --locked -p farhelm-supervisor --lib` with the ignored checkpoint writer selected generated the new
  fixtures (42904526-90dd-4cf0-8883-37885c476d3d). The focused Codex, checkpoint, host adoption and service selection at
  735c8cf913a02a5f9c3d9ba9357d225698d8c05b passed all 438 tests (db5107cb-d5af-4f7a-8fec-9cccbea131b6). The first run
  (8fc2807b-6e8e-4314-9653-26ea1af838d9) exposed an incomplete settings sample. The corrected recovery test passed alone
  (38311615-a34d-4e25-961d-f5f55f819f68).
- Reused the Antigravity adoption and service results above because later repairs affect only Codex model attribution.
  Reran the supervisor selection with
  `-E 'test(direct_agent::codex::) | test(direct_agent::checkpoint::) | test(direct_agent::runtime::tests::codex::)'`
  after each repair. All 246 passed (dab41535-39be-4986-8814-bfc808d5d33c), then all 247 including the older-session
  regression (7c176018-ad99-411c-8643-7a5939c550d2).
- Reused `cargo nextest run --locked -p farhelm-gui --lib -E 'test(direct_agent::tests::strip::)'` at
  94743b895c60c005c0f05638934099a61a5d6c8e. All 22 passed (c7805757-21ce-4b63-966a-3789c838b6d9). Only supervisor files
  changed afterward. Fractional width rounding failed the first comparison (a1fe5f69-25bb-48f4-835d-572452c7e1d6).
  Checking the visible edges passed alone (ee226863-7e54-4a18-9500-75a9b621173c).
- Checked the Codex 0.180.0 schema and upstream accounting. Formatting, changelog, diff and spec checks passed. The base
  revision's test delay checker stopped at 64 MiB. Main's checker at b49d322d90ec4eb0f3448ddf73d09c7f51d778c1 raises
  that limit to 128 MiB and found no unexplained delays.
- Skipped live vendor turns and the full suite. Deterministic streams let us exercise lost output and synthetic counts
  directly. Codex supplies new readings to the existing desktop context meter through the same messages Antigravity
  uses.

### Review

Independent code review caught the missed temporary model change and missing coverage for closing sessions. Both are
addressed. The full spec review found two cases involving goals during an update or a delayed reply, and a missing
summary of the saved model evidence. Corrected those and the older-session case found in follow-up. Reviewed, then
verified via delta review. Skipped wording review because no in-app text changed.

### Landing

Codex chats now show how full the context is, next to the prompt.

This landed together with four other plans. #7130 also deals with saved chats, and the two needed one fix to its tests,
described there. Since this work was built, main had gained the five plans of the previous round (#7114, #7119, #7120,
#7123 and #7127), the ten plans of the round before that (#7098, #7100, #7101, #7104, #7105, #7106, #7108, #7109, #7111
and #7113), the v0.48.2 release notes, changes to how plans are reviewed, planning text and product council records.
#7120 puts the agent's name in the same strip above the prompt, and there is still room for the meter in an ordinary
window. In a very narrow one the meter is hidden, as this plan intends. An independent reviewer compared the five plans
with each other and with what main had when this round started. Its one finding was that some tests in #7130 used an
outdated format number, which I fixed. I checked my own later fixes against the other plans myself. The conflicts were
in the TODO list, where I removed only this plan's entry, in the written rules for chats, where the previous round had
also added text, and in the product's decision history, where #7122 and #7125 had added entries at the same place. I
kept both sides.

I fixed one problem. When you changed only the effort, the meter disappeared until Codex confirmed the change, and a
reading that arrived in between was dropped. The model stays the same then, so the reading is still right. The meter now
stays. If you change the model, it still disappears until there is a reading for the new one. I added a test for this.

The executor had already had the whole change reviewed against the rules. Because it changes product-wide rules, two
independent reviewers together read all of it again here, and one of them found the problem with the effort. A fresh
reviewer then checked my fix and found nothing to fix.

Two things remain:

- After an update from an older Farhelm, a chat in the middle of a long turn may show no meter until the next turn. The
  code that decides this is more elaborate than it has to be. Two reviewers noted that it could hide the meter for every
  such turn. That would be simpler, but more chats would go without a meter until their next turn. I left it because it
  is correct and tested.
- The guides to working in a session and to Codex don't mention the meter for Codex yet. I left them because guides are
  updated in a separate docs refresh.

Neither has a TODO entry, so they need one if you want them tracked. I also left three older style warnings, described
with the checks below.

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
