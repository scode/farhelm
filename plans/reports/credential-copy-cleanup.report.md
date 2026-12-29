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

### Landing

After you choose None for a sandbox or container sign-in, the next connection removes it first, so a stalled search for
leftover copies can no longer keep it in place. A failed export no longer leaves credentials behind when you move its
folder, apart from the rare cases you accepted. Credentials go to sandboxes and containers without a temporary file on
the computer running Farhelm.

This landed third of four plans in the round, after ignore-stray-clicks and protect-dictated-speech. Because this
handles credentials, two independent reviewers checked the whole change again. They found nothing to fix and confirmed
that the changed rules match the text you approved. Another reviewer compared everything landing together and found no
conflict. Both this plan and import-waits-for-recipe-delete
([#7217](https://github.com/scode/farhelm/pull/7217/changes)), which landed earlier today, touch the export and import
page in Settings. This plan only changes a code comment there, and the two agree.

I changed nothing. The accepted limits in the executor's report still stand. In particular, Farhelm doesn't remove
upload copies that older versions left on the computer running it, because it can't safely recognize them by name.

**Run at landing, for all four plans together.** The unit tests of the parts these plans touch passed on Linux cloud
machines, because the test worker couldn't be reached. Another 43 aren't part of a normal run, such as benchmarks and
tests that need a real Mac, so these runs left them out. The passing tests were 7,631 for the desktop app
(`53ff14a8-d35e-4a3e-aea8-9b9e2cbdd99d`), 3,524 for the helm and protocol (`96edc649-fa79-4060-a823-bc025ad7268a`) and
3,055 for the supervisor (`f5f38249-b658-4f1b-a387-6910787e4c7d`). The desktop app's tests and the screenshot comparison
below ran before the repair described in the chat-sessions-after-failures notes was final. I didn't repeat them, because
the repair only changes the supervisor. The helm, protocol and supervisor tests ran on the final version. The full Linux
screenshot comparison matched (`51b04930-0710-4587-981c-c7e82c1d2ff3`). The tests for our changes to the GPUI library
passed too, 22 for the library itself (`a1aa4eb1-764e-4beb-8103-6f0cf7ca7ae0`) and 14 for its Linux part
(`5cb85e95-0655-45ef-875d-e7ef344ed751`). A lint of the whole project passed. I turned off three style rules that
earlier landings found main already breaks. The formatting, specification, changelog, instruction, TODO and test delay
checks passed. The Markdown check only complained about old entries in the triage archive, which were like that before.

**Skipped.** End-to-end tests with real hosts, sandboxes and containers. The unit tests cover the changed paths with
stand-ins. I ran nothing on a Mac.

```sh
cargo nextest run --locked -p farhelm-gui --lib
cargo nextest run --locked -p farhelm-helm -p farhelm-helm-client -p farhelm-proto --lib
cargo nextest run --locked -p farhelm-supervisor --lib
python3 scripts/check-gui-goldens.py
cargo test --locked --manifest-path vendor/gpui/Cargo.toml --features test-support \
  --test native_key_metadata --test driver_record --test hitbox_occlusion --test accessibility_press \
  --test interrupted_press --test reduce_motion --test activation_token --test mixed_font_ellipsis \
  --test right_to_left_wrap
cargo test --locked -p gpui_platform_linux --lib -- \
  attachment_clipboard native_key_metadata motion_during_uri_read wayland_click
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
```
