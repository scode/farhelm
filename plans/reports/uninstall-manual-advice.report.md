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
