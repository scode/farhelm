### What this was about

The maintainer chose to protect chat sessions in two rare failures. Replacing several sessions could delete a chat with
unread output, its attachments and unsent text if the agent's host died during reconnection. After a backup restore, a
script repeating a request to create a session could start a second agent in the same conversation.

### Things you should know

Bulk Replace now leaves the chat alone if the host answered but disappeared during the process check, unless Farhelm
knows it read all the output. You can still use the session's own Replace. A reply about pending input can also reveal
unread output. Farhelm remembers that even if Restart or Delete closed the connection while the reply was on its way.

When the database still shows a pending request, even a damaged record of a later launch is enough to return the
existing session. If Farhelm can't list the records and no other evidence settles the request, it refuses the retry and
keeps the request pending. A failed retry also leaves the session intact in either case. This covers the separate report
of a second agent starting while an earlier one was still running. The app itself doesn't repeat these requests.

### Open questions and possible follow-ups

No decision is needed for these fixes. The plan keeps two accepted limits on bulk Replace. Farhelm can still miss a
conversation if the agent ended unseen while the supervisor was down or its opening reply fell outside the 32 MiB of
output kept during disconnection. In either case, bulk Replace can still delete the chat, its attachments and unsent
text if the session otherwise qualifies.

The retry fix relies on surviving evidence. If a reboot or a confirmed exit removed the later record and nothing else
shows a launch, a retry can still send the prompt again. The old agent is then gone. Without a surviving record, Farhelm
can't distinguish that case from a request that never started. Refusing both would prevent a legitimate retry. The plan
keeps that retry available and adds no permanent launch history.

A separate queued question concerns terminal sessions. An unavailable terminal can count as a successful start after a
folder read error. Ignoring it could start a duplicate, so this plan leaves that decision to triage.

### PRs

- [#7214](https://github.com/scode/farhelm/pull/7214/changes) Keeps chats with potentially unread output during bulk
  Replace.
- [#7223](https://github.com/scode/farhelm/pull/7223/changes) Checks for later launches before retrying or removing a
  session.

### Checks run, reused and skipped

- On Linux x86_64, recorded `cargo nextest run --locked -p farhelm-supervisor --lib -E <selection>` with four slots and
  no retries. All 16 selected reconnect, input and bulk Replace tests passed at `ff3fc464`
  (`d44d57a4-136c-443c-b20a-eead038f1cdb`). All 28 selected retry and regression tests passed at `e93970f3`
  (`4dfb6984-e417-41e8-bc57-503abef90e57`). These runs overlap. Later edits to the tested behavior were comments only.
  No full workspace or GUI run because the changes are confined to supervisor decisions with direct tests.
- Spec structure, instruction links, changelog format, Rust formatting, test delays and whitespace checks passed.
  Repository-wide `dprint check` flagged older archive entries and five unrelated release guides. Checked the new
  entries separately and the rest with those files excluded. Left existing formatting alone to preserve the archive and
  keep the release guides outside this change.
- `cargo clippy --locked -p farhelm-supervisor --all-targets` completed. Treating warnings as errors failed on existing
  large enums in the protocol and supervisor and an existing error assertion in teardown. None is on a changed line.

### Review gate

Opus reviewed each PR at high effort. Its first review caught the case where a reply arrives during a close. The fix and
regression test passed recheck. The second review led to clearer comments and release wording. The whole-stack spec
review covered three shards at `1244776e`. I corrected and verified the retry check order, host recovery wording and
related comments locally at `f54d490f`. No behavior changed. The user-facing text review was clean.

### Landing

Replacing several sessions at once no longer deletes a chat if the program running its agent died while Farhelm was
reconnecting to it, unless Farhelm knows it read all the output. Repeating a create request after a backup restore no
longer starts a second agent in the same chat.

This landed last of four plans in the round, after ignore-stray-clicks, protect-dictated-speech and
credential-copy-cleanup. Three independent reviewers checked the whole change again because it guards against deleting
sessions. Another compared everything landing together and found no conflict.

One of them found a gap, which I closed as part of the landing. The program that runs a chat's agent could answer
Farhelm's reconnect and then die at once, before saying how much output it held. Farhelm noted nothing in that case, so
Replace on several sessions could still delete the chat with its attachments and unsent text. The rule you approved
already covers this case, so its text is unchanged. I added a test for it, which fails without the fix. Two more
independent reviewers then checked the repair and found nothing to fix.

If Farhelm can't connect again, Replace on several sessions keeps refusing that chat, and you can still use the
session's own Replace. A good connection clears the doubt.

The limits in the executor's report still stand. The question about terminal sessions after a folder read error is still
waiting for triage.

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
