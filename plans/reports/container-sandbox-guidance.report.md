### What this was about

When a container or sandbox couldn't start, Farhelm sometimes suggested something the user couldn't do. One message
pointed to Refresh in a window without that button. Another suggested increasing the size of a disk that can't grow. The
maintainer chose nine small presentation fixes and kept the behavior unchanged.

### Things you should know

- `snapshot-disk-advice-for-existing-host.md` keeps both sizes and explains when to increase the recipe's disk size and
  when to rebuild the snapshot to fit or use a new host.
- `private-or-short-image-names-unguided.md` gives a registry-qualified example and puts the private registry login on
  the container host.
- `container-host-advice-names-missing-refresh.md` points to Settings → Containers from the Podman checks.
- `container-host-reason-cut-off.md` puts the full reason in each affected host's help, including in templates.
- `recipe-delete-shows-no-progress.md` shows “Deleting…” while the request is in flight.
- `rejected-key-message-omits-settings.md` names Settings → Tensorlake when a key is refused. Test keeps its advice
  about the project. Setup still says to retry after the problem is fixed.
- `setup-rerun-shows-internal-snapshot-note.md` explains why setup skips building a new snapshot after requesting a
  sandbox.
- `resume-help-says-already-starting.md` explains what Resume will do. The progress message still appears once startup
  begins.
- `refused-resume-looks-like-diagnostics.md` shows the action and its error on the session card with the same emphasis
  as other failures. The header stays quiet while the card shows it.

### Open questions and possible follow-ups

I recommend stopping here for these nine reports. Existing controls had the information they needed. I found no other
report fully addressed by these edits. The related reports about signing in to a container host and diagnosing a failed
Podman check need separate work to distinguish causes. I left them out because the approved changes cover how to display
the existing reason.

### PRs

- [#7008](https://github.com/scode/farhelm/pull/7008/changes) clarifies container and sandbox setup, deletion and
  Resume.

### Checks run, reused and skipped

The first build stopped before tests ran (exit 143, `a204f58b-aeb1-4c1a-8111-eeb80ca4c7a2`). At `a50412db`, 1,524 tests
passed. One still required the stopped container's tooltip to match the startup message
(`945ffabb-422b-4f42-b410-6120041e4651`). I updated that test to check the two messages separately. At `07966384`, the
single test passed (`eae8250c-446d-4d34-8569-d55614543134`), then all 1,525 selected tests passed
(`b26191f1-ba40-4d66-b384-9160c05bc00e`). All 822 Linux screenshots matched their reference images
(`9609e85b-340c-4eab-b4f7-83b082453265`).

After clarifying when Restart is available, 69 environment UI tests passed at `210b90ef`
(`426107c3-9bf3-4f61-8a7b-2b86d50efa5f`). After the final Podman message change, 83 recipe, build and host checks passed
at `394e391f` (`7f92385f-46fa-4f29-906d-f0996aa835fe`).

```sh
python3 scripts/record-test-run.py --runner nextest --kind development --selection 'container and sandbox guidance' --concurrency '4 nextest slots; retries 0' -- cargo nextest run --locked -p farhelm-gui -p farhelm-helm --lib -E 'test(/^(session_list::environment_tests|session_pane::environment_tests|settings::recipe|launcher::|tensorlake::|environment::podman_probe|provisioning::tensorlake)/)'
python3 scripts/record-test-run.py --runner nextest --kind development --selection 'stopped versus starting help' --concurrency '4 nextest slots; retries 0' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^session_pane::environment_tests::the_cards_words_and_resume_follow_the_host$/)'
python3 scripts/record-test-run.py --kind development --selection 'GPUI app goldens' --concurrency 'one renderer process per CPU' --keep-farhelm-env FARHELM_GOLDENS_DIR -- python3 scripts/check-gui-goldens.py --jobs 16 --update
python3 scripts/record-test-run.py --runner nextest --kind development --selection 'resume actions and notices' --concurrency '4 nextest slots; retries 0' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^(session_pane|session_list)::environment_tests::/)'
python3 scripts/record-test-run.py --runner nextest --kind development --selection 'container host checks before build' --concurrency '4 nextest slots; retries 0' -- cargo nextest run --locked -p farhelm-helm --lib -E 'test(/^environment::(recipes|podman_probe|build)::/)'
```

Formatting, instructions, GUI lint, test delays, TODO and changelog checks passed on the final revision. The spec check
reported 376 warnings and zero errors. Reused the unaffected results from `07966384`, including the screenshots, since
the reference scenes show neither the stopped Resume tooltip nor the failed Podman check. The only other edits were a
matching assertion and a comment. I skipped live provider calls and the wider suite because the changes only affect how
existing information appears.

### Review gate

Opus High caught an additional Refresh message and unclear disk advice. I addressed those and its smaller findings,
including checks for the full host explanation and the busy Delete label. The full spec review covered all three areas.
I corrected a comment and clarified Restart availability, then verified these edits locally. I also applied Gemini 4
Neon High's one suggestion to replace “place claim” with the Podman check the user can run. I verified that wording
against the same rules.
