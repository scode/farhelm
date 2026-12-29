### What this was about

Someone following Farhelm's instructions to remove it by hand could delete a personal backup on Linux, a file in place
of an Antigravity plugin folder, or whatever took the place of a Mac app after the uninstall preview. The maintainer
chose to qualify the Linux and Mac advice and check the plugin folder locally and on remote hosts.

### Things you should know

On standalone Linux the refusal still tells you to stop Farhelm and delete the program you ran. It lists a nearby
record, lock or previous copy separately. Delete each only if it belongs to this installation and no install or update
is running. An interrupted update can leave a previous copy called `.farhelm.old`. Your own backup can have that name
too.

When a Mac lock failure calls for manual removal, both the installer and uninstaller tell you to check after rebooting
that the named app is the one you meant to remove. Otherwise leave it alone. The installer can refuse before checking
ownership, so it gives the same advice even without a preview. A busy lock still calls for waiting and retrying.

Local and remote uninstall now skip files and symbolic links at the Antigravity plugin folder path, even links to real
folders. Farhelm still leaves the hooks in place.

### Open questions and possible follow-ups

No decision needed. A real folder at that path can still contain unrelated files. Check its contents before deleting it.
The maintainer chose a folder check, which cannot prove who created the contents. Grok's file check stays unchanged.

### PRs

- [#7239](https://github.com/scode/farhelm/pull/7239/changes) Separates the Linux program from other items to check.
- [#7242](https://github.com/scode/farhelm/pull/7242/changes) Checks the Antigravity plugin folder before naming it.
- [#7255](https://github.com/scode/farhelm/pull/7255/changes) Asks you to verify the Mac app after rebooting.

### Checks run, reused and skipped

- Recorded Linux x86_64 nextest runs passed. The first command used an unsupported filter and ran no tests. Both
  corrected Linux uninstall runs passed 64 tests. The final wording passed all 64 again at `4c85de6a`
  (`1ef4f2ca-74e1-4b42-979a-52c867510cb8`).
- All 632 provisioning and hook tests passed at `1d1ed680`. After a readability edit, 51 remote uninstall tests passed
  at `8e47b352`, including the real inspection script against a temporary home. Both installation and uninstall runs
  passed 98 tests, most recently at `c49fdc91`. These selections overlap. Reused these results because later changes
  outside the Linux wording and its tests only affected records and spec wording. The Mac messages were exercised with
  simulated lock failures on Linux. No live Mac install or full workspace run was needed to check the messages.
- Rust formatting, spec checks, instruction links, changelog format, test delays and whitespace passed. Checked the
  added archive entries separately with dprint because older entries fail formatting and must remain unchanged. Other
  changed Markdown passed.
- Clippy completed on all targets in the three affected crates at `0aaab034`, with warnings only in untouched files.
  Strict Clippy stopped on an existing large enum in the direct agent protocol. Changing it is outside this plan.

The recorder ran `cargo nextest run --locked` with these arguments. It rejected `-p farhelm uninstall::` before
assigning a run ID.

- `-p farhelm --bin farhelm -E 'test(uninstall::)'` at `5030ccb6` and `414ac02b`
  (`1e0abf44-cd9e-4ef4-9382-b87aaf4623d6`, `7d2b7a33-2f4a-401a-807e-a5abd3c09935`) and the final revision above.
- `-p farhelm-helm -p farhelm-supervisor --lib -E 'test(provisioning::) | test(agent_kind::persistent_hooks::)'`
  (`6f506c47-a0b9-4be6-aa34-f3c6ae068f82`).
- `-p farhelm-helm --lib -E 'test(uninstall_)'` (`08be88db-7de3-48a7-b667-2d36e8ac3a4c`).
- `-p farhelm -p farhelm-supervisor --bin farhelm --lib -E 'test(uninstall::) | test(installation::)'` at `d3ddbcd5` and
  `c49fdc91` (`af3dd6d4-25f3-4736-a9d5-c7f41a9f1f9d`, `f8b7b849-762e-4602-8bd6-2590bd19cffc`).

### Review gate

Opus reviewed each draft at high effort. I strengthened the backup test and clarified the remote inspection fields.
Three reviewers checked the combined spec at `0aaab034`. I corrected the Mac rule's scope and decision dates locally and
verified the final changes through `4c85de6a`. The user-facing text review led to one correction for single items on
Linux.

### Landing

When uninstall refuses on Linux and tells you to remove Farhelm by hand, it now separates the program itself from nearby
files you should check first. When files can't be locked on a Mac, the installer and uninstaller tell you to check the
app after rebooting before you delete it. Uninstall also no longer names a file or link as Antigravity's plugin folder.

This landed in the same round as save-template-recreated-original, which only changes the template editor. Since the
work began, main had gained ten documentation changes from highest-triage-spec-clarifications and no program changes.
One of them records an accepted risk: a remote uninstall can stop the wrong supervisor if someone redirects its data
folder and starts a second one by hand. This plan uses the same inspection of the remote computer, but its new check
only decides which hook folders to name, so the two don't affect each other.

Three independent reviewers checked the whole change again, because it is about advice on deleting files and because
main's rules had changed since the first review. A fourth compared it with the other plan and everything main had
gained. None of them found anything that had to be fixed. I corrected one outdated comment in the remote uninstall code,
which I checked myself.

The reviewers found two places outside this plan with similar advice:

- If your installed Mac app is too old to update, or the installer can't tell its version, the installer tells you to
  run `farhelm uninstall` first. If that doesn't work, it tells you to reboot and then remove the app by hand, without
  asking you to check first that it's still the app you meant to remove. If something else has taken its place, you
  could delete that instead. Your decision covered the messages shown when files can't be locked, so I left this one
  alone. It would be a small follow-up if you want the same check there.
- The website's page on uninstalling covers the case where `farhelm uninstall` can't run at all on a Mac. It tells you
  to reboot and move the app to the Trash, also without that check. Plans like this one don't edit the website's guides,
  so it's one for the next docs refresh.

**Run at landing.** I ran the first two on both plans together, on a Linux cloud machine because the test worker
couldn't be reached. After that I changed only two comments and one sentence of a rule across the two plans, so the
results still apply. The rest ran on the final version.

- All 7,703 unit tests of the desktop app passed (`25707d0c-f864-4cdd-932a-81fe50463dfa`). Another 28 aren't part of a
  normal run and were left out.
- The full screenshot comparison matched with no pictures changed (`7360cabb-c255-4bd2-aae0-5fe4797c8370`).
- The specification, changelog, instruction and whitespace checks passed, and so did the formatting check of the two
  Rust files I edited. The Markdown formatter complains only about older entries in the archive of triage outcomes,
  which must stay as they are.

```sh
cargo nextest run --locked -p farhelm-gui --lib
python3 scripts/check-gui-goldens.py
python3 -B scripts/spec-for check
python3 releasing/check-changelog.py format
python3 scripts/check-agents-md.py
git diff --check
rustfmt --edition 2024 --check <edited files>
dprint check <changed Markdown files>
```

**Reused.** I didn't rerun the uninstall, installation and remote setup tests, the lint or the test delay check that the
executor reports above. Main gained no program changes since they ran, and this plan's code landed as delivered apart
from that comment.

**Skipped.** I ran nothing on a Mac. The Mac messages are covered by the simulated lock failures in the executor's
report.
