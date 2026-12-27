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
