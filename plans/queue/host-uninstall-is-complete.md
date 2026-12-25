# Uninstalling tells the truth and says what stays

Uninstalling Farhelm, from this computer or from a remote host, tells you truthfully what happened and names the data
folders and agent hook files it finds and leaves behind. Uninstalling a host also closes its tunnels and refuses to stop
a Farhelm service that is not the one Farhelm is talking to.

## Goal

- When `farhelm uninstall` refuses before it starts removing, it does not say "Uninstall is incomplete". That sentence
  appears only once removal has begun.
- When uninstall stopped the background service and then failed partway through the removal, the message says the
  service was stopped and that finishing the uninstall or reinstalling Farhelm is the way on. It no longer advises
  opening an app that may be half gone. A refusal before removal still says that opening Farhelm starts the service
  again.
- When uninstall stopped one background service and the next one does not stop, the refusal says that one had already
  stopped.
- The `lsof` commands uninstall prints work when pasted, also for a path with accents or spaces. A path that cannot be
  printed faithfully gets no command.
- The preview and the final message of `farhelm uninstall` name every kept data folder that uninstall knows and that
  exists.
- On Linux, `farhelm uninstall` no longer tells you to rerun an installer that refuses Linux. It says to uninstall a
  host the app set up from that host's menu in the app, and otherwise gives the steps to remove Farhelm by hand.
- Both uninstalls name the hook files Farhelm set up for Grok and Antigravity when those files exist, and say how to
  delete them.
- An agent hook that runs while a Mac installation is being removed or replaced prints no error in the agent's terminal
  and does not fail. Antigravity still gets the empty JSON answer it expects.
- Uninstalling a remote host refuses when the service it would stop runs a different supervisor from the one Farhelm is
  connected to.
- Uninstalling a remote host closes that host's localhost tunnels, as removing it from the list does.

## Outcomes

- `uninstall-refusal-says-incomplete.md` (`fix code`, PR 1). Have the removal say whether it had started, or take the
  version locks before the block whose failure is reported as incomplete, and print the "incomplete" text only once it
  had. Fix together with `failed-uninstall-advises-opening-deleted-app.md`. About 40 lines, tests included.
- `failed-uninstall-advises-opening-deleted-app.md` (`fix code`, PR 1). Keep the "opening Farhelm starts it again" half
  only for errors raised before removal began. After that, say the background service was stopped and that finishing the
  uninstall or reinstalling is the way on. About 25 lines, tests included.
- `uninstall-refusal-hides-stopped-supervisor.md` (`fix code`, PR 1). Apply the existing "had already stopped" sentence
  to errors in the stop loop once one service was stopped, with a test in which the second one ignores the stop. About
  45 lines, tests included. Size gate: more than about 100 lines for this outcome (code, tests and docs, not counting
  `TRIAGE_OUTCOMES.md`, the queue removal or a changelog fragment) is a block.
- `uninstall-lsof-command-escapes-accents.md` (`fix code`, PR 2). Print both commands with the existing shell quoting
  helper, give no command when the path holds control characters, as the stale-lock advice does, and give the test a
  path with an accent. About 45 lines, tests included. Size gate: more than about 100 lines for this outcome (counted
  the same way) is a block.
- `uninstall-omits-retained-data-locations.md` (`fix code`, PR 2). Name each kept data folder that exists, in both the
  plan and the final message, and check it in the uninstall tests. Whether to also mention checkout folders is left as a
  small choice. About 35 lines, tests included.
- `linux-uninstall-advises-refused-installer.md` (`fix code`, PR 2). On Linux, say that a host the app set up is
  uninstalled from that host's menu in the app, and otherwise give the by-hand steps: stop Farhelm, then delete the
  program and its record. Adjust the two tests that require "rerun the installer" and the matching sentence in the
  install guide. About 45 lines, tests included.
- `uninstall-leaves-grok-and-antigravity-hooks.md` (`fix spec+code`, PR 3). Smallest: when the files exist, have both
  uninstall paths name them and say how to delete them. Larger: delete them when they are exactly what Farhelm wrote,
  about 150 lines. The rule states the behavior. About 60 lines, tests included.
- `mac-hook-prints-error-during-uninstall.md` (`fix spec+code`, PR 4). Make the forwarder quiet for agent hooks as well,
  including the empty answer Antigravity expects, with a forwarder test and matching rule text. The alternative was to
  state in the rules that the forwarder may print during an uninstall. About 40 lines, tests included.
- `uninstall-stops-unmatched-supervisor.md` (`fix code`, PR 5). Have the inspection report the unit's main process and
  compare it with the connected supervisor, and refuse on a mismatch. About 50 lines, tests included.
- `uninstall-leaves-host-tunnels-listening.md` (`fix code`, PR 6). Close the host's tunnels in the shared step that
  forgets a host, so Remove and uninstall behave alike. About 45 lines, tests included.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

The maintainer's, on 2026-12-24:

- "Fix them all" for messages that say something untrue or give advice that cannot work: "Each gets the smallest
  correction that makes it true. Most change only words. A few need Farhelm to find out what really happened first."
  This covers the findings of PRs 1 to 4, except the two recorded without asking.
- `uninstall-lsof-command-escapes-accents.md` and `uninstall-refusal-hides-stopped-supervisor.md` were recorded without
  asking, because existing rules already require the behavior. They carry the size gates named above.
- "Fix the 13 where Farhelm would act wrongly or leave you stuck, leave the rest" covers
  `uninstall-stops-unmatched-supervisor.md`.
- "Close them all, and remember which key each sandbox belongs to" covers `uninstall-leaves-host-tunnels-listening.md`.
- Question `custom-grok-folder`: "If Farhelm's service was started with a custom Grok folder, may uninstall leave Grok's
  hook file there without mentioning it?" The maintainer chose "Yes, accept that".

The planner's:

- Uninstall names leftover hook files and does not delete them. That is the smallest variant the outcome offers, and a
  hook file may have been written by another Farhelm on the same account.
- "Removal has begun" means that the first removal step was tried. A first step that fails counts, because the app's
  record already says that it is being removed, and updates stay blocked until the uninstall is finished.
- A service that ended but whose last threads are still exiting counts as stopped. It no longer serves any session, so
  the refusal must say so.
- Checkout folders are not listed. The preview already says that other custom data locations are untouched, and finding
  them would mean reading the app's settings.
- The connected supervisor and the service's process are compared by data folder, which needs no protocol change.
  Different folders always mean different supervisors. Equal folders mean the same one, except for the moment a service
  fails to start on a folder that is taken; the rule names that gap.
- The mismatch is refused, not repaired, and the message points to Remove. The outcome asks for a refusal, and R-HNJRC
  says a clear one is enough for such setups.
- The local uninstall also looks for Grok's file under the `GROK_HOME` of the shell it runs in. A file the supervisor
  put under a different `GROK_HOME` is not found by either uninstall, which the maintainer accepted (above).
- On 2026-12-24 the maintainer approved the new wording of these rules as quoted under "Spec compliance": R-S2GM6,
  R-D9RM5, R-Y1A56, R-790N1.

## Implementation outline

### PR 1: uninstall says what really happened

Code: `crates/farhelm/src/uninstall.rs`. Rules: R-TN1R7, R-JXXEX, R-1782V, R-697Z8, R-0SAFR, R-NNPAG.

- Split `remove_app_locked`. Its first half (taking the held folder, `hold_versions`, opening `Contents/`,
  `mark_removing`) runs before the block whose error prints "Uninstall is incomplete". Its errors leave
  `run_with_inputs` wrapped in the existing `after_stop`. Its second half is the call to `removal::remove_app_held`.
- Errors from `remove_app_held` keep the "Uninstall is incomplete" text. When `held.stopped_supervisor` is set they get
  a different context from `after_stop`: "uninstall had already stopped the desktop app's supervisor; finish the
  uninstall, or reinstall Farhelm and open it to start the supervisor again". Reinstalling alone starts nothing
  (R-QG9WJ).
- The locks keep their order, and `held` is still dropped before the report is written. The Linux removal keeps its
  text.
- The errors for opening `Contents/` and for `mark_removing` lose the "rerun" advice that the "incomplete" text gave
  them. End both with "nothing was removed; fix the problem, then run uninstall again" (R-1782V). If only the final
  flush of `mark_removing` fails, the record can already say that removal is under way. A comment accepts that this
  counts as before removal.
- In `stop_app_supervisors`, wrap every error with `after_stop` once an earlier service was stopped. For `StillExiting`,
  count this service as stopped too.
- Not built: a new error type or a removal state machine.

Tests that fail without the fix, in the same file:

- `a_version_in_use_refuses_naming_it_and_removes_nothing` also captures the output and requires that "incomplete" is
  absent.
- A new test stops a stand-in supervisor, makes the removal fail partway (as
  `an_interrupted_uninstall_records_removing_first_and_a_retry_finishes` does) and checks both texts: "incomplete"
  present, "opening Farhelm" absent.
- A new test uses two stand-ins, the second ignoring the stop signal, and requires the "already stopped" sentence.
- A test makes recording the removal fail and requires "run uninstall again" without "incomplete".

### PR 2: uninstall's commands, folders and Linux advice work

Code: `crates/farhelm/src/uninstall.rs`, `uninstall/locks.rs`, `uninstall/ownership.rs`, `scripts/test-uninstall.py`,
`docs/install_uninstall.md`. Rules: R-697Z8, R-5P1FX, R-S2GM6, R-P7V02, R-PN6JS, R-K6457, R-AGGYF, R-039HR, R-GD5AH,
R-C7RX7.

- `lsof`: one small helper beside `path_text` returns the command built with `farhelm_proto::text::shell_quote`, or
  nothing when the path is not UTF-8 or holds a control character. That is the filter `InstallLock::acquire` already
  uses, and both places share it. `hold_versions` and `RuntimeLocks::acquire_one` use the helper. Without a command the
  sentence still names the path.
- Kept folders: print one "retain data under" line per folder of `runtime_state_dirs` that exists, on both platforms. On
  Linux this only names folders; no runtime lock is taken there (R-AGMA3). Work the list out once, before the locks are
  taken, because taking them can create a folder. The final message names the same folders. When none exists, say that
  no data folder was found.
- Linux advice: `repair_refusal`, the digest mismatch in `verify_payload` and the context in `field_path` say "rerun the
  installer". The last two serve only the Linux record, so their text simply changes. `repair_refusal` is also called
  for the macOS record, directly from `uninstall/app.rs` and through `read_record`; there the advice is right and stays.
  These two functions take the record kind from their caller. Do not decide by the record's file name, which is the same
  on both, or by the build platform, since the tests run both layouts on one machine. The Linux text: "if the Farhelm
  app set this computer up as a host, uninstall it from that host's menu in the app; otherwise stop Farhelm, then delete
  <program> and <record> by hand". Name a record only when it exists.
- The three branches of `InstallLock::acquire`, which runs only on Linux, drop "re-run the installer". For the journal
  branch the way on is the same by-hand removal, with the lock folder added to what is deleted.
- `docs/install_uninstall.md`: the refusals section says what to do on Linux, and the data section says that the output
  names each known data folder that exists.
- Not built: discovery of other data folders, listing of checkout folders, any change to what is removed.

Tests that fail without the fix:

- `a_version_in_use_refuses_naming_it_and_removes_nothing`, and in `locks.rs`
  `runtime_locks_refuse_while_held_and_lock_a_missing_state_dir`, use a folder with an accent and a space and require
  the pasted form. A control character gives no command.
- A preview and completion test with both data folders present and with one missing, on the macOS and the Linux layout.
  `scripts/test-uninstall.py::test_fresh_preview_and_remove` also requires the folder in the final message.
- `missing_flat_record_names_the_installer_repair_path` (cited by R-1DBM1) and `mismatched_flat_digest_refuses` and
  `receipt_paths_require_exact_physical_spelling` in `ownership.rs` require the new advice instead of "rerun the
  installer". The macOS test in `uninstall/app.rs` keeps requiring it. If the first is renamed, its citation in R-1DBM1
  follows in the same PR. The stale-lock tests in `locks.rs` follow the new wording.

### PR 3: uninstall names the agent hooks it leaves

Code: `crates/farhelm-proto/src/lib.rs`; `persistent_hooks.rs`, `grok.rs`, `antigravity.rs` and the map in `mod.rs`, all
under `crates/farhelm-supervisor/src/agent_kind/`; `crates/farhelm/src/uninstall.rs`;
`crates/farhelm-helm/src/provisioning/service.rs` and `plan.rs`; `docs/install_uninstall.md`. Rules: R-S2GM6, R-D9RM5,
R-VH2PB, R-HR0F4, R-4RW2Y, R-48XTJ, R-8F135, R-E9EEE, R-H54G9, R-3ZEX9.

- The helm may not link the supervisor crate (R-8F135), so the standard places move into `farhelm-proto`, as an
  exhaustive method on `AgentKind` beside `offers_persistent_hooks`. It returns the place relative to the home folder
  and whether it is a file or a folder: Grok the file `.grok/hooks/farhelm.json`, Antigravity the folder
  `.gemini/config/plugins/farhelm`, nothing for the others. This is not a wire change. `grok.rs` and `antigravity.rs`
  join that value instead of their own literals. The desktop app's setting text keeps spelling the paths out.
- Both uninstalls go through every kind and build the sentence from that answer and the agent's display name. Neither
  names an agent in shared code (R-48XTJ). The harness map names the new method, and the comment on `planned_files` that
  says the paths are stated only in the vendor modules follows.
- Local: a small public function in `persistent_hooks.rs` returns the places that exist under the home folder, plus
  Grok's file under `GROK_HOME` when that is set; `grok.rs` answers that path. `Inputs` captures `GROK_HOME`, as it does
  the other variables, so tests inject it. The preview names each one, and the final message repeats it and says to
  delete it.
- Remote: `uninstall_plan` adds the standard places under `reach.home` to the end of the paths it asks
  `inspect_uninstall` about. The answer already says whether each exists, so the script does not change. Split these
  answers off the end of `inspection.paths` by their count before the existing code reads the rest by position: a host
  registered with a bare program name has no program answer, and the next one would be taken for it. The hook places
  take no part in the resolution, containment or mount checks, so one that cannot be resolved does not block uninstall.
- The places that exist travel in `UninstallFacts` to the plan, and `steps()` adds a sentence per place to the `kept`
  note: "Hooks Farhelm set up for Grok stay in <path>; delete that file to remove them." The dialog already draws that
  note.
- A hook file that appears or goes between the plan and the confirmation changes the plan, and the user is asked to
  choose uninstall again (R-3ZEX9). That is accepted.
- The notice after a successful remote uninstall stays as it is (R-8E8F5).
- `docs/install_uninstall.md`, the paragraph on what remains: the hook files Farhelm set up for Grok and Antigravity
  stay, the output names the ones it finds, and they are deleted by hand.
- Manifests: `crates/farhelm/src/uninstall` gains `crates/farhelm-supervisor/src/agent_kind` and
  `crates/farhelm-supervisor` under `depends`; it and `crates/farhelm-helm/src/provisioning` gain R-VH2PB under
  `implements_rules`; `crates/farhelm-proto` gains R-S2GM6 under `implements_rules`;
  `crates/farhelm-supervisor/src/agent_kind` gains R-S2GM6 and R-D9RM5 there.
- Not built: deleting the files, checking their contents, finding out the `GROK_HOME` of a running service.
- Leave a short note in `website/docs-notes.d/` for the pages that list what stays.

Tests that fail without the fix: a local preview and completion test with each file present and absent, with and without
`GROK_HOME`; `uninstall_plans_the_removals_and_names_the_kept_data` in `crates/farhelm-helm/src/provisioning.rs` gains a
case with the two places present and keeps the case without them word for word. A test retries the uninstall of an
unconnected host registered with a bare program name, with the lib folder and a hook file present, and requires a plan.

### PR 4: agent hooks stay quiet through the Mac forwarder

Code: `write_forwarder` in `scripts/install.sh`, `crates/farhelm/tests/version_lock_forwarder.rs`,
`crates/farhelm/src/main.rs` (a test), `scripts/test-install-sh.sh`. Rules: R-YMYVG, R-7340V, R-N2MA1, R-V7BFG, R-JGSPR,
R-6XA7Y, R-F9NYV, R-3ZGTQ, R-Z9T8Q, R-EM332, R-48XTJ.

- Recognize `internal hook` and `internal goose-hook` from the first two arguments, the same two commands that
  `hold_own_version` in `crates/farhelm/src/main.rs` treats as hooks.
- Do not redirect the streams for them, as the custom reporter's branch does: a hook that works answers the agent on
  stdout. Instead, send the forwarder's four failure exits through one small function. For a hook it prints nothing, or
  `{}` and a newline when the third and fourth arguments are `--vendor antigravity`, whatever follows, and exits 0. For
  every other command it prints the line it prints today and exits 127.
- The two `read` lines for `running-version` and `installed` can print the shell's own "cannot open" error when the
  record goes after the `-f` test. Put `2>/dev/null` before their input redirection. This is safe for every command,
  because a failed choice is still reported by the forwarder's own line.
- Name the forwarder's Antigravity answer in the harness map in `crates/farhelm-supervisor/src/agent_kind/mod.rs`
  (R-48XTJ): it repeats what `hook::write_response` prints without `--announce`.
- Manifests: `packaging/installer` gains R-F9NYV, R-EM332 and R-Z9T8Q under `implements_rules`, and
  `SHARED/mac-bundle-layout.md` gains `crates/farhelm/src/hook` as a participant, and `SHARED/running-sessions.md` gains
  `harness-antigravity` under `parts`.
- Update the comments in and above the heredoc that call the custom reporter the only exception.
- An installation gets the new forwarder with its next install or update.
- Not covered: the shell's own error if the final `exec` itself fails. That needs a version deleted right after it was
  chosen without a claim, on a volume that cannot lock or for a version from before locks. The rule text promises
  silence only when no version can be chosen or claimed.

Tests that fail without the fix: in `version_lock_forwarder.rs`, with a version held exclusively, a Claude hook through
the forwarder is silent with status 0, an Antigravity hook prints exactly `{}`, and an ordinary command still prints its
line and exits 127. A unit test in `crates/farhelm/src/main.rs`, which an integration test could not replace because it
needs private code, takes the forwarder's text from the installer as `version_lock_forwarder.rs` does. It runs the text
without a Versions folder for every `HookVendor::value_variants()` and requires exactly the bytes `hook::write_response`
writes for that vendor without `--announce`, empty stderr and status 0. `scripts/test-install-sh.sh` covers a hook with
a missing Installed record and one that cannot be opened, and requires empty stderr and status 0.

### PR 5: uninstall stops only the supervisor Farhelm is talking to

Code: `crates/farhelm-helm/src/provisioning/backend.rs`, `macos.rs`, `service.rs`,
`crates/farhelm-helm/src/provisioning.rs` (tests). Rules: R-Y1A56, R-ESM6M, R-G0382, R-3ZEX9, R-RZVT2, R-HNJRC, R-PTQC6,
R-E3TW5.

- Linux: `inspect_uninstall` also reads the unit's `MainPID` and, for a process other than 0, the argument after
  `--state-dir` in `/proc/<pid>/cmdline`. It prints that folder through the script's existing `resolve`, as it does the
  unit file. A process that is gone or cannot be read gives an empty answer, not a failed inspection.
- Mac: read the line after `--state-dir` in the `arguments` block of the `launchctl print` output, and give an empty
  answer when the job has no `pid` line. `inspect_job` itself keeps succeeding for a loaded job without a process or
  without that argument: Update, the stop step and the wait after `bootout` run the same function (R-W7X1E, R-AVG5J,
  R-KZKK4), and an idle job still counts as loaded (R-C8FF5, R-N565P). Only `uninstall_plan` refuses on an empty answer,
  and only for a connected host.
- `UninstallInspection` gets one optional field, the folder of the service's running supervisor. The parser and the test
  fake follow.
- In `uninstall_plan`, for a connected host and after the check that the service is running, compare that folder's
  resolved path with the resolved state folder of the connected supervisor. Refuse when they differ, or when the
  service's process or its folder could not be read or resolved. The text names both folders and points to Remove, for
  example: "the supervisor running under <unit> uses <folder>, but Farhelm is connected to the one using <folder>;
  uninstall would stop the wrong one. To stop using this host without uninstalling, remove it from the list instead". It
  is a plain refusal: R-RZVT2 keeps the Remove button for hosts the list already shows as broken.
- A host that is not connected gets no new check, since a running service already refuses there.
- Not built: a process id in the protocol, stopping the unmatched supervisor, support for units that name no data
  folder.
- Uncertain: the exact layout of `launchctl print` (from knowledge of the tool, no captured sample in the repository). A
  wrong reading would refuse every Mac uninstall, so the PR does not count as finished until the reading was checked
  against real output from a throwaway job on a Mac. `provisioning/tests/macos_real_tests.rs` already runs
  `job_inspection_script` against a real job; extend that test. Without a Mac to check on, keep the Linux half and block
  for the Mac half, since leaving it out narrows the agreed behavior.
- Every unit Farhelm has written names `--state-dir`, those of the old `farhelm helm setup` included. Only a
  hand-written or edited one may not, and it may be refused (R-HNJRC, R-8PRTJ).

Tests that fail without the fix: `uninstall_refuses_hosts_whose_removal_farhelm_does_not_own` gains a connected host
whose service uses another folder and one whose folder is unknown; a parser test covers the new field; a script-level
test covers the Mac `arguments` block, and that a loaded job without `pid` or `arguments` still inspects as active with
its plist path and an empty folder. R-Y1A56's `enforced_by` gains the first and the last. Estimate: about 100 lines,
twice the triage estimate, because it covers Macs.

### PR 6: uninstalling a host closes its tunnels

Code: `crates/farhelm-helm/src/provisioning/service.rs`, `crates/farhelm-helm/src/hosts.rs`,
`crates/farhelm-helm/src/lib.rs`, and a comment in `config_routes.rs`. Rules: R-790N1, R-C5RDQ, R-DRTZS, R-09A25,
R-9WKD8, R-05VEM, R-N6T5H.

- Give `ProvisioningService` a shared handle to the `TunnelManager` that `AppState` uses, the way
  `credential_delivery()` is shared now. The handle must not keep the helm alive at shutdown (R-05VEM).
- `delete_registered_host` is the step both Remove and uninstall go through. As its last action, after the Tailscale
  cleanup, it takes the tunnel gate and calls `close_removed_host_locked`. `forget_host_locked` drops its own copy of
  that block. Remove closes tunnels at the same point today, and no other lock but the provisioning lock is held then.
- `close_removed_host_locked` takes `&AppState`, which the provisioning service does not have. Change its parameters to
  the tunnel manager and the connection manager. It stays callable by a caller that already holds the gate, and
  `containers-leave-nothing-behind` calls it that way: if that plan landed first, adjust its call.
- Do not take the gate in `forget_deleted_host_locked`: a configuration import calls that while holding it. A comment at
  the new gate says that the cache-write lock is dropped by then and cites R-DRTZS.
- Manifest: `crates/farhelm-helm/src/provisioning` gains R-C5RDQ under `implements_rules`, beside PR 3's entry. The
  comments that say which step closes tunnels follow.
- Not built: a second teardown path, or any change to `tunnels.rs`.

Tests that fail without the fix: `a_confirmed_uninstall_runs_in_order_and_forgets_the_host`, or a neighbor built on the
same fixture, opens a tunnel for an ended session on the host and requires that its port no longer accepts connections
after the uninstall. The existing Remove tests keep passing.

## PR stack

| # | Bookmark              | Findings                                                                                                                                   | Rough size | Rule files edited                                                                                         |
| - | --------------------- | ------------------------------------------------------------------------------------------------------------------------------------------ | ---------- | --------------------------------------------------------------------------------------------------------- |
| 1 | `01-truthful-outcome` | `uninstall-refusal-says-incomplete.md`, `failed-uninstall-advises-opening-deleted-app.md`, `uninstall-refusal-hides-stopped-supervisor.md` | 110 lines  | `crates/farhelm/src/uninstall/CONTRACT.md`                                                                |
| 2 | `02-working-advice`   | `uninstall-lsof-command-escapes-accents.md`, `uninstall-omits-retained-data-locations.md`, `linux-uninstall-advises-refused-installer.md`  | 130 lines  | `CONTRACT/install-local.md`, `crates/farhelm/src/uninstall/CONTRACT.md`                                   |
| 3 | `03-name-agent-hooks` | `uninstall-leaves-grok-and-antigravity-hooks.md`                                                                                           | 110 lines  | `CONTRACT/install-local.md`, `CONTRACT/hosts-provisioning.md`, `CONTRACT/agent-integration.md`, manifests |
| 4 | `04-quiet-hooks`      | `mac-hook-prints-error-during-uninstall.md`                                                                                                | 80 lines   | `SHARED/mac-bundle-layout.md`, `SHARED/running-sessions.md`, a manifest                                   |
| 5 | `05-match-supervisor` | `uninstall-stops-unmatched-supervisor.md`                                                                                                  | 100 lines  | `crates/farhelm-helm/src/provisioning/CONTRACT.md`                                                        |
| 6 | `06-close-tunnels`    | `uninstall-leaves-host-tunnels-listening.md`                                                                                               | 60 lines   | `CONTRACT/hosts-connection.md`, `CONTRACT/open-url-and-tunnels.md`, a manifest                            |

## Dependencies

None.

Shared text and code, in either order. Start from what is on main and keep the other plan's words:

- `host-updates-land-safely` edits the manual fallback in `docs/install_uninstall.md` and code near `uninstall_plan`.
- `containers-leave-nothing-behind` adds a container check to `uninstall_plan` and calls `forget_deleted_host_locked`
  and `close_removed_host_locked` while holding the tunnel gate. PR 6 keeps both callable that way and changes the
  parameters of the second.
- `warnings-name-the-loss` has landed. Its warning about unchecked sessions sits in `plan.rs` beside the kept note PR 3
  extends, and PR 3 leaves it as it is.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/host-uninstall-is-complete`: after claiming the plan, find its directory with
`cargo xtask records path plan/host-uninstall-is-complete`, then invoke the `agent-resumeable` skill with that file's
absolute path. If the log exists, read it and carry on from where it stops, checking it against GitHub and the
version-control state first. If it does not exist, this is a fresh start.

### Who does the work

No part of the executing session's own work goes to a weaker model or a lower effort than its own. Never invoke, load or
follow `scode-galaxy-brain` or `scode-model-routing`; if galaxy-brain is already active, this plan is the instruction to
stop it. Sub-agents at the session's own model and effort are fine, and worth considering when independent
investigations or fixes can run in parallel. Agents that could get in each other's way work in separate worktrees or jj
workspaces, and the executing session merges their results and owns the stack and every PR.

These are exempt from that rule because they exist to be independent of the author: the review gate below, the scope
reassessment, and the sub-agents `plans/AGENTS.md`, "Sub-agents this file requires", names (the resume check, the cold
reads, the spec-compliance review and the user-facing text review). A reviewer whose model the harness cannot start
itself is launched through the `scode-harness-shellout` skill.

### Pull requests

Build one linear stack of draft PRs with the `jjstack` skill, based on `main@origin`, or on this plan's own open PRs
when it resumes, never on another plan's PRs. Bookmarks are `plan/host-uninstall-is-complete/<nn>-<short-name>`. Never
mark a PR ready and never merge one. Correct a PR by rewriting it, also when an earlier run built it, never by stacking
a correction on top.

Each fix is executed as `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes", describes. Its
PR carries the agreed change with its tests and any rule text, moves the outcome's entry from `TRIAGE_OUTCOMES.md` to
the end of `TRIAGE_OUTCOMES_ARCHIVE.md` with its final Execution field, and removes the finding's file and its line in
`review_feedback_queue/INDEX.md`.

NOTE: This plan has the maintainer's exception (2026-12-24) to that file's one PR per outcome. Up to about five small
fixes, each about 40 lines or fewer with its tests, share one PR when they change the same code, and the PR's
description lists the findings it settles. A larger fix keeps its own PR, and so does every fix that changes a rule
about security or approvals. A fix and its rule text are never split across PRs. The PR stack above already applies
this; regroup only when the code turns out to call for it, within the same limits, and log why.

Commit messages, PR text, changelog fragments, tests and validation follow root `AGENTS.md`, `.agents/validation.md`,
`.agents/test-evidence.md` and `.agents/test-authoring.md` as they stand when the plan runs. This plan never edits
`plans/`, and it leaves docs pages to `website/AGENTS.md`, "Regular changes do not edit docs pages".

### Review gate

Before a PR counts as finished, a fresh general-purpose agent on `opus` at `high` effort reviews it with a fresh
context. That model and effort are a demand, not a suggestion. Its prompt names the repository root, the commit range,
the file its findings go to, and this charter:

> Review this PR's changes for general correctness (bugs, unhandled cases, broken invariants, behavior that differs from
> the plan's acceptance criteria), for design (whether the change fits the codebase and the goal, and whether a simpler
> shape would do), and for idiomatic code in the languages involved. Apply `.agents/test-authoring.md` to any test it
> adds or changes. Report findings to the named file, most severe first, each with the file, the quoted code, what is
> wrong and the smallest fix. Edit nothing and touch no version-control state.

Settle what it finds before moving on. The spec-compliance review comes after that, when `plans/.agents/executing.md`,
"Executing one plan", steps 8 and 11, calls for it.

### Changing the plan while it runs

Log every consequential choice as it is made, with the label DECISION and the alternatives considered.

Before building something the outline does not describe (a new subsystem, new saved state, a second copy of a mechanism
the repository has, or a generalization nobody planned), have a fresh-context sub-agent at the session's own model and
effort review the departure. Give it the outcomes, the decisions, the outline, the current diff, what changed, why it is
needed and which simpler alternative was ruled out, with this charter:

> Identify where this plan does more than the user needs, and where it duplicates a mechanism the repository already
> has. For each substantial new mechanism, explain which requirement makes it necessary and whether an existing facility
> or narrower supported behavior would suffice. Where the plan builds something that does substantially the same job as
> an existing mechanism, say whether that mechanism could be reused as it stands or generalized to serve both uses, or
> whether keeping them separate is better because sharing would blur two different contracts, and what generalizing
> would cost; never propose generalizing beyond the uses the plan actually has. Weigh the two against each other: a plan
> is not simpler for copying a mechanism, and not better for generalizing one nobody else needs. Propose the smallest
> coherent design that avoids needless duplication. Challenge planner-authored requirements; identify any simplification
> that would change an explicit user requirement or repository constraint, and mark any reuse-versus-duplication choice
> that is a close judgment call rather than clear-cut. Report concrete findings and alternatives, or say no unnecessary
> complexity or duplication was found. Do not manufacture objections, add safeguards to justify an unnecessary
> subsystem, or add abstraction to justify a generalization. Write findings to the supplied private file; change no
> product files or VCS state.

Repeated corrective reviews of one component call for the same reassessment before another repair round.

Line counts are estimates from triage, not limits, except where an outcome's entry states a size gate. Going over a gate
is a block, counted for that outcome alone when fixes share a PR. Drop machinery the outline proposed when the agreed
behavior holds without it.

### When nobody can answer

Nobody watches this run. Never ask the maintainer anything in conversation, not even an optional question or an offer of
more work. A fork within the agreed scope is decided and logged. A wider scope, a weaker guarantee, an agreed behavior
left out, a size gate an outcome's entry sets and the fix exceeds, a finding whose premise no longer holds, or a rule
change that needs the maintainer and is not listed below is a block (`plans/.agents/executing.md`, "Executing one plan",
step 10): finish and push the work that does not depend on the answer first. A review finding or a log entry never
authorizes such a change. Things worth knowing and possible follow-ups go into the report, as statements.

A finding that another change has already fixed is not a block: confirm it on `main`, then settle its outcome with the
bookkeeping alone and say so in the PR.

### Resource watchdog

Right after the resume protocol and before the first delegation, start the watchdog of the `scode-build-goal` skill, as
that skill's "Resource watchdog" section describes, including its verification, its fallback and what to do on an alert.
The script is `scripts/watchdog` beside that skill's `SKILL.md`, with symlinks resolved. The status file is
`farhelm-plan-host-uninstall-is-complete-watchdog.json` in the parent directory of the executing checkout, never in the
record. Watch the checkout, the home directory, `/tmp`, the status file's directory, the session's scratch directory,
and any build directory on another filesystem, every 60 seconds, at the script's default alert levels. Run its `check`
before every new workload. Record the handles in the log, and stop the watchdog when the plan closes.

### Done

Every PR in the stack exists as a draft and has passed its review gate, every outcome listed above is settled in one of
them, and the latest `## Decisions` entry, if there is one, is satisfied. Delivering the report is the executor's
closing step, not part of the goal.

## Spec compliance

The review at execution (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11) checks the work against
these lists, and `.agents/spec-compliance-review.md`, "Repeating a review", decides when it runs again. A rule change
that is not listed here and needs the maintainer is a block.

### Must honor

- R-JXXEX: a partial failure is nonzero, separates done from remaining work and explains the retry.
- R-1782V, R-V27QE: failures name paths and errors and ask to fix and retry; a late macOS failure says what is left
  holds no data.
- R-K70VX, R-WHK6T, R-G5RC2: the retry command goes last, and a retry continues.
- R-QZ6WA, R-YFVCG, R-82WNQ, R-D93D2: the record says `removing`, flushed, before anything is removed, and what that
  means to the installer and updater.
- R-VB57Y, R-CT0VR, R-VNP95, R-4MCFN, R-ZV7F9, R-EXSAF, R-EJ6ZB, R-J1PGA: locks after the confirmation, the preview
  flushed first, the report buffered, and removal only through the held folder in its order.
- R-NNPAG, R-PNM5T, R-4K52Y, R-A1T96, R-NJQCK, R-VXAVN, R-5CNBG: the stop is orderly, never a kill, and only of the
  app's own supervisor.
- R-QG9WJ: only opening the app starts its supervisor.
- R-0SAFR, R-T36TS: never report a result that did not happen; every stopped state has a way on.
- R-PN6JS, R-2MJM0, R-K6457, R-BEPD8, R-B3FPQ: refusals name the check, path and result; ownership comes first.
- R-FTED3, R-P7V02: `--dry-run` changes nothing, and kept data is shown.
- R-YRHPX, R-E9EEE, R-H54G9, R-7YS6V: no purge, agents' own files untouched, the local uninstall keeps its scope.
- R-6G602, R-AGMA3, R-FTFT2: on Linux no process checks and no service changes.
- R-CR8RW, R-TKN0C: uninstall ends no terminal, and its preview keeps saying so.
- R-1DBM1, R-AGGYF: Linux ownership evidence and lock shape stay as they are.
- R-039HR, R-EF0DR, R-0GZCQ, R-4MRGE: a path that cannot be printed faithfully is never respelled into another one, and
  refusals are actionable.
- R-GD5AH, R-C7RX7, R-8VVRD: `docs/install_uninstall.md` changes with the behavior.
- R-HR0F4, R-4RW2Y, R-EDK1T, R-KPPX6, R-AHMF8: whose the hook files are, where they live and who writes them.
- R-48XTJ, R-8F135: exhaustive decisions per agent, listed in the harness map; the helm does not link the supervisor.
- R-3ZEX9, R-PTQC6, R-SX9JE, R-GR876: one planning path run twice, frozen paths, the numbered plan.
- R-SJSYW, R-K8PV2, R-G0382, R-ESM6M, R-CKS3J, R-8QYT7, R-VJ59Q: remote uninstall's existing refusals.
- R-C8FF5, R-8TA7N, R-P5MAK, R-7AFVB, R-HGJ51: offline and repeated uninstalls still finish, and an offline retry warns
  about unchecked sessions.
- R-W7X1E, R-AVG5J, R-KZKK4, R-69HF6, R-VFTYR, R-N565P, R-GP8GQ, R-6CS4N: the order of removal, and the Mac job
  inspection that Update and the stop step share with PR 5; an idle job can still be started, updated and retried.
- R-PRQAD: the plist's `--state-dir` argument, which PR 5 reads back.
- R-8E8F5, R-RZVT2, R-X4H7J, R-GW9SV, R-KA1G1, R-JB59X, R-XFTKT: the notice, where refusals point, and the host's menu.
- R-HNJRC, R-8PRTJ, R-E9WDY, R-88BF2: which setups may simply be refused, and which old units are removed.
- R-E3TW5, R-JSKTR, R-M57EV, R-2JS9V, R-KKKEH, R-83Q3Z, R-ETZKV, R-YWXCQ, R-F8F56, R-GKP1N, R-TXR86: how inspection
  reads each platform, compares paths and reports.
- R-MAH6H: the `stop-terminal-hosts` command and its exit status stay.
- R-S2AWK, R-AZJV7, R-7NVTN, R-MXNY1: one supervisor per user, process numbers used only briefly, no new sweep or lock,
  no new identity check on a confirmed operation.
- R-07RYQ: host text is drawn as host text.
- R-JGSPR, R-5AK0E, R-DA984, R-ZD671, R-9GJ9F, R-KGEXY, R-A2BX8, R-P6AC4, R-4XC14, R-DZ94T: the forwarder stays in place
  and forwards every older invocation and stored hook command the same way.
- R-5B3DS, R-MHC7G, R-08269, R-XK559, R-4JG3T, R-ESFX7: how the forwarder chooses and claims a version, inside the hook
  timeouts.
- R-6XA7Y, R-Z9T8Q, R-EM332, R-F9NYV, R-3ZGTQ, R-6GZAH: hooks and the custom reporter fail silently, Antigravity's hook
  always answers `{}` and a newline, and a lone `--help` to the reporter still prints.
- R-KR3ZZ, R-79F3Y, R-DZRB6, R-AKDGJ: the installer's layout, its record and what running sessions hold.
- R-09A25, R-RKE1Q, R-R1GH5, R-74XK6, R-GNCXH, R-9WKD8, R-KJ5VF: what forgetting a host does, alike in Remove and
  uninstall.
- R-DRTZS, R-N6T5H, R-05VEM, R-YMWAA, R-Z0J91: the lock order, the tunnel gate and the other ways tunnels close.
- R-BHMV9, R-GHG95: no wire change.

### Must change

1. R-TN1R7, `crates/farhelm/src/uninstall/CONTRACT.md`, PR 1. Follows from the outcome.

   Current summary: "A refusal after the supervisor stop says the supervisor was stopped and that opening Farhelm starts
   it again." The detail is empty.

   Proposed summary: "A refusal after a supervisor stop says it was stopped and that opening Farhelm starts it again;
   once removal has begun, the failure says that finishing the uninstall or reinstalling is the way on instead."

   Proposed detail: "This includes a refusal because a second supervisor did not stop. Removal has begun once its first
   step was tried; only then does the report call the uninstall incomplete. Opening Farhelm is not offered then, since
   the app may be partly gone."

   `enforced_by` gains PR 1's new tests about the stop.

2. R-697Z8, `CONTRACT/install-local.md`, PR 2. Follows from the outcome: "give no command when the path holds control
   characters".

   Current summary: "A version in use refuses uninstall with nothing removed, naming the version and an `lsof` command;
   a held lock is reported as such, not as proof of what runs."

   Current detail: "A version in use refuses with nothing removed, naming the version and an `lsof` command on its
   program that shows what holds it. A held lock is reported as such, not as proof of what is running.

   Why: a lock says only that something holds it, not what, and it need not be Farhelm."

   Proposed summary: "A version in use refuses uninstall with nothing removed, naming the version and an `lsof` command
   (only the path when it cannot be quoted safely); a held lock is reported as such, not as proof of what runs."

   Proposed detail: "A version in use refuses with nothing removed, naming the version and an `lsof` command on its
   program that shows what holds it. The command works when pasted. A path that is not UTF-8 or holds a control
   character is named without a command. A held lock is reported as such, not as proof of what is running.

   Why: a lock says only that something holds it, not what, and it need not be Farhelm."

3. R-5P1FX, `crates/farhelm/src/uninstall/CONTRACT.md`, PR 2. Follows from the same outcome.

   Current summary: "Only after the stop does uninstall take the supervisor locks; a holder then is reported as usually
   a supervisor it did not stop, with an `lsof` command."

   Current detail: "The `lsof` command shows which process holds the lock."

   Proposed summary: "Only after the stop does uninstall take the supervisor locks; a holder then is reported as usually
   a supervisor it did not stop, with an `lsof` command (or only the path: R-697Z8)."

   Proposed detail: "The `lsof` command shows which process holds the lock. R-697Z8 says when only the path is given."

4. R-S2GM6, `CONTRACT/install-local.md`, PR 2 for the data folders. Follows from the outcome: "Name each kept data
   folder that exists, in both the plan and the final message". It narrows what completion names to the folders
   uninstall knows; the outcome leaves checkout folders as a small choice.

   Current summary: "Uninstall retains persistent user data (list in detail), names the retained locations on
   completion, and never presents itself as erasing all traces."

   Current detail: "Persistent user data is retained, including session history, attachments, credentials, the host
   registry, preferences, logs, cached payloads, repository caches, and prepared checkouts inside the configured
   checkout roots. Completion names the retained data locations; retaining data must not be presented as erasing all
   traces of Farhelm."

   Proposed summary after PR 2: "Uninstall retains persistent user data (list in detail), names the retained data
   folders it knows on completion, and never presents itself as erasing all traces."

   Proposed detail after PR 2: "Persistent user data is retained, including session history, attachments, credentials,
   the host registry, preferences, logs, cached payloads, repository caches, and prepared checkouts inside the
   configured checkout roots. Retaining data must not be presented as erasing all traces of Farhelm.

   The preview and completion name the data folders uninstall knows, the one the shell selects and the default one, that
   exist when it makes its plan. When neither exists, it says so. Checkout folders are not named, and the preview says
   that other custom locations are untouched."

   `enforced_by` gains PR 2's new test.

5. R-S2GM6, `CONTRACT/install-local.md`, PR 3 for the hook files. Settled by the outcome: "when the files exist, have
   both uninstall paths name them and say how to delete them" and "The rule states the behavior." The maintainer
   accepted the gap on 2026-12-24 (question `custom-grok-folder`).

   Current text: what item 4 leaves.

   Proposed summary after PR 3: "Uninstall retains persistent user data and the hook files Farhelm set up for Grok and
   Antigravity (list in detail), names the retained data folders it knows and the hook files it finds on completion (gap
   in detail), and never presents itself as erasing all traces."

   Proposed detail after PR 3: "Persistent user data is retained, including session history, attachments, credentials,
   the host registry, preferences, logs, cached payloads, repository caches, and prepared checkouts inside the
   configured checkout roots. Retaining data must not be presented as erasing all traces of Farhelm.

   The preview and completion name the data folders uninstall knows, the one the shell selects and the default one, that
   exist when it makes its plan. When neither exists, it says so. Checkout folders are not named, and the preview says
   that other custom locations are untouched.

   The hook files Farhelm set up for Grok and Antigravity (R-HR0F4) also stay. When uninstall finds them, the preview
   and completion name them and say how to delete them. It looks in their standard places and, for Grok, under the
   `GROK_HOME` of the shell it runs in.

   Accepted gap: a Grok hook file that the supervisor set up under a different `GROK_HOME` is not found or named."

   `enforced_by` gains PR 3's new test. `spec-lore/HISTORY.md` records the decision for R-S2GM6 and R-D9RM5 to name the
   files rather than delete them, and the answer to the question.

6. R-D9RM5, `CONTRACT/hosts-provisioning.md`, PR 3. Settled by the same outcome; the maintainer's same answer covers the
   accepted gap.

   Current summary: "Uninstall shows its plan, naming each path, before touching the host, and changes nothing until
   confirmed; the data directory stays (plan contents in detail)."

   Current detail: "The helm plans the removal over SSH. The plan: the supervisor's user service and its unit file or
   launchd plist go; any terminal hosts and agent hosts are ended; Farhelm's private lib directory with the binary is
   removed, together with any tmux binary an earlier release left there. Each file or directory is named by its path on
   the host, hosts without their socket paths. The host's Farhelm data directory stays, named by its path, with a note
   that deleting it by hand removes the data too."

   Proposed summary: "Uninstall shows its plan, naming each path, before touching the host, and changes nothing until
   confirmed; the data directory and the hook files Farhelm set up for agents stay (plan contents in detail)."

   Proposed detail: "The helm plans the removal over SSH. The plan: the supervisor's user service and its unit file or
   launchd plist go; any terminal hosts and agent hosts are ended; Farhelm's private lib directory with the binary is
   removed, together with any tmux binary an earlier release left there. Each file or directory is named by its path on
   the host, hosts without their socket paths. The host's Farhelm data directory stays, named by its path, with a note
   that deleting it by hand removes the data too. The hook files Farhelm set up for Grok and Antigravity (R-HR0F4) stay
   too; when they exist in their standard places, the plan names them and says how to delete them.

   Accepted gap: a Grok hook file under a custom `GROK_HOME` is not found or named."

7. R-VH2PB, `CONTRACT/agent-integration.md`, PR 3. Follows from the same outcome.

   Current summary: "Installed hooks persist and run outside Farhelm, only answering the agent; turning setup off leaves
   them and names the path; both agents launch without them."

   Current detail: "The hook change persists on the machine, and the hooks run in sessions outside Farhelm too, where
   they only answer the agent. Turning setup off leaves the files in place, and the setting names the path to remove."

   Proposed summary: "Installed hooks persist and run outside Farhelm, only answering the agent; turning setup off
   leaves them and names the path, and uninstalling leaves them too (detail); both agents launch without them."

   Proposed detail: "The hook change persists on the machine, and the hooks run in sessions outside Farhelm too, where
   they only answer the agent. Turning setup off leaves the files in place, and the setting names the path to remove.
   Uninstalling Farhelm leaves them too (R-S2GM6, R-D9RM5). The program they name is then gone, so they answer nothing
   until the user deletes them or a Farhelm installed later provides that program or sets them up again (R-KPPX6)."

8. R-YMYVG, `SHARED/mac-bundle-layout.md`, PR 4. Follows from the outcome: "Make the forwarder quiet for agent hooks as
   well, including the empty answer Antigravity expects, with a forwarder test and matching rule text."

   Current summary: "The forwarder execs `Contents/Versions/<version>/farhelm` with the caller's arguments and
   environment unchanged (shell additions in detail) and, for every invocation but a custom agent's conversation
   reporter, its standard streams unchanged; that reporter stays silent and exits 0 even when the forwarder fails."

   Current detail: "The forwarder `exec`s `Contents/Versions/<version>/farhelm` with the arguments and the caller's
   environment variables as they are (the shell itself may add `PWD`, `SHLVL` and `_`, and a claimed start adds
   `FARHELM_VERSION_LOCK_FD`), and for every invocation other than a custom agent's conversation reporter it passes the
   standard streams through as they are.

   Exception: for `custom-agent report-conversation`, unless the only further argument is `--help` or `-h`, the
   forwarder sends its output to /dev/null before choosing a version and exits 0 even when it fails itself (R-V7BFG's
   exception).

   Why: the custom agent contract promises that the reporter stays silent and exits successfully (R-6GZAH), and a
   forwarder failure would otherwise print into the agent's terminal and fail the agent's script."

   Proposed summary: "The forwarder execs `Contents/Versions/<version>/farhelm` with the caller's arguments and
   environment unchanged (shell additions in detail) and, for every invocation but a custom agent's conversation
   reporter, its standard streams unchanged; that reporter stays silent and exits 0 even when the forwarder fails, and
   when the forwarder cannot choose or claim a version for an agent hook, it exits 0 without an error (Antigravity's
   hook answers `{}`)."

   Proposed detail: "The forwarder `exec`s `Contents/Versions/<version>/farhelm` with the arguments and the caller's
   environment variables as they are (the shell itself may add `PWD`, `SHLVL` and `_`, and a claimed start adds
   `FARHELM_VERSION_LOCK_FD`), and for every invocation other than a custom agent's conversation reporter it passes the
   standard streams through as they are.

   Exception: for `custom-agent report-conversation`, unless the only further argument is `--help` or `-h`, the
   forwarder sends its output to /dev/null before choosing a version and exits 0 even when it fails itself (R-V7BFG's
   exception).

   Exception: for an agent hook (`internal hook` and `internal goose-hook`), when the forwarder cannot choose or claim a
   version, it prints no error and exits 0. For `internal hook --vendor antigravity` it then prints `{}` and a newline,
   the answer that agent expects from every hook. A hook that starts keeps its standard streams.

   Why: the custom agent contract promises that the reporter stays silent and exits successfully (R-6GZAH), hooks
   promise the same (R-Z9T8Q, R-6XA7Y), and a forwarder failure would otherwise print into the agent's terminal and fail
   the agent's script or hook."

   `enforced_by` gains the two new forwarder tests.

9. R-7340V, `SHARED/mac-bundle-layout.md`, PR 4. Follows from the same outcome.

   Current summary: "Claim status 2 or 69 starts the version unlocked; any other status (75) retries the choice up to
   three times, then prints one line and exits 127."

   Current detail: "Status 2 (a `farhelm` from before version locks rejecting the unknown command) and 69 (the
   filesystem cannot lock) start the version without a lock, with descriptor 8 closed and no variable. Anything else
   (75: the version is gone or still exclusively held) closes descriptor 8 and chooses again, up to three times, then
   prints one line and exits 127."

   Proposed summary: "Claim status 2 or 69 starts the version unlocked; any other status (75) retries the choice up to
   three times, then prints one line and exits 127 (a custom reporter or agent hook exits 0 without an error: R-YMYVG)."

   Proposed detail: "Status 2 (a `farhelm` from before version locks rejecting the unknown command) and 69 (the
   filesystem cannot lock) start the version without a lock, with descriptor 8 closed and no variable. Anything else
   (75: the version is gone or still exclusively held) closes descriptor 8 and chooses again, up to three times, then
   prints one line and exits 127, except for a custom agent's conversation reporter and agent hooks (R-YMYVG)."

10. R-N2MA1, `SHARED/mac-bundle-layout.md`, PR 4. Follows from the same outcome.

Current detail, first paragraph: "The forwarder reads Installed again, within the same three tries, and prints one line
and exits non-zero only when the version it read last is still missing."

Proposed detail, first paragraph: "The forwarder reads Installed again, within the same three tries, and fails (one line
and a non-zero exit, except as R-YMYVG says) only when the version it read last is still missing."

The summary and the rest stay: "A missing Installed version counts as a failed choice: the forwarder re-reads Installed
within the same three tries and fails only if the last-read version is still missing."

11. R-V7BFG, `SHARED/running-sessions.md`, PR 4. Follows from the same outcome.

Current summary: "Any wrapper between a session and its target binary `exec`s the binary directly with arguments,
environment (apart from R-YMYVG), standard streams, and exit status unchanged (silent on success; custom conversation
reporters stay silent and exit 0 even on launcher failure; detail)."

Current exception paragraph: "Exception: a custom agent's conversation reporter promises to stay silent and exit
successfully even when it cannot write a report (R-6GZAH), and a launcher in front of it keeps that promise for its own
failures too. The Mac forwarder (R-YMYVG) discards the reporter's output and exits 0 even when the forwarder itself
fails before reaching the binary."

Proposed summary: "Any wrapper between a session and its target binary `exec`s the binary directly with arguments,
environment (apart from R-YMYVG), standard streams, and exit status unchanged (silent on success; custom conversation
reporters stay silent and exit 0 even on launcher failure, and an agent hook for which the launcher cannot choose or
claim a version shows no error and exits 0; detail)."

Proposed exception paragraph: "Exception: a custom agent's conversation reporter promises to stay silent and exit
successfully even when it cannot write a report (R-6GZAH), and a launcher in front of it keeps that promise for its own
failures too. The Mac forwarder (R-YMYVG) discards the reporter's output and exits 0 even when the forwarder itself
fails before reaching the binary. Agent hooks promise the same (R-EM332, R-Z9T8Q): when the forwarder cannot choose or
claim a version, it shows no error and exits 0, and gives Antigravity the empty answer it expects (R-F9NYV)."

The other paragraphs stay. `spec-lore/HISTORY.md` records that the 2026-12-08 exception for R-V7BFG and R-YMYVG now
covers agent hooks (R-7340V and R-N2MA1 follow), with this outcome as the source. `enforced_by` gains the new forwarder
tests.

12. R-Y1A56, `crates/farhelm-helm/src/provisioning/CONTRACT.md`, PR 5. It guards a destructive action and becomes
    stricter. Settled by the outcome: "compare it with the connected supervisor, and refuse on a mismatch."

    Current summary: "A connected host needs its supervisor service running (the Linux unit or the Mac's loaded job); a
    supervisor started some other way is refused."

    Current detail: "A connected supervisor whose service is absent was started some other way, and removing its lib
    directory would leave it running from deleted files."

    Proposed summary: "A connected host needs its supervisor service running (the Linux unit or the Mac's loaded job) on
    the state directory of the supervisor the helm is connected to; any other case, an unreadable process or directory
    included, is refused (narrow accepted gap in detail)."

    Proposed detail: "A connected supervisor whose service is absent was started some other way, and removing its lib
    directory would leave it running from deleted files. If the service runs on another state directory, it is a
    different supervisor: uninstall would stop that one and end sessions it never checked. The service's directory is
    the one its main process (on a Mac, the loaded job) was started with, and the two are compared as the host resolves
    them, with the home normalization of R-F8F56. A service with no running process, or whose directory cannot be read
    or resolved, is refused.

    Accepted gap: a service that is just failing to start on the directory a hand-started supervisor already holds can
    match for a moment."

    `enforced_by` becomes
    `test:crates/farhelm-helm/src/provisioning.rs::uninstall_refuses_hosts_whose_removal_farhelm_does_not_own`, the new
    script-level Mac test, and `review`. `spec-lore/crates/farhelm-helm/src/provisioning/HISTORY.md` records the
    decision. The gap exists today and gets smaller; the outcome's Decision leaves "very narrow moments" as they are.

13. R-790N1, `CONTRACT/hosts-connection.md`, PR 6. Follows from the outcome.

Current summary: "The final step of a successful Uninstall forgets the host under the same rules as Remove."

Current detail: "The rules are R-09A25, R-RKE1Q and R-R1GH5."

Proposed detail: "The rules are R-09A25, R-RKE1Q and R-R1GH5. Like Remove, it closes the host's localhost tunnels
(R-C5RDQ)." The summary stays. If the tunnel check is a new test, `enforced_by` gains it.

14. R-C5RDQ, `CONTRACT/open-url-and-tunnels.md`, PR 6. Follows from the outcome; Remove already behaves this way.

    Current summary: "A tunnel lives only in helm memory until the session is deleted, Farhelm quits or the user closes
    it; agent stop and restart keep it, and reopening the same session and target reuses it."

    Proposed summary: "A tunnel lives only in helm memory until the session is deleted, its host is removed or
    uninstalled, Farhelm quits or the user closes it; agent stop and restart keep it, and reopening the same session and
    target reuses it." The detail stays empty. `enforced_by` gains the test that opens a tunnel before the uninstall,
    and `test:crates/farhelm-helm/src/tunnels.rs::identical_suffixes_keep_tunnel_reuse_lists_and_cleanup_entry_scoped`,
    which already covers Remove. `spec-lore/HISTORY.md` records the decision for R-790N1 and R-C5RDQ.

### Concerns

- R-3BX7G (supervisor wire): no. PR 3 adds a method to a shared type, no message or field.
- R-6D400 (terminal and agent host wire): no.
- R-RDJKN (release site and web): no. The forwarder is part of `scripts/install.sh`, which is published as before.
- R-ZM4W8 (persisted state): no. No stored format or default changes.
- R-QMPWJ (running sessions): yes. PR 4 changes what an older session's hook sees through the forwarder: less output on
  failure and nothing new to accept. `SHARED/running-sessions.md` is edited.
- R-C5698 (installer and updater layout): yes. PR 4 changes the forwarder the installer writes; its place, name and
  handling of successful starts stay. PRs 1 to 3 change what uninstall prints, not what it removes.
- Does an older or newer component see something different? Only through the forwarder: a newer forwarder in front of an
  older version behaves the same on success.
- Does something change about what survives a restart, or what a running session needs? No.
- Does the installer's or updater's layout, the Mac bundle or the release site change? Only the forwarder's text.
- Does the command line agents are taught, or what an agent sees in its terminal, change? Yes, in PR 4: an agent no
  longer sees the forwarder's error for a hook (R-EM332).
- Is there a new outbound connection, credential flow, trust decision or destructive action? No. PR 5 makes an existing
  destructive action refuse more. PR 6 closes listeners earlier.
- Is there a branch per agent or provider outside the allowed places? Yes, in PR 4: the outcome asks the shell forwarder
  for Antigravity's answer, and it cannot call the Rust code. The harness map lists it, and a test over every hook
  vendor compares it with the exhaustive match. PR 3 adds an exhaustive method on `AgentKind`.

### Approved sentences in full

The entries above give these as edits. Once the named PR is in, the sentence reads as here, which is what the maintainer
approved. Where another plan has changed the same sentence on `main` first, keep its change and make only this plan's.

## Release note

No release note needed.

## Decisions

### 2026-12-25: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-25 (claim 3f9b83).
>
> ### What is done
>
> This plan is about uninstalling Farhelm, from the computer you sit at or from a remote host. Ten review findings
> described cases where the uninstall said something untrue, gave advice that can't work, left something behind without
> saying so, or stopped the wrong background service. On 2026-12-24 you decided to fix them, and you approved the new
> rule texts. (Two of the ten were recorded without asking you, because existing rules already require the behavior.)
>
> All of it is built, in six draft pull requests: [#6384](https://github.com/scode/farhelm/pull/6384/changes),
> [#6386](https://github.com/scode/farhelm/pull/6386/changes),
> [#6387](https://github.com/scode/farhelm/pull/6387/changes),
> [#6388](https://github.com/scode/farhelm/pull/6388/changes),
> [#6389](https://github.com/scode/farhelm/pull/6389/changes) and
> [#6390](https://github.com/scode/farhelm/pull/6390/changes). The tests pass, and the code reviews and the
> spec-compliance review are finished. Two things are missing that can't be done on the machine this plan ran on.
>
> ### First: one reading of macOS output was never checked on a Mac
>
> Uninstalling a host stops the Farhelm service on it. If the same account also runs a second Farhelm, started by hand,
> the app can be connected to that one, and uninstall would stop the other. It now compares the data folders of the two
> and refuses when they differ, or when it can't find out.
>
> On a Mac it finds the folder in the output of `launchctl print`. Apple doesn't document the layout of that output, and
> I wrote the reading from knowledge of the tool. If it is wrong, **every uninstall of a remote Mac is refused**, with
> the message that Farhelm can't tell which data folder the service is running on. Nothing would be damaged, and Remove
> would still take the host off the list. The plan says that this part isn't finished before it was tried on a real Mac.
> The on-demand macOS test run doesn't cover it, because it never starts a background service.
>
> 1. **Run the check on a Mac.** It is one small script, `check-mac-job.sh`, in this plan's record
>    (`plan/host-uninstall-is-complete`, among the notes). It needs no Farhelm on that Mac and doesn't touch one that is
>    there: it starts a background job that only sleeps, reads its folder with the code of the pull request, removes the
>    job again and prints PASS or FAIL. To get it, run `cargo xtask records path plan/host-uninstall-is-complete` in a
>    Farhelm checkout set up for the plan records; that prints the record's folder. Copy `notes/check-mac-job.sh` from
>    there to the Mac and run `sh check-mac-job.sh`. On PASS nothing changes. On FAIL it also prints the real layout,
>    unless macOS refused to start the job, and the next agent corrects the reading from that. The script replaces its
>    own paths and the user name in what it prints, so the output can go into the answer; look it over first, because
>    the answer is public.
> 2. **Ship the check for Linux hosts only.** Uninstalling a remote Mac then works as today: with a second Farhelm on
>    the account it can stop the wrong service, whose sessions nobody checked. The finding stays open for Macs.
>
> Recommendation: the first. It takes a minute, and without it a mistake would break an operation that works today.
>
> ### Second: the wording review
>
> Every plan that changes text a user sees gets one last review of that wording. The repository's rules allow only one
> reviewer for it, Gemini Neon through the Antigravity command line tool, and forbid a substitute. That tool is signed
> out on the machine this plan ran on, and signing in needs your account. So nobody has done that review. These are the
> main texts; a few smaller refusals and retry hints changed in the same style and aren't listed:
>
> - **What stays, in the plan and in the final message of `farhelm uninstall`:** "retain data under <folder>" for each
>   data folder there is, or "no Farhelm data folder was found", and at the end "User data was retained under
>   <folders>."
> - **Agent hooks, in both uninstalls:** "Hooks Farhelm set up for Grok Build 2.x stay in <file>; delete that file to
>   remove them." and the same for Antigravity, with "folder".
> - **When a Mac uninstall fails partway after it stopped the background service:** "uninstall had already stopped the
>   desktop app's supervisor; finish the uninstall, or reinstall Farhelm and open it to start the supervisor again".
> - **When it refuses before it removed anything:** no more "Uninstall is incomplete", but the reason, "nothing was
>   removed" and what to do, for example "fix the problem, then run uninstall again". If one background service had
>   already stopped, it adds "Also, uninstall had already stopped the desktop app's supervisor using <folder>; opening
>   Farhelm with that data folder starts it again".
> - **On Linux, instead of the advice to rerun the installer:** "if the Farhelm app set this computer up as a host,
>   uninstall it from that host's menu in the app; otherwise stop Farhelm, then delete <files> by hand".
> - **On a Mac that is only a host:** "<program> was set up by the Farhelm app on the computer that uses this one as a
>   host; uninstall it from this host's menu in that app. That is refused while this Mac also has Farhelm.app; if it
>   does, remove Farhelm.app first (`~/.local/bin/farhelm uninstall`)".
> - **When uninstalling a host would stop the wrong service:** "the supervisor running under <service> uses <folder>,
>   but Farhelm is connected to the one using <folder>; uninstall would stop the wrong one. To stop using this host
>   without uninstalling, remove it from the list instead". When Farhelm can't find out, it says so, names what it knows
>   and says "Choose uninstall again."
>
> 1. **Run the review on a machine where Antigravity is signed in, and give its findings in the answer.** It covers the
>    whole stack, commits `9b4974773..87b4882af`. Its prompt is ready in this plan's record, among the notes. Earlier
>    plans that stopped for the same reason were settled this way. The next agent to take this plan applies the findings
>    and delivers. If no machine is signed in, it costs you one sign-in to Antigravity.
> 2. **Accept the wording of the whole stack as it is, the smaller texts not listed above included, as an exception to
>    that rule for this plan only.** The report will say so. The risk is small, because the texts can be reworded later.
>
> Recommendation: the first. If no machine is signed in and that can't change for a while, the second is reasonable.
>
> ### The questions
>
> Did the Mac check print PASS or FAIL (on FAIL, with its output), or should the check ship for Linux hosts only? And
> what did the wording review find, or is the wording accepted as it is?

The maintainer's answer:

The landing monitor answered this block on the maintainer's behalf, under `plans/.agents/landing.md`, "Answering
blocks". If the maintainer later decides differently, that is a follow-up, not a reason to stop this plan.

**The answer is the first option. The wording review is done, so nobody has to sign in for this plan, and nothing is
waived.** The landing monitor's machine is signed in to Antigravity. The monitor ran the review there as
`.agents/user-facing-text-review.md` requires: on `gemini-4-neon` at `high` effort, over the whole stack as pushed
(`9b4974773..87b4882af`, #6384, #6386, #6387, #6388, #6389 and #6390). Its findings follow in full. Treat them like the
findings of a review you ran yourself: take what is right, keep the meaning, and say in the report which ones you took
and who ran the review.

- Don't run the review again, unless you change user-visible wording beyond these findings. If you have to and
  Antigravity is signed out where you are, block again and name the changed sentences.
- **The Mac check printed PASS**, so nothing changes in how the data folder is read. The landing monitor ran
  `check-mac-job.sh` unchanged on two of GitHub's hosted Macs, macOS 15.8.3 and macOS 26.7.3. Both read the running
  job's data folder correctly. The finding is settled for Macs as well as for Linux hosts. Say in the report that this
  was the check, and that no uninstall of a real Mac host was tried.
- The first finding: say in both places that Farhelm looked in the standard locations, and that custom folders stay. The
  preview already says the second part on its next line, so don't say it twice there.
- The fourth, sixth, seventh and tenth findings change how a cause and its note are joined. Keep the whole chain of
  causes in the message (`{error:#}` rather than `{error}` where a cause has causes of its own), and check the composed
  text in a test for each kind of refusal, so that none ends up with two periods or loses the operating system's words.
- The eighth and tenth findings name the menu item **Uninstall**, and the twelfth names **Remove**. Before you take a
  name, check in the app's code that the item is there in the state in which the message shows.
- The fifteenth finding adds "Wait a moment". Take it only if waiting can help in every case that shows the message. If
  not, keep only its other changes.
- The same helper text is used by the preview, the final message and the app's dialog. Check that each place still reads
  as whole sentences after you split them.
- Where a rule, a test, a changelog draft or a reference picture quotes a sentence you change, change it too. The rules'
  meaning stays as it is.
- Then rerun the tests that quote the messages and deliver.

### Findings

1. **Location**: `crates/farhelm/src/uninstall.rs:165` and `crates/farhelm/src/uninstall.rs:231` (`farhelm uninstall`
   plan preview and completion output)
   - **Before**:
     - Line 165: `"no Farhelm data folder was found\n"`
     - Line 231: `"No Farhelm data folder was found.\n"`
   - **After**:
     - Line 165: `"no Farhelm data folder in the standard locations\n"`
     - Line 231: `"No data folder exists in the standard locations. Any custom data folders stay untouched.\n"`
   - **Why**: Uninstall only checks `~/.local/state/farhelm` (and `$XDG_STATE_HOME/farhelm` when set), not custom data
     folders or managed checkouts; on completion (where the preview's `"Other custom data locations..."` line is
     absent), bare `"No Farhelm data folder was found."` reads as claiming no Farhelm data exists anywhere (weakening
     `R-S2GM6`), uses passive voice, and in the preview makes the immediately following
     `"Other custom data locations..."` jar.

2. **Location**: `crates/farhelm-proto/src/lib.rs:2173` (`farhelm uninstall` plan and completion;
   `Hosts -> <host menu> -> Uninstall` confirmation dialog)
   - **Before**: `"Hooks Farhelm set up for {} stay in {path}; delete that {} to remove them."`
   - **After**: `"The hooks Farhelm set up for {} stay in {path}. Delete that {} to remove them."`
   - **Why**: Drops the leading article (`"Hooks..."`) and joins two independent sentences with a semicolon (`;`);
     splitting into two plain sentences matches its siblings in `crates/farhelm-helm/src/provisioning/plan.rs:583` and
     `crates/gui/farhelm-gui/src/hook_setup.rs:118` (`.agents/user-facing-text-review.md`, #3).

3. **Location**: `crates/farhelm-helm/src/provisioning/plan.rs:583-592` (`Hosts -> <host menu> -> Uninstall`
   confirmation dialog, amber `Kept:` note)
   - **Before**: `"Kept: the host's Farhelm data in {}. Deleting that directory by hand removes the data too."`
     (immediately followed by `kept_hooks_note`, which says `"delete that folder"`)
   - **After**: `"Kept: the host's Farhelm data in {}. Deleting that folder by hand removes the data too."`
   - **Why**: Appending `kept_hooks_note` composes one note that mixes `"directory"` and `"folder"` in adjacent
     sentences; `website/EDITORIAL_RULES.md`, "Vocabulary" requires `"folder"` consistently over `"directory"`.

4. **Location**: `crates/farhelm/src/uninstall.rs:277-291` (`farhelm uninstall` pre-removal refusals on macOS)
   - **Before**:
     - Line 279 (`.with_context`): `"opening {} failed; nothing was removed; fix the problem, then run uninstall again"`
     - Lines 286-287 (`.with_context`):
       `"recording that {} is being removed failed; nothing was removed; fix the problem, then run uninstall again"`
   - **After** (formatting the cause directly via `.map_err(|error| anyhow::anyhow!(...))`, like `hold_versions` at line
     343):
     - Line 279: `"Opening {} failed: {error}. Nothing was removed. Fix the problem, then run uninstall again."`
     - Lines 286-287:
       `"Marking {} for removal failed: {error}. Nothing was removed. Fix the problem, then run uninstall again."`
   - **Why**: Composed-string hygiene and semicolon chaining (`.agents/user-facing-text-review.md`, #3 and #4):
     `.with_context(...)` causes `with_note`'s `{error:#}` to append `: <OS error>` after `"then run uninstall again"`,
     both strings chain three clauses with two semicolons, and `"recording that {} is being removed failed"` is stiff
     internal-mechanics phrasing.

5. **Location**: `crates/farhelm/src/uninstall.rs:344-347` (`farhelm uninstall` version-lock refusal on macOS)
   - **Before**:
     `"locking Farhelm {} ({}) for removal failed: {error}; nothing was removed; fix the problem, then run uninstall again. Where files cannot be locked, uninstall cannot tell what still uses Farhelm. To remove Farhelm anyway, quit it and everything started from it, then delete {} and ~/.local/bin/farhelm by hand"`
   - **After**:
     `"Locking Farhelm {} ({}) for removal failed: {error}. Nothing was removed. Fix the problem, then run uninstall again. Where files cannot be locked, uninstall cannot tell what still uses Farhelm. To remove Farhelm anyway, quit it and everything started from it, then delete {} and ~/.local/bin/farhelm by hand."`
   - **Why**: Semicolon-chained clauses and lowercase standalone error (`.agents/user-facing-text-review.md`, #3 and
     #4).

6. **Location**: `crates/farhelm/src/uninstall.rs:655-660` (`farhelm uninstall` supervisor-record refusal when an
   earlier supervisor already stopped)
   - **Before**:
     `.with_context(|| format!("re-reading the desktop app's supervisor record in {}; nothing was removed", path_text(&stop.state_dir))).map_err(refuse)`
   - **After**:
     `.map_err(|error| refuse(anyhow::anyhow!("Re-reading the desktop app's supervisor record in {} failed: {error}. Nothing was removed.", path_text(&stop.state_dir))))`
   - **Why**: Composed-string hygiene (`.agents/user-facing-text-review.md`, #4): wrapping `.with_context(...)` in
     `refuse` (`with_note`, `{error:#}`) appends `: <OS error>` directly onto `"nothing was removed"`
     (`...; nothing was removed: Permission denied. Also, ...`).

7. **Location**: `crates/farhelm/src/uninstall.rs:705`, `647-648`, `717-718`, `733-734` (`farhelm uninstall` post-stop
   supervisor notes on macOS)
   - **Before**:
     - Line 705: `anyhow::anyhow!("{error:#}. Also, {note}")`
     - Lines 647-648:
       `"uninstall had already stopped the desktop app's supervisor using {}; opening Farhelm with that data folder starts it again"`
     - Lines 717-718: `"uninstall had already stopped the desktop app's supervisor; opening Farhelm starts it again"`
     - Lines 733-734:
       `"uninstall had already stopped the desktop app's supervisor; finish the uninstall, or reinstall Farhelm and open it to start the supervisor again"`
   - **After**:
     - Line 705: `anyhow::anyhow!("{}. {note}", format!("{error:#}").trim_end_matches('.'))`
     - Lines 647-648:
       `"Uninstall had already stopped the desktop app's supervisor using {}. Open Farhelm with that data folder to start it again."`
     - Lines 717-718: `"Uninstall had already stopped the desktop app's supervisor. Open Farhelm to start it again."`
     - Lines 733-734:
       `"Uninstall had already stopped the desktop app's supervisor. Finish the uninstall, or reinstall Farhelm and open it to start the supervisor again."`
   - **Why**: Removes filler `"Also, "` and semicolon-chained clauses, aligns the imperative phrasing with sibling
     `L689` (`"open Farhelm to start the supervisor again"`), and strips any trailing period on `{error:#}` so composed
     errors cannot emit `..` (`.agents/user-facing-text-review.md`, #3 and #4).

8. **Location**: `crates/farhelm/src/uninstall/app.rs:171-174` (`farhelm uninstall` run from
   `~/.local/lib/farhelm/farhelm` on a Mac set up as a remote host)
   - **Before**:
     `"{} was set up by the Farhelm app on the computer that uses this one as a host; uninstall it from this host's menu in that app. That is refused while this Mac also has Farhelm.app; if it does, remove Farhelm.app first (`~/.local/bin/farhelm
     uninstall`)"`
   - **After**:
     `"{} was set up by the Farhelm app on the computer that uses this Mac as a host. Choose Uninstall in this host's menu in that app. If Farhelm.app is also installed on this Mac, remove it first with `~/.local/bin/farhelm
     uninstall` (uninstalling from the host's menu is refused while Farhelm.app is present)."`
   - **Why**: Names the menu item **Uninstall** as the app names it (`crates/gui/farhelm-gui/src/hosts/menu.rs:559`),
     breaks up two semicolon-chained sentences, and removes stiff passive/redundant
     `"That is refused while this Mac also has Farhelm.app; if it does"` (`.agents/user-facing-text-review.md`, #3).

9. **Location**: `crates/farhelm/src/uninstall/ownership.rs:255` (`farhelm uninstall` Linux manual-removal list)
   - **Before**: `format!("stop Farhelm, then delete {} by hand", paths.join(" and "))`
   - **After**: Join `paths` as a proper English list (`A`, `A and B`, or `A, B, and C` / `A, B, C, and D`):
     `format!("stop Farhelm, then delete {list} by hand")`
   - **Why**: Composed-string hygiene (`.agents/user-facing-text-review.md`, #4): `paths` holds up to 4 entries
     (`farhelm`, `.farhelm-installation`, `.farhelm-install.lock`, `.farhelm.old`), so `paths.join(" and ")` emits
     `"delete A and B and C and D by hand"`.

10. **Location**: `crates/farhelm/src/uninstall/ownership.rs:219`, `225`, `237-238`, `378-385`, `423-424`
    (`farhelm uninstall` Linux ownership refusals)
    - **Before**:
      - Line 219: `"rerun the installer, or upgrade once to a release that writes uninstall metadata"`
      - Line 225: `"cannot verify installer ownership record {}: {reason}; {advice}"`
      - Lines 237-238:
        `"if the Farhelm app set this computer up as a host, uninstall it from that host's menu in the app; otherwise {}"`
      - Lines 378-385 (`.with_context`): `"resolving {name} {} from ownership record {}; {}"`
      - Lines 423-424:
        `"{} does not match its recorded SHA-256 digest (an interrupted install or update leaves that too); {}"`
    - **After**:
      - Line 219: `"Rerun the installer, or upgrade once to a release that writes uninstall metadata."`
      - Line 225: `"Cannot verify installer ownership record {}: {reason}. {advice}"`
      - Lines 237-238:
        `"If the Farhelm app set this computer up as a host, choose Uninstall in this host's menu in that app. Otherwise, {}."`
      - Lines 378-385 (formatting the `canonicalize` error directly via `.map_err(...)`):
        `"Resolving {name} {} from ownership record {} failed: {error}. {}"`
      - Lines 423-424:
        `"{} does not match its recorded SHA-256 digest (an interrupted install or update leaves that too). {}"`
    - **Why**: Names the menu item **Uninstall** as the app names it (`crates/gui/farhelm-gui/src/hosts/menu.rs:559`),
      keeps `"this host's menu"` consistent with `app.rs:172` (instead of switching from `"this computer"` to
      `"that host's menu"`), breaks up double-semicolon chains, and stops `.with_context(...)` at line 380 from
      appending `: <OS error>` after `"by hand"` (`.agents/user-facing-text-review.md`, #3 and #4).

11. **Location**: `crates/farhelm/src/uninstall/locks.rs:95-96` and `crates/farhelm/src/uninstall/locks.rs:112-115`
    (`farhelm uninstall` Linux install-lock refusals)
    - **Before**:
      - Lines 95-96:
        `"an install or update may be running, or one was interrupted partway; if one is running, wait for it to finish, then retry uninstall; otherwise {}"`
      - Lines 112-115:
        `"an install, update or uninstall may be running, or one was interrupted; once the recorded process is not running, remove the lock directory shown above by hand, then retry uninstall"`
    - **After**:
      - Lines 95-96:
        `"an install or update may be running, or one was interrupted partway. If one is running, wait for it to finish, then retry uninstall. Otherwise, {}."`
      - Lines 112-115:
        `"an install, update, or uninstall may be running, or one was interrupted. Once the recorded process is not running, remove that lock folder by hand, then retry uninstall."`
    - **Why**: Breaks up semicolon-chained run-on sentences (`.agents/user-facing-text-review.md`, #3), replaces
      `"directory"` with settled `"folder"` (`website/EDITORIAL_RULES.md`, "Vocabulary"), and replaces inaccurate
      `"shown above"` (the lock path appears earlier on the same line, not above it).

12. **Location**: `crates/farhelm-helm/src/provisioning/service.rs:2892-2893` (`Hosts -> <host menu> -> Uninstall`
    refusal dialog, shared tail on the three unmatched-service refusals)
    - **Before**: `"To stop using this host without uninstalling, remove it from the list instead"`
    - **After**: `"To stop using this host without uninstalling, choose Remove in this host's menu instead."`
    - **Why**: Unlike `service.rs:2784` and `uninstall_refusal.rs`, these three refusals return
      `ProvisioningRequestError::Refused` (not `RemoveInstead`), so `RefusalDialog` shows only **Close** and no
      **Remove** button; naming **Remove** in this host's menu matches `crates/gui/farhelm-gui/src/hosts/menu.rs:514` so
      the user can follow the advice after closing the dialog, and adds the missing trailing period.

13. **Location**: `crates/farhelm-helm/src/provisioning/service.rs:2897-2901` (`Hosts -> <host menu> -> Uninstall`
    refusal dialog, service running on another data folder)
    - **Before**:
      `"the supervisor running under {unit} uses {}, but Farhelm is connected to the one using {connected}; uninstall would stop the wrong one. {remove_instead}"`
    - **After**:
      `"The supervisor running under {unit} uses {}, but Farhelm is connected to the one using {connected}. Uninstalling would stop the wrong supervisor. {remove_instead}"`
    - **Why**: Lowercase standalone error in `RefusalDialog`, semicolon-chained clause, and vague `"the wrong one"`
      instead of `"the wrong supervisor"` (`.agents/user-facing-text-review.md`, #3 and #4).

14. **Location**: `crates/farhelm-helm/src/provisioning/service.rs:2905-2910` (`Hosts -> <host menu> -> Uninstall`
    refusal dialog, service's data folder cannot be resolved)
    - **Before**:
      `"the supervisor running under {unit} uses {}, and Farhelm can't tell where that folder leads, so it can't check that this is the supervisor it is connected to, which uses {connected}. Fix that folder, then choose uninstall again. {remove_instead}"`
    - **After**:
      `"The supervisor running under {unit} uses {}, but Farhelm can't tell where that folder leads, so it can't confirm it is the connected supervisor (using {connected}). Fix that folder on the host, then choose Uninstall again. {remove_instead}"`
    - **Why**: Lowercase standalone error in `RefusalDialog`, tangled opening sentence, `"Fix that folder"` omits
      `"on the host"`, and `"uninstall"` lowercases the menu item **Uninstall**
      (`crates/gui/farhelm-gui/src/hosts/menu.rs:559`, matching `crates/gui/farhelm-gui/src/hosts/uninstall.rs:94`).

15. **Location**: `crates/farhelm-helm/src/provisioning/service.rs:2916-2919` (`Hosts -> <host menu> -> Uninstall`
    refusal dialog, cannot tell which data folder the service uses)
    - **Before**:
      `"Farhelm can't tell which data folder {unit} is running on, so it can't check that it runs the supervisor Farhelm is connected to, which uses {connected}. Choose uninstall again. {remove_instead}"`
    - **After**:
      `"Farhelm can't tell which data folder {unit} is using, so it can't confirm it is the connected supervisor (using {connected}). Wait a moment and choose Uninstall again. {remove_instead}"`
    - **Why**: `"running on"` a data folder is awkward and inconsistent with `"uses"` in its two siblings,
      `"so it can't check that it runs..."` shifts what `"it"` refers to mid-sentence, and bare
      `"Choose uninstall again."` gives no hint why retrying might succeed (e.g., during a brief restart) and lowercases
      the menu item **Uninstall**.
