### What this was about

The maintainer chose to close three gaps where a sign-in or GitHub token could stay behind. A sandbox or container could
keep offering a login after the user chose None. Moving a folder during a configuration export could leave a hidden copy
containing credentials even though the export failed. Quitting or crashing during an upload could leave a copy on the
computer running Farhelm.

### Things you should know

- On the next connection after None, Farhelm removes the installed file before looking for leftover copies. It removes
  it again afterward in case a late upload put it back. If any step fails, Farhelm warns and retries on reconnect. This
  can't stop an older upload that finishes after both removals. The agreed fix covers the cleanup window.
- If a failed export can't remove its temporary file by name, Farhelm tries to empty it through the open file handle. A
  hidden empty file can remain. Quitting before cleanup finishes, a crash, or a failure to empty the file can leave the
  full copy. The maintainer accepted those limits.
- A network drive can publish an export but report failure. Farhelm preserves the file if it finds it at the destination
  or cannot tell whether it is there. That can leave a full copy. If the folder also moves after a successful rename
  that reported failure, Farhelm can mistake the finished export for an unpublished one and empty it. The maintainer
  accepted this rare case because the two failures look alike.
- Farhelm now sends credentials from memory to sandboxes and containers. Ordinary SSH hosts already use another route.

### Open questions and possible follow-ups

No open decisions. Earlier uploads may have left files that Farhelm cannot safely identify by name, so this change
doesn't remove them. Some network drives may refuse to rename an open file. Keeping it open is what lets Farhelm empty
it after the folder moves. The tests simulate a lost rename reply on a local filesystem and don't establish which
network drives allow the operation.

### PRs

- [#7215](https://github.com/scode/farhelm/pull/7215/changes) removes a withdrawn credential before and after cleanup.
- [#7225](https://github.com/scode/farhelm/pull/7225/changes) empties a failed export after a folder move.
- [#7228](https://github.com/scode/farhelm/pull/7228/changes) uploads credentials from memory.

### Checks run, reused and skipped

Recorded Linux runs of `cargo nextest run --locked --lib` with these selections passed.

- `-p farhelm-helm -E 'test(credential_delivery) | test(codex_none_enters_setup_without_an_endpoint)'` for delivery and
  setup, including timeouts, late uploads and separate removal failures. 101 passed at `690fe4d5` (run
  `e6dda421-2463-4f8c-8307-dc47cfd343a6`).
- `-p farhelm-helm-client -E 'test(transfers::)'` for transfers, including folder moves and uncertain renames. 36 passed
  at `5b2942a4` (run `df02111e-610d-44be-957e-70a31f98a168`).
- `-p farhelm-helm -E 'test(provisioning::backend::tests::) | test(credential_delivery) | test(private_environment_file_install) | test(conditional_settings_install) | test(local_atomic_install)'`
  for provisioning, delivery, local installs and settings. 132 passed at `80d7d6e0` (run
  `b1221aaf-072f-4ab9-87f5-8db5bc16c892`). The upload test checks open files for a fictional credential as the upload
  starts, then verifies the delivered bytes and private permissions. Code review also checked for a copy written and
  closed before that point.

Reused the first two runs for the unchanged removal and export code. The last run covered the uploader after the wording
changes. Rust formatting, Markdown formatting on the selected files, changelog, agent instructions, test sleep, TODO and
spec checks passed. The spec check reported 366 warnings and no errors. Skipped the full workspace and GUI suites
because the affected operations have focused tests and the GUI change is a comment. No real credentials or external
accounts were needed.

### Review outcome

Independent code review passed on each PR after follow-up changes to tests, export cleanup and documentation. The whole
stack was reviewed against the specifications, then corrected locally to describe the export result in a Settings
comment. No behavior or rule changed in that correction. The wording review led to two corrections so that installation
and upload messages call the file a service file on both Linux and macOS.
