# Reject command edits to agent templates

## What this was about

An agent could turn an older template that named only an agent into a command template by adding a start or resume
command. The same thing could happen if it first added an agent to a folder template. Farhelm now checks what the saved
choices mean before applying any clears. It refuses the switch before asking for approval and leaves the template alone.

## Things you should know

When the settings imply an agent launch and there is no command to lose, Farhelm tells the caller to delete and recreate
the template to add a command. Deletion clears quick launch and number key shortcuts. Farhelm doesn't delete anything
automatically. The usual approvals still apply.

The listing hides command text, so Farhelm still directs the user to edit templates with commands in Templates. A folder
or host alone leaves both options open. Adding an agent type to a command can still declare which agent it runs. Older
command templates with stray agent settings can still be repaired.

## Open questions and possible follow-ups

None.

## PRs

- [#7100](https://github.com/scode/farhelm/pull/7100/changes) Check saved template choices before allowing a command.

## Checks run, reused and skipped

- The recorder ran
  `cargo nextest run --locked -p farhelm-helm -p farhelm --lib --bins -E 'test(template) | test(agent_instructions::)'`
  on x86_64 Linux with four slots and no retries. All 105 selected tests passed without runtime skips at `36998d2c5f6b`
  (`513bd01e-51e5-4cba-827b-e9b59c904445`) and again after the review corrections at `a5b73efd61b7`
  (`a7735a30-6d29-4a82-8f14-35c4adccfb98`). They cover both edit orders, clears, refusal before approval, unchanged
  storage and the advice in the agent instructions.
- `rustfmt --check`, `dprint check`, `git diff --check`, `python3 scripts/check-agents-md.py` and
  `python3 releasing/check-changelog.py format` passed. `python3 -B scripts/spec-for check` reported 370 warnings and no
  errors. The test-delay checker timed out twice on Python 3.14. With the same pinned parsers on Python 3.12,
  `python -B scripts/check-test-sleeps.py` checked 335 delays and found none missing a rationale.
- After editing the wording I reran the same 105 tests at `fd9b2060e147`. All passed with no runtime skips
  (`9544f9fa-e1c7-47c7-a8bf-218de5780b3a`). I repeated the Rust formatting, whitespace, delay and spec checks. The
  Markdown, instruction-file and changelog checks from `a5b73efd61b7` still apply because only Rust strings and the
  matching assertions changed.
- I skipped the full workspace suite and GUI checks because this changes agent edit validation and advice. Template
  application, storage and rendering are unchanged.

## Review outcome

Opus found that a newly created template could get different advice from an older one with identical settings. I aligned
the advice and made the creation test check the specific remedy. Both reviewers found the whole stack consistent with
the spec at `a5b73efd61b7`. The final wording review suggested naming both commands, spelling out the two launch options
and clarifying the shortcut warning. I made those corrections and verified them locally at `fd9b2060e147`. The advice
still depends on Farhelm confirming that neither command is set. The wording changed no behavior or rule coverage.

### Landing

An agent can no longer turn a template that launches an agent into one that runs a command.

This landed together with nine other plans. #7098 also changes what Farhelm tells an agent when it refuses a request,
but in a different place. Since this work was built, main had gained eleven earlier plans (#7087 to #7092, #7094, #7095,
#7097, #7102 and #7103), the v0.48.1 release notes, a change to the plan review page (#7115) and planning text. Only
#7102 involves templates. It rechecks a checkout folder's name when a template sequence changes hosts, and doesn't
affect how agents edit saved templates. An independent reviewer compared all of these and found no conflict in behavior.
The change went onto the new main as delivered. In the TODO list it removes only this plan's entry.

I changed nothing in the PR. The executor had already had the whole change reviewed against the rules. One more
independent reviewer read all of it here, together with the rules for its main behavior, and found nothing to fix.

That reviewer noted two small gaps:

- If a template says it is for an agent but has no other agent choices left, the refusal tells the agent to ask you to
  edit the template in Templates, because its command is hidden. There is no command in that case. The advice still
  works and loses nothing.
- No test checks that a template with a hidden command keeps getting that advice, rather than advice to delete it. The
  code does this correctly now.

I left both because the refusal itself is right in each case and the plan didn't ask for more. Neither has a TODO entry,
so they need one if you want them changed. The only other things I left are three older style warnings, described with
the checks below.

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
