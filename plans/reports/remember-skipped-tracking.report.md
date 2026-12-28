### What this was about

Restart could tell someone to submit a prompt and send feedback if that didn't help, even when the host had turned
tracking off. Farhelm now remembers why it skipped tracking at launch. Restart, Restart with… and refusals sent to
agents explain that reason even after you reopen the session.

### Things you should know

The explanation names the agent and the cause. The host may have disabled tracking with `FARHELM_AGENT_HOOKS`, a Claude
command may already have used `--settings`, or the Pi or OMP extension may have been unavailable. Changing the host
setting later doesn't rewrite what happened. A new launch replaces the explanation.

A saved conversation you can resume still takes priority. A command without a resume command still says so. Where
Restart with… lets you enter a conversation ID or file, its help updates without losing what you typed. Older sessions
without evidence keep the usual explanation. Farhelm can't reconstruct the cause from today's settings.

### Open questions and possible follow-ups

One startup cleanup test found a lock still held, as detailed below. The test passed five times alone and the change
leaves directory locking untouched. I left that code alone and recommend investigating shutdown timing if the failure
recurs.

### PRs

- [#7098](https://github.com/scode/farhelm/pull/7098/changes) explains skipped tracking wherever it prevents a restart.

### Checks run, reused and skipped

- On Linux, ran targeted `cargo nextest run --locked --lib` selections across the supervisor, helm, protocol and GUI
  covering launch decisions, recovery, cached listings and restart controls. Two build-only attempts stopped before
  testing, one under load and one on a type mismatch that I fixed. A combined build stopped under memory pressure
  (`4e10d48d-55f5-4e1c-b209-aa8487cdda2a`). Limiting compilation to one job worked.
- At `026d7a1e`, 1,103 of 1,104 passed (`30a3d914-89a5-4601-8683-af6f24a6f117`). A test of startup cleanup after
  deleting a restarting session found its temporary supervisor directory still locked. It passed five times alone (batch
  `f3c9d6a4-7dfd-484a-9fe2-00a2128858fb`). The cause remains unconfirmed.
- After wording changes, all 153 selected tests passed at `d8f7128c`, including the recovery card and Restart with… help
  (`6ccb9641-1592-48fa-a79b-4f1ff6a7849c`). Reused the other passing tests from `026d7a1e` because their code and
  expectations were unchanged. Only release-note wording changed afterward.
- Spec, agent instruction, changelog, Rust and Markdown formatting and test delay checks passed. The spec checker
  reported 370 warnings. The warnings on touched files concern pre-existing text and links. No review finding remains
  open. Skipped unrelated suites and real agent runs. The tests use injected launch policies and real terminal hosts
  without needing a live agent.

### Review gate

Independent code review led to better guidance for legacy sessions and more tests after reopening. The five-part spec
review found missing links to the restart rules and comments that still assumed a late report. I corrected and verified
these locally. The wording review led to naming the unavailable extension and using the Replace with… label
consistently.

### Landing

Restart now explains why Farhelm couldn't track a session's conversation, even after you reopen the session.

This landed together with nine other plans. #7100 also changes what Farhelm tells an agent when it refuses a request,
but in a different place. Since this work was built, main had gained eleven earlier plans (#7087 to #7092, #7094, #7095,
#7097, #7102 and #7103), the v0.48.1 release notes, a change to the plan review page (#7115) and planning text. None of
it changes restarting a session. An independent reviewer compared all of these and found no conflict in behavior. The
only conflict was in the TODO list, where I removed only this plan's entry and kept the others.

I made two small changes:

- I removed a leftover line in the restart code that the Rust linter refused. What Restart does is the same. I checked
  that locally.
- I raised a limit in the check that every delay in a test has a written reason. That check stops if it has to read more
  than 64 MiB of Rust code. Main was 16 KB short of that, and this change is the first to cross it. The limit only
  guards against a runaway read, so it is now 128 MiB. The check takes under two minutes, with a limit of three. Two
  fresh reviewers read both changes and found nothing to fix.

The executor had already had the whole change reviewed against the rules. One more independent reviewer read all of it
here, together with the rules for its main behavior, and found nothing to fix.

Two things remain:

- The same check also refuses any single file over 2 MiB, and the supervisor's main service file (`service/core.rs`) is
  about 3 KB short of that. It was about 20 KB short before this change. A later change that adds a little code there
  will stop the check. I left it because nothing fails yet, and splitting the file is separate work.
- As the executor reported, a startup cleanup test failed once because a temporary directory was still locked. It passed
  in my runs, but the cause is still unknown. The executor left it because this change doesn't touch that locking, and
  suggested looking into it if it fails again.

Neither has a TODO entry, so they need one if you want them handled ahead of time. The only other things I left are
three older style warnings, described with the checks below.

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
