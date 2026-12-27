### What this was about

After a configuration import, the host attention list could still offer **Try again** for a failed attempt to turn on
automatic updates. That button belonged to the old configuration.

### Things you should know

Farhelm now clears the old error and retry button if the import succeeded or might have taken effect, even if Settings
closed or automatic updates stayed off. That includes a lost reply or a server error. The import still reports its own
outcome. If the request never went out or the helm refused it before making changes, the original retry remains
available.

Clearing the error doesn't turn updates on, retry the save, cancel pending work or dismiss other host warnings. A later
failed save can still show its own error.

### Open questions and possible follow-ups

None.

### PRs

- [#7036](https://github.com/scode/farhelm/pull/7036/changes) Clear stale Always update failures after an import.

### Checks run, reused and skipped

All 127 transfer, host status and attention tests passed at `97c4b8c7` (`5c735cc8-9d9e-4516-ac3a-f7ff57e6637a`). They
cover the import outcomes above, completion after Settings closed and the rendered retry button. Only comments changed
afterward, so the same run covers the final code.

```sh
python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Import outcomes and Always update retries' --concurrency '4 nextest slots; retries 0' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^(settings::transfer_tests|hosts::status|session_list::attention)::/)'
```

Formatting, GUI lint, test delay, changelog and instruction checks passed. The spec check reported 374 warnings and no
errors. I skipped unrelated suites and live host updates because the change affects only the desktop's handling of
import results.

### Review gate

Opus High caught an outdated comment about what happens after Settings closes. I corrected it. No in-app wording
changed, so I skipped the text review. Both parts of the full spec review were clean at `a171112d`.

### Landing

The old Always update error clears even if Settings closes before the import finishes. A refusal before the import could
make changes still leaves Try again available.

This was the only plan in the round. The independent interaction review found no conflict with the queue and report
updates on main. A later change moved the Linux x86-64 release build to a different runner. It left the desktop and its
tests untouched. The rebase preserved the patch, and both independent reviewers passed the full spec review on the new
base. No landing fixes or follow-ups were needed.

I reused the 127 passing transfer, host status and attention tests at `97c4b8c7` (run
`5c735cc8-9d9e-4516-ac3a-f7ff57e6637a`, command above). Only a comment changed before delivery. The rebase left the
tested code intact. I skipped live updates and the full suite because the change only clears a desktop error and the
focused tests cover the import outcomes and retry button.

Formatting, whitespace, instructions, changelog and test delay checks passed. The spec check reported 374 warnings and
no errors.

```sh
python3 -B scripts/spec-for check
python3 scripts/check-agents-md.py
python3 releasing/check-changelog.py format
python -B scripts/check-test-sleeps.py
git diff --check <base> <tip>
dprint check <changed-Markdown>
rustfmt --edition 2024 --config skip_children=true --check <changed-Rust>
```
