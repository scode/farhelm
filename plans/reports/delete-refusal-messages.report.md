# Explain what holds up Delete

## What this was about

When Close hid a terminal tab after its shell exited but cleanup failed, Delete could still say the shell might be
running. Farhelm now says the shell exited and it couldn't confirm cleanup finished, when it still has evidence for that
tab. A live shell still takes priority.

## Things you should know

Following the
[council’s confident recommendation](../../product-council/decisions/2026-12-27-frozen-tab-refusals-review.md), Farhelm
distinguishes a helper process that appeared to be running but wouldn't accept connections from the agent or shell it
runs. Naming the helper explains why Farhelm refuses to assume the agent or shell is gone.

Delete still refuses in the same cases and gives the same recovery advice. Close, retries and confirmation requirements
haven't changed. Farhelm keeps no new history. If it loses the exit information, for example after a supervisor restart,
it still says it can't tell whether the shell is running.

## Open questions and possible follow-ups

None.

## PRs

- [#7129](https://github.com/scode/farhelm/pull/7129/changes) Explain why Delete can still fail after a shell exits.

## Checks run, reused and skipped

- The recorder ran
  `cargo nextest run --locked -p farhelm-supervisor --lib -E 'test(session_hosts) | test(host_terminals) | test(a_stopped_earlier_agent_host) | test(hosts::client) | test(a_gone_tab_and_a_frozen_tab)'`
  on x86_64 Linux with four slots and no retries. The tests cover a failed cleanup followed by lost contact with a real
  helper, a competing live tab, lost exit evidence, a different tab answering and the agent and terminal refusal
  messages. All 170 passed initially (`209eeebc-fee9-48ce-8e4f-118cc7df631c`), then all 171 after code review
  (`e053d9eb-1fe7-4d27-a573-61611bcb2e03`) and again after wording review at `9e0b9aacd62d`
  (`b7f7b763-3950-40db-8dd4-77a258d8eaa7`). No runtime skips.
- `rustfmt --check` and `git diff --check` passed. `python3 -B scripts/spec-for check` found no errors. None of its 370
  warnings named the files in the final wording edit.
- I reused passing `dprint check`, `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`
  and `python -B scripts/check-test-sleeps.py` from `7c9b5c3c1cc2`. Only a message and its matching test strings changed
  after that. I skipped the full workspace suite because the change affects supervisor messages and leaves the process
  checks and deletion behavior intact.

## Review outcome

Opus caught a missing connection detail for a tab whose shell had exited. I kept it unless a fresh answer superseded it
and separated the wording test from the consent test. Both spec reviewers found the whole stack clean at `7c9b5c3c1cc2`.
The wording reviewer suggested “helper process” to clarify “helper”. I made that correction and verified it locally at
`9e0b9aacd62d`. No rule coverage changed.

### Landing

When Delete can't go ahead because a closed tab wasn't cleaned up, it now says that the shell has exited, if Farhelm
still knows that, instead of suggesting that it may still run.

This landed together with four other plans. #7130 rewords the messages for chats that can't be reopened, and the two fit
together. Since this work was built, main had gained the five plans of the previous round (#7114, #7119, #7120, #7123
and #7127), the ten plans of the round before that (#7098, #7100, #7101, #7104, #7105, #7106, #7108, #7109, #7111 and
#7113), the v0.48.2 release notes, changes to how plans are reviewed, planning text and product council records. #7098
adds information about session tracking to the same code, which these messages don't use. An independent reviewer
compared the five plans with each other and with what main had when this round started. Its one finding was that some
tests in #7130 used an outdated format number, which I fixed. I checked my own later fixes against the other plans
myself. The only conflict was in the TODO list, where I removed only this plan's entry and kept the others.

I changed nothing in the PR. The executor had already had the whole change reviewed against the rules. One independent
reviewer read all of it again here with the rules most relevant to it and found nothing to fix. As a routine sample of
how well a single reader does, two more reviewers together read it against every rule that applies. They found nothing
to fix either.

This landing adds no follow-ups about the change itself. I also left three older style warnings, described with the
checks below.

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
