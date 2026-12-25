# Signing in to a host over SSH completes

Farhelm shows Tailscale's browser-check link and waits for you, reaches hosts behind a jump host whatever your shell
does to its search path, and gives a late answer time to work. Setting up a Tailscale host stays on the machine you
confirmed, and errors say what to do.

## Goal

- When Tailscale wants a browser check during sign-in, for sessions, Add host, Setup, Update or Uninstall, the app shows
  the link and waits up to two minutes. (PR 4)
- A host behind a jump host connects although the user's shell startup file replaces PATH. (PR 3)
- A sign-in question answered just before it expires still leaves SSH the ordinary connection time. (PR 1)
- A sign-in that gave up waiting behind another one to the same computer says so, and what to do about the other one's
  question. (PR 1)
- A failed sign-in for setup shows what SSH printed on standard output, and why the login left no usable connection, as
  one for sessions does. (PR 1)
- When a container host's SSH session limit stops an upload and then its cleanup too, the message still names the limit.
  (PR 8)
- A host whose SSH config sets `SessionType none`, `StdinNull yes` or `ForkAfterAuthentication yes` connects. (PR 2)
- A confirmed setup or Update of a Tailscale host does all its work on the machine that was checked for the plan. If the
  name moved to another machine before the run starts, it stops before it changes anything on either. (PR 5)
- A new host with its own name is added even if another host is named like its address. Without a name of its own it is
  refused before Farhelm contacts it. (PR 6)
- The version-mismatch and container-host messages name a host by its alias, on the card and in what an agent is told.
  (PR 7)

## Outcomes

- `tailscale-ssh-browser-check-link-hidden.md`, `fix spec+code` (R-REZPK, R-SGMFC), PR 4. Recognize Tailscale's link
  while ssh waits, show it as a notice like the existing security-key one, and allow the longer question time. The rule
  states the behavior. The entry also names a smaller shape: say in the timeout message that Tailscale wants a browser
  check, and show the link clearly.
- `zshenv-path-breaks-proxyjump-sign-in.md`, `fix code`, PR 3. Don't depend on the search path: pass the helper's
  absolute path as ssh's own name when that path needs no quoting, and fall back to plain `ssh` otherwise. Add a test
  with a shell that resets PATH.
- `tailscale-setup-reresolves-peer-each-step.md`, `fix code`, PR 5. Resolve the machine once at confirmation and use it
  for every step, reusing what Uninstall does.
- `trailing-setup-ssh-signin-drops-stdout-and-master-check.md`, `fix code`, PR 1. Remove the two session-only conditions
  and extend the setup test.
- `trailing-cleanup-temporary-failure-drops-safe-refusal.md`, `fix code`, PR 8. Keep the recognized refusal when the
  cleanup note is added to the original failure.
- `late-ssh-answer-cut-off-by-question-deadline.md`, `fix code`, PR 1. After an answer is sent, extend the deadline to
  at least the ordinary connection timeout from that moment.
- `second-ssh-spelling-times-out-behind-question.md`, `fix code`, PR 1. Say that another sign-in question for this
  computer is open and must be answered or cancelled first.
- `openssh-floor-contradiction-blocks-overrides.md`, `fix spec+code` (R-07TAA, R-VBQB6), PR 2. Raise the stated minimum
  in both rules to match the supported systems and add the three overrides. The rule states the behavior.
- `aliased-host-add-refused-for-destination.md`, `fix code`, PR 6. Run the check only when the new host has no name of
  its own, and run it up front for unnamed ones. The entry also names a smaller shape that changes only the condition at
  registration.
- `ssh-destination-shown-behind-alias.md`, `fix spec+code` (R-SD8RV), PR 7. Name the host by its display name in the
  version-mismatch sentence and in the container-host sentences. Decide separately whether to accept SSH's own words or
  to carry a second, address-free text as sign-in does. The rule states the behavior.

No entry states a size gate.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

### By the maintainer, all on 2026-12-24

- Adding, updating, removing and resuming a host work from its real state and never leave the user stuck: "Fix all, and
  let a container host's address change". (PRs 2, 3, 4 and 6, and the late answer in PR 1)
- Very rare cases whose result matters: "Fix the 13 where Farhelm would act wrongly or leave you stuck, leave the rest".
  (PR 5)
- An action that fails or is refused says so where the user is looking: "Fix them all". (the setup explanation in PR 1,
  and PR 8)
- Messages that are untrue or give advice that can't work: "Fix them all", each with the smallest correction that makes
  it true. (the waiting sign-in in PR 1)
- Gaps where something of the user's is exposed: "Close them all, and remember which key each sandbox belongs to". (PR
  7)
- On 2026-12-24, `browser-check-link-trust`: "A host can send any Tailscale link during sign-in. Is it enough that
  Farhelm says the host sent it?" Choice: "Show it, and say the host sent it". (PR 4)
- On 2026-12-24, `ssh-words-behind-alias`: "When a connection fails, may the exact error show the address of a host that
  has an alias?" Choice: "Accept SSH's own words". (PR 7)
- On 2026-12-24 the maintainer approved the new wording of these rules as quoted under "Spec compliance": R-R70J7,
  R-REZPK, R-SGMFC, R-HG9BC, R-MXNY1, R-SD8RV.

### By the planner

- **PR 1 gives the extra time after a security-key notice too.** Its deadline is cut off in the same way, and it is the
  same line of code.
- **PR 3 changes only ssh's own name.** The absolute path is used when every character is a letter, a digit or one of
  `/._+-`. Such a path means the same to every shell and in OpenSSH's own expansion. With plain `ssh`, a question from
  the jump host still reaches the app; only the limit of one password prompt for each jump is lost.
- **PR 4 recognizes only addresses at `https://login.tailscale.com/`.** The outcome asks for Tailscale's link. A
  self-hosted control server behaves as today. The check on the address does not make the link safe: a host can print
  any Tailscale link. So the notice says that the host sent it, and never that approving it confirms this connection
  (R-BN9KY).
- **PR 4 starts the notice on Cancel,** as the security-key notice does (R-DJG9G). It takes no part in that notice's
  focus handoff to the next question (R-AMC9A): pressing **Open link** already counts as moving on (R-8E0C9), so the
  handoff would almost never apply.
- **PR 4 looks at every ordinary SSH sign-in,** not only at hosts with the Tailscale setting on. Tailscale's SSH server
  answers a plain `ssh` to the same machine too.
- **PR 4 sets `LogLevel=INFO` on the sign-in client** (R-9RGY3). OpenSSH prints a server's banner only from that level
  on, and a quieter level in the user's config would hide the link. The cost: it also overrides a `DEBUG` in that
  config, and where the config says `ERROR`, more of SSH's lines compete for the two that an error shows.
- **PR 5 also refuses when the final sessions connection reached another peer.** That connection finds the machine for
  itself, and a first setup has no recorded identity that would catch a switch. By then the installation is done, on the
  right machine; the run fails and says why. The entry stays connected to the machine it reached, as R-HG9BC now says.
- **PR 6 takes the fuller shape,** because the Completion criteria put it first and it costs a few lines. It runs
  today's comparison earlier and does not widen it.
- **PR 7 carries the container host's name beside its address,** in the route that the messages already read. It takes
  no part in comparing or serializing routes. Otherwise an alias edit would make a finished Podman check look out of
  date.

## Implementation outline

Helm paths are relative to `crates/farhelm-helm/src/`, app paths to `crates/gui/farhelm-gui/src/`. No PR changes the
supervisor protocol, a schema or a stored format. New tests are added to the `enforced_by` of the rule they pin.

### PR 1: what a failed or waiting sign-in says

All in `ssh_sign_in.rs`.

- In `SignIn::establish`, always pipe stdout and pass `status.success()` to the final `check_master`. The `sessions`
  binding goes away.
- `InteractiveChild::run` gets the connect timeout. When a question or notice has ended and the loop goes on, set
  `deadline` to the later of its current value and now plus that timeout.
- When the wait for `gate.lock()` times out, return one sentence instead of the context "waiting for an SSH sign-in
  turn", without the timer's own error behind it: "Another SSH sign-in to this computer has not finished. If it is
  asking you something, answer or cancel that first, then try again." It must not say that a question is open: the first
  sign-in can still be finishing after its answer.

Tests. In `ssh_sign_in/tests.rs`, extend `setup_keeps_a_failed_final_check_alongside_the_ssh_exit` to the `missing`
mode: the failure holds the text from stdout and the exit status of `ssh -O check`. With paused time, answer just before
the question expires and let the stand-in finish a few seconds later: the sign-in succeeds, with the connect timeout of
sessions and with that of setup. Two attempts on one control path: the second fails with the new sentence and no
question of its own, both while the first one's question is open and after it was answered.

Rules: R-9242Z, R-0GZCQ, R-K0SBY, R-MX1T3, R-TEF1W, R-W88EW, R-CGPVE.

### PR 2: the supported OpenSSH

- Add `SessionType=default`, `StdinNull=no` and `ForkAfterAuthentication=no` to `CONNECTION_OVERRIDES` (`ssh.rs`), and
  correct its documentation, which explains why they are missing.
- Correct the comments that name 7.6 or "supported older" versions: `tensorlake/ssh.rs` and `ssh_config_path_option` in
  `ssh.rs`. The option spelling and the refusal of unusual state paths stay.

Test: extend `every_connection_overrides_forwarding_and_the_remote_command`. On OpenSSH 9.6, `ssh -G` accepts the three
settings and still accepts `PubkeyAcceptedKeyTypes`.

Rules: R-07TAA, R-VBQB6, R-M3X3G, R-8VFFN, R-R70J7, R-2MYDM.

### PR 3: the jump helper without the search path

- In `SignIn::establish`, take the absolute path of the `farhelm-ssh-jump` link in the private folder. If it passes the
  character check, use it as `arg0`; otherwise leave `arg0` alone, so that it is the program's own name. The PATH entry
  goes away, and the comment above it, which explains a name found through PATH, is rewritten. So is the one on
  `ASKPASS_JUMP_PROGRAM_NAME` (`askpass.rs`), which calls the name slash-free.
- `run_askpass_jump` (`askpass.rs`) sets the bare name as `arg0` for the next ssh. Give it the name it was called by and
  pass that on, so that a chain of jump hosts keeps working. `crates/farhelm/src/main.rs` recognizes the helper by the
  last part of its name and needs only to hand the full name over.

OpenSSH builds the jump command from its own name and runs it through `$SHELL -c`. Checked on 9.6 with a stand-in helper
and a shell that resets PATH: the bare name is not found, the absolute path runs.

Tests: a stand-in ssh that runs its own name through a shell script that resets PATH, as OpenSSH does for a jump,
reaches the helper. A state folder with a space in its path gives the plain name. `run_askpass_jump` passes an absolute
name on.

Rules: R-3EAYV, R-SKG2F, R-1CMJN, R-J37MS, R-NZTNQ.

### PR 4: Tailscale's browser check

- **Recognize.** `SshObservation::observe_chunk` already returns each completed line, capped at 512 bytes and marked
  when it was cut, and `SignInOutput::read` throws that away. For stderr, `read` now passes each uncut line to one pure
  function, which returns the word that starts with `https://login.tailscale.com/` and holds only printable ASCII. The
  link goes to `InteractiveChild::run` over a channel.
- **Show.** `run` holds the open notice as an optional lease across its outer loop. A link opens a question through the
  existing `Questions::open`, with `notice` set, the question lifetime and `asked` set, as the security-key notice does.
  The prompt is: "The host sent a Tailscale link and is waiting. Approve it only if Tailscale asks about this SSH
  connection." While the notice is open, the loop still accepts a connection from the askpass helper, which ends the
  notice. A new, different link replaces it. SSH's exit, the deadline and Cancel end it as they end other questions.
- **Carry.** `SshQuestion` (`crates/farhelm-proto/src/ui_channel.rs`) gets an optional `link` with a serde default, and
  the comments on `prompt` and `notice` say what this second kind of notice is. The link has its own field because
  `prompt` can be a host's text, in which the app must not look for links. The app and the helm inside it are always the
  same build.
- **Draw.** `SignInForm` (`sign_in_form.rs`) shows the address in full as escaped host text and adds **Open link**,
  which calls `cx.open_url`. The popover and Add host share this form. The first focus stays on **Cancel**, and Tab
  reaches **Open link**. In `sign_in.rs`, the handoff to the next question stays with the security-key notice (`notice`
  without a `link`).
- `ssh_sign_in_args` (`ssh.rs`) adds `LogLevel=INFO`.
- The new words get the user-facing text review.

Not built: opening the browser without a press, recognizing other servers, or noticing that the check is done (SSH just
goes on). An answer in the browser at the very end of the two minutes can still be cut off. **Sign in** then tries
again; whether Tailscale asks once more is not known.

Tests: a stand-in ssh that prints Tailscale's two lines, cut in the middle of the address, and waits past the ordinary
timeout: a notice with the link opens, and the sign-in succeeds when the stand-in exits. The same for a setup attempt.
Cancel, expiry and an SSH failure after the notice freeze the host, and the link is in no log text or refusal. An
address at another site, one with a control character, and `https://login.tailscale.com.example/` open nothing. A
password question after the notice replaces it. In the app: the form shows the whole address, **Open link** opens
exactly it, and Tab and Enter reach it. Enter on a newly shown notice opens nothing. In a sessions sign-in, a password
question after the notice waits in the sidebar and takes no focus. The arguments of both sign-ins hold `LogLevel=INFO`,
and those of batch clients do not.

Uncertain: Tailscale's wording comes from public reports, not from a test here:
`# Tailscale SSH requires an additional check.`, then `# To authenticate, visit: https://login.tailscale.com/a/…`. Only
the address matters to the scanner. A check that a jump host itself wants may stay hidden, because OpenSSH may discard
what the jump's own ssh prints when it leaves a shared connection behind; it then ends in a timeout, as today.

Rules: R-REZPK, R-SGMFC, R-CVWH9, R-K0SBY, R-MX1T3, R-9242Z, R-1DB87, R-1664T, R-Q2R2Z, R-17698, R-07RYQ, R-BN9KY,
R-HHDYN, R-V3N05, R-DJG9G, R-AMC9A, R-9ZQ3Y, R-D7K2G, R-RKE1Q, R-ZE16Y, R-6D18Q, R-KT45S, R-9RGY3, R-SWJ9D, R-X5NMP,
R-DCCVX.

### PR 5: setup and Update stay on one Tailscale machine

- Generalize `pin_uninstall_target` (`provisioning/service.rs`) and `prepare_uninstall_access`
  (`provisioning/backend.rs`): neutral names, and the caller gives the word for the action in the messages. Uninstall
  keeps its behavior.
- Add's planning and `plan_update_owned` pin the target before the sign-in check, so that the check, the probe, the
  inspection and the plan share one peer.
- `revalidate` prepares the access once more after the registration check, compares it with the planned one, and refuses
  a difference: "How Tailscale reaches this host changed after the plan was made: its address, its SSH keys or the
  network path. It may be another machine. Run setup again." (Update: "Choose Update again.") An automatic Update goes
  through the same check. A new host is in the list by then and stays there, where **Re-run** starts its setup again. It
  then puts the new access into the target it probes and into `pending.plan.target`. Sign-in for the run already uses a
  prepared access.
- `remote_put` takes the prepared access from its callers instead of `None`. It is the only step that ignores it.
- `attach_supervisor` compares the connected client's `tailscale_peer()` with the plan's access, when there is one,
  before it reports success. It shares one small helper for that comparison with `require_no_running_sessions`; only the
  refusal's words differ: "The sessions connection doesn't match the Tailscale address, SSH keys and network path
  checked for this run, so it may have reached another machine. Check the host's destination, then reconnect it."
- Correct the comments that call this Uninstall's alone: on `SignInAccess`, and in `provisioning/plan.rs` on `prepared`
  and on `ProvisioningTarget::remote`.

Not built: pinning ordinary SSH hosts, or the sessions connection itself.

Tests beside `tailscale_uninstall_pins_the_confirmed_peer_or_refuses_peer_drift`: a peer with another address, another
key or another network path at confirmation refuses Setup, Update and an automatic Update with no action run, and a new
host is still listed. A peer that changes after confirmation changes nothing: every command, the upload included, gets
the confirmed access. A sessions connection to another peer fails the run. An ordinary SSH host prepares nothing.

Rules: R-HG9BC, R-MXNY1, R-HMDVC, R-4B4CD, R-S6Q48, R-FPR86, R-XERNH, R-ZEAR5, R-8NGCK, R-FQ3VN, R-8MSQJ, R-52NYZ.

### PR 6: a new host with its own name

- `register_probed_ssh_host_with_mode` (`store.rs`) calls `alias_collision` for the destination only when the new row
  has no alias, as `update_ssh_destination` does.
- `check_new_entry`, which already runs before the first contact and at confirmation, calls the same `alias_collision`
  after `new_entry_conflict` when the entry has no alias. The check for an existing destination stays first.
- `new_entry_conflict` stays as it is. It also serves sandboxes and containers, and it compares with every display name:
  using it here would newly refuse a host whose address equals a container's name.

Tests: a new host with an alias is added although another host's alias equals its destination. Without an alias it is
refused before the fake backend is asked anything, with the message that names the other host. A host without an alias
whose address equals a container's name is still added.

Rules: R-NDRWS, R-4V6T5, R-0JSSM, R-KT1WH, R-S6C8B, R-0GZCQ.

### PR 7: the alias in Farhelm's own error sentences

- `skew_remediation` (`manager.rs`) uses the row's `display_name()` for a remote host.
- `BaseRoute::Ssh` (`access.rs`) gets the place's display name from `base_route`, in a small type that is always equal
  and is skipped when serializing, so that route comparisons and stored plans stay as they are. Its documentation gives
  that reason. `ProcessRoute::NestedSsh` and `SessionLimitRefusal::at` take that name instead of the destination, also
  in `environment/podman_probe.rs`.
- Text already stored for a host keeps the old name after an alias edit until its next attempt.
- Correct the documentation of `skew_remediation`, which says why the destination is named.
  `crates/farhelm-helm/src/sessions/CONTRACT.md` adds R-SD8RV and R-9AFPY to `implements_rules`, because its
  `refusal_text` decides what an agent is told.

Not built: a second text for the card and for refusals.

Tests: change `nested_container_channel_refusal_names_the_place_host` and the `skew_remediation` test to an aliased
host: the sentences have the alias and not the address. A refusal to an agent for a session on an aliased host with
another version has the alias only. After a sign-in question was answered and SSH failed, an agent gets the fixed
sentence and none of SSH's text. Two routes that differ only in the name are equal and serialize alike.

Rules: R-SD8RV, R-3WMEJ, R-FP9RZ, R-H3RQE, R-9AFPY, R-85V5V, R-52NYZ.

### PR 8: the session limit survives a failed cleanup

`cleanup_temporary_failure` (`provisioning/backend.rs`) returns the first failure itself, with `CLEANUP_FAILED` added to
its context and the cleanup's own error added to its output as today, instead of building a new `BackendFailure`. That
keeps `safe_refusal`.

Test: an upload refused by the session limit whose cleanup fails too: `redacted_reason` and `rendered` still name the
limit.

Rules: R-3WMEJ, R-0GZCQ, R-R73TB.

## PR stack

| # | Bookmark                      | Findings                                                                                                                                                   | Size | Rule files                                                                                                                                                                                        |
| - | ----------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------- | ---- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1 | `sign-in-failures-explained`  | `trailing-setup-ssh-signin-drops-stdout-and-master-check`, `late-ssh-answer-cut-off-by-question-deadline`, `second-ssh-spelling-times-out-behind-question` | 80   | `crates/farhelm-helm/src/manager/INTERNALS.md`                                                                                                                                                    |
| 2 | `supported-openssh`           | `openssh-floor-contradiction-blocks-overrides`                                                                                                             | 35   | `CONTRACT/security.md`, `spec-lore/HISTORY.md`, `crates/farhelm-helm/src/client/CONTRACT.md`, `crates/farhelm-helm/src/tensorlake/INTERNALS.md`, `crates/farhelm-helm/src/tensorlake/CONTRACT.md` |
| 3 | `jump-helper-by-path`         | `zshenv-path-breaks-proxyjump-sign-in`                                                                                                                     | 70   | none                                                                                                                                                                                              |
| 4 | `tailscale-browser-check`     | `tailscale-ssh-browser-check-link-hidden`                                                                                                                  | 195  | `CONTRACT/hosts-connection.md`, `crates/farhelm-helm/src/client/CONTRACT.md`, `crates/farhelm-helm/src/tensorlake/INTERNALS.md`, `spec-lore/HISTORY.md`                                           |
| 5 | `tailscale-setup-one-machine` | `tailscale-setup-reresolves-peer-each-step`                                                                                                                | 150  | `CONTRACT/hosts-connection.md`, `crates/farhelm-helm/src/client/CONTRACT.md`, `spec-lore/HISTORY.md`                                                                                              |
| 6 | `named-host-add`              | `aliased-host-add-refused-for-destination`                                                                                                                 | 45   | `crates/farhelm-helm/src/provisioning/CONTRACT.md`                                                                                                                                                |
| 7 | `alias-in-errors`             | `ssh-destination-shown-behind-alias`                                                                                                                       | 85   | `CONTRACT/hosts-connection.md`, `crates/farhelm-helm/src/sessions/CONTRACT.md`, `spec-lore/HISTORY.md`                                                                                            |
| 8 | `upload-refusal-keeps-limit`  | `trailing-cleanup-temporary-failure-drops-safe-refusal`                                                                                                    | 25   | none                                                                                                                                                                                              |

Sizes are lines with tests, without the bookkeeping.

## Dependencies

None.

Shared text only, no need to wait. Each works in either order: start from the text then on `main`, make only this plan's
change and keep the other plan's words.

- `host-updates-land-safely.md`: its PR 4 changes `cleanup_temporary_failure` in the same way as PR 8 here. If it landed
  first, that finding needs only its test and the bookkeeping. Its PRs 1, 4 and 7 also touch planning, `revalidate` and
  the text of a failed Tailscale lookup, which PR 5 touches.
- `containers-leave-nothing-behind.md`: its PR 9 adds a third use of the setup sign-in and of the shared form, which
  then gets the browser-check notice too. Its PR 10 adds a sentence to R-MXNY1's exceptions.
- `hosts-reconnect-with-reasons.md`: it adds the other Farhelm's name to the version-mismatch sentence and changes a
  parameter in `access.rs`.
- `trust-stays-with-its-machine.md`: its PR 3 changes which short names match in `ssh/tailscale.rs` and R-8NGCK. PR 5
  here uses that lookup and changes neither.
- A later plan carries out the outcome `tailscale-mode-skips-match-host-blocks.md`, which also changes R-4B4CD.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/ssh-sign-in-completes`: after claiming the plan, find its directory with
`cargo xtask records path plan/ssh-sign-in-completes`, then invoke the `agent-resumeable` skill with that file's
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
when it resumes, never on another plan's PRs. Bookmarks are `plan/ssh-sign-in-completes/<nn>-<short-name>`. Never mark a
PR ready and never merge one. Correct a PR by rewriting it, also when an earlier run built it, never by stacking a
correction on top.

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
`farhelm-plan-ssh-sign-in-completes-watchdog.json` in the parent directory of the executing checkout, never in the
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

- R-K0SBY, R-MX1T3: cancelling, expiry or a failure after a question or notice waits for an explicit retry; a failure
  before one retries by itself.
- R-9242Z, R-9AFPY: what SSH prints after a question or notice stays in the app, out of logs, stored state and agent
  replies; answers are never kept.
- R-9RGY3, R-Q7XMP, R-Y54PP: only the sessions and setup sign-ins ask; one that was cancelled or failed waits for the
  user. R-ZE16Y: a host with an open notice shows that it waits for sign-in.
- R-CVWH9, R-W88EW: the security-key notice and the order of ending a cancelled sign-in stay as they are.
- R-1CMJN: the private folder and socket stay per attempt and private.
- R-TEF1W: one sign-in at a time for each shared connection.
- R-V0EFW, R-1DB87, R-D1FSJ, R-1664T, R-RRYM6, R-Q2R2Z, R-17698, R-GN80N, R-KX694, R-RKE1Q, R-9ZQ3Y, R-D7K2G, R-H5SGN,
  R-AN2DN, R-BJJ4N: the notice appears where questions appear, with the same key mark and one chime, and goes when its
  question or host goes.
- R-DJG9G, R-ZQNZD, R-AMC9A, R-8E0C9, R-1AA63, R-GF2M4, R-35JH4, R-2A0B1, R-1V053, R-9K1CK: a notice starts on Cancel,
  takes focus only where a question may, and a held Enter does nothing on it.
- R-07RYQ, R-BHA03, R-7KPFS, R-3K9DF, R-N9C6S, R-V21EK, R-BN9KY, R-HHDYN, R-KT45S, R-V3N05, R-NJES0, R-4J7VJ, R-R6TZG:
  the link is host text: shown whole and escaped, checked, not vouched for, and opened only by a press of a labelled
  button.
- R-6D18Q: only approval cards and tunnel clicks have to open links through the helm; the notice is neither.
- R-X654M, R-9TEP1: Farhelm itself makes no new connection. R-6HYTC: no socket path gets longer.
- R-CZJE4, R-S4PS3: one host's sign-in does not disturb others.
- R-V13MW, R-MQHGT, R-B4PFN, R-X5NMP, R-XERNH, R-SWJ9D, R-ZEAR5: how setup, a confirmed run and an automatic update
  share and wait for a sign-in.
- R-J37MS, R-R70J7, R-SKG2F, R-Q11V7, R-6DKB4: the user's own ssh and access, `--` before the destination, and the
  overrides win.
- R-S63TE, R-VE1SC, R-0NXFM, R-G3SZD: two shared connections; an unshared one never signs in interactively, so it shows
  no notice.
- R-NZTNQ, R-DCCVX, R-SD2SR, R-2MYDM: a jump's own ssh keeps its settings; for Tensorlake, only the builder uses
  `LogLevel=ERROR`.
- R-FPR86, R-S6Q48, R-1NQV8, R-4G4QQ, R-52NYZ, R-KTTYS, R-B0KKN, R-WXT75, R-5JEKM: a one-use plan is confirmed once and
  checked again then; its serialized form stays; a running supervisor is used as it is.
- R-8R68W, R-NNKM3, R-6F85B, R-ZXJSR: how an automatic Update asks, shares and gives up on a sign-in.
- R-CTVMY, R-TXR86, R-CAMDZ, R-WWEPC, R-N7GHQ: the upload step, reported results, the final Mac check, and what waits on
  a shared limit.
- R-DMXPN, R-0AYHN: a version-mismatched host still updates without an identity.
- R-HMDVC, R-8T5AV: Uninstall's own checks stay.
- R-8NGCK, R-FQ3VN, R-B9B3D, R-8MSQJ, R-NT5TW, R-DZNEH: how a Tailscale peer, its keys and its connection are found.
- R-0JSSM, R-4V6T5, R-S6C8B, R-KT1WH, R-3WFN8, R-9W7KC, R-3YN10, R-F3FBJ, R-YQD2C: which names and destinations collide,
  compared as given.
- R-3WMEJ, R-Q0BDK, R-FP9RZ, R-PBV73, R-M0J81, R-93YW1, R-H3RQE, R-TNNA4, R-N4JZD: the session limit is named; one
  display name everywhere, for agents too; Hosts shows the command.
- R-85V5V, R-5Z5D9, R-08DR0, R-PJQMQ, R-SRMYE, R-8G6T1: a refusal and the card keep their state, cause and remedy.
- R-A7PQ3, R-YFKMM, R-CNTV1, R-CWJ7Q, R-31EF2, R-EC0HD: checks of a container host keep their results.
- R-5MTN3: `SshQuestion` stays one shared type.
- R-0GZCQ, R-8VFFN, R-3EAYV: actionable errors, the supported SSH client, bash and zsh.
- R-48XTJ, R-7NVTN, R-R73TB: no provider branches in shared code, no start-up sweep, no blanket mapping of errors.
- R-SMCM7, R-F64VS, R-4DGJ9: a change to a confirmed rule gets a history line (below) and its detail rules follow.

### Must change

**R-CGPVE**, `crates/farhelm-helm/src/manager/INTERNALS.md`, PR 1. Follows from the outcome ("extend the deadline to at
least the ordinary connection timeout from that moment").

- Current summary: "SSH preflight has its own 20-second deadline, replaced by two minutes per SSH question; expiry after
  a question ends the attempt and stops automatic retries."
- Proposed summary: "SSH preflight has its own deadline (20 seconds for sessions, 15 for setup), replaced by two minutes
  per SSH question; after an answer, SSH has at least that ordinary time again. Expiry after a question ends the attempt
  and stops automatic retries."
- Current detail: "An interactive SSH preflight's 20-second deadline is its own. Each SSH question replaces it with two
  minutes for the user's answer. Expiry before any question is an ordinary connection failure."
- Proposed detail: "An interactive SSH preflight's deadline is its own: 20 seconds for the sessions connection, 15 for
  the setup connection. Each SSH question or notice replaces it with two minutes. Once the answer is sent, or a notice
  ends while SSH goes on, SSH has at least that ordinary time again, or what is left of the two minutes if that is
  longer. Expiry before any question or notice is an ordinary connection failure."

**R-07TAA**, `crates/farhelm-helm/src/client/CONTRACT.md`, PR 2. Follows from the outcome ("Raise the stated minimum in
both rules to match the supported systems and add the three overrides").

- Current summary: "Every ssh invocation carries `-o` overrides for agent, X11 and port forwarding, `RemoteCommand`,
  `RequestTTY` and `PermitLocalCommand` that win over the user's config (OpenSSH 7.6 floor; newer keywords are left
  alone)."
- Proposed summary: "Every ssh invocation carries `-o` overrides for agent, X11 and port forwarding, `RemoteCommand`,
  `RequestTTY`, `PermitLocalCommand`, `SessionType`, `StdinNull` and `ForkAfterAuthentication` that win over the user's
  config; the minimum OpenSSH is the supported client's (R-8VFFN)."
- Current detail: "Beyond R-R70J7 (the config governs only reaching and authenticating to the host): every ssh
  invocation carries `-o` overrides (`CONNECTION_OVERRIDES` in `crates/farhelm-helm/src/ssh.rs`) for agent, X11 and port
  forwarding, `RemoteCommand`, `RequestTTY` and `PermitLocalCommand`, which win over the config file. They set an
  OpenSSH 7.6 floor on the helm machine. Settings whose override keywords are newer (`SessionType`, `StdinNull`,
  `ForkAfterAuthentication`, all 8.7) are left alone rather than break older ssh. `ClearAllForwardings` leaves ProxyJump
  working, because the jump runs as its own `ssh -W` child; that was checked with a real connection through a jump on
  localhost."
- Proposed detail: "Beyond R-R70J7 (the config governs only reaching and authenticating to the host): every ssh
  invocation carries `-o` overrides (`CONNECTION_OVERRIDES` in `crates/farhelm-helm/src/ssh.rs`) for agent, X11 and port
  forwarding, `RemoteCommand`, `RequestTTY`, `PermitLocalCommand`, `SessionType`, `StdinNull` and
  `ForkAfterAuthentication`, which win over the config file. The last three keep a config written for a tunnel from
  cutting Farhelm off from its remote command. An unknown `-o` keyword is fatal to ssh, so an override may use only
  keywords every supported client has (R-8VFFN). `ClearAllForwardings` leaves ProxyJump working, because the jump runs
  as its own `ssh -W` child; that was checked with a real connection through a jump on localhost."

**R-R70J7**, `CONTRACT/security.md`, PR 2. Follows from the outcome ("add the three overrides"). The maintainer
confirmed this rule on 2026-10-01; its list of overridden settings grows and its purpose stays.

- The summary stays.
- Current detail: "The user's SSH config governs reaching and authenticating to the host (keys, the ssh agent for
  authentication, ProxyJump, Match blocks), not what rides Farhelm's connections. Whatever the config says, Farhelm's
  own ssh connections (the supervisor connection and every provisioning step alike) disable SSH agent, X11 and port
  forwarding, and override the settings that would replace or wrap Farhelm's own remote command: a `RemoteCommand`, a
  forced terminal, and a `LocalCommand`. A remote host therefore cannot reach the helm machine's ssh agent, display or
  local ports through SSH forwarding on a connection that stays up around the clock."
- Proposed detail: "The user's SSH config governs reaching and authenticating to the host (keys, the ssh agent for
  authentication, ProxyJump, Match blocks), not what rides Farhelm's connections. Whatever the config says, Farhelm's
  own ssh connections (the supervisor connection and every provisioning step alike) disable SSH agent, X11 and port
  forwarding, and override the settings that would replace, wrap or cut off Farhelm's own remote command: a
  `RemoteCommand`, a forced terminal, a `LocalCommand`, and `SessionType`, `StdinNull` and `ForkAfterAuthentication`. A
  remote host therefore cannot reach the helm machine's ssh agent, display or local ports through SSH forwarding on a
  connection that stays up around the clock."

**R-VBQB6**, `crates/farhelm-helm/src/tensorlake/INTERNALS.md`, PR 2. Follows from the outcome (same sentence). New
title, for "The OpenSSH 7.6 floor": "The key-type option's spelling".

- Current summary: "The key-type option uses the older spelling to keep the OpenSSH 7.6 floor; on 7.6 to 7.9 the
  provider value prints a harmless `dlopen none failed` (accepted)."
- Proposed summary: "The key-type option uses the older spelling `PubkeyAcceptedKeyTypes`, which every supported OpenSSH
  client (R-8VFFN) accepts."
- Current detail: "`PubkeyAcceptedKeyTypes` works on the supported OpenSSH 7.6 floor and remains an alias on newer
  clients. The type filter excludes those versions' RSA-only token keys.

  Accepted gap: OpenSSH 7.6 to 7.9 treats the provider value as a library name and emits a nonfatal `dlopen none failed`
  diagnostic."
- Proposed detail: "`PubkeyAcceptedKeyTypes` is an alias of `PubkeyAcceptedAlgorithms` on every supported client
  (R-8VFFN)."

**R-M3X3G**, `crates/farhelm-helm/src/tensorlake/CONTRACT.md`, PR 2. Follows from the outcome: with the minimum raised,
"supported older OpenSSH versions" names clients that are no longer supported. Only the word "supported" goes. What is
refused stays the same.

- The summary stays.
- Current detail: "Paths are quoted for ssh_config. Tensorlake access, for builders and hosts alike, refuses a state
  directory whose path contains `%`, `"` or `\`, which supported older OpenSSH versions cannot carry safely, or `${`,
  which OpenSSH expands in these options even inside quotes and has no escape for. The message names the path and asks
  the user to move the helm's state directory. The Tensorlake directory both builders and hosts use is computed in one
  place (`tensorlake::tensorlake_dir`)."
- Proposed detail: "Paths are quoted for ssh_config. Tensorlake access, for builders and hosts alike, refuses a state
  directory whose path contains `%`, `"` or `\`, which older OpenSSH versions cannot carry safely, or `${`, which
  OpenSSH expands in these options even inside quotes and has no escape for. The message names the path and asks the
  user to move the helm's state directory. The Tensorlake directory both builders and hosts use is computed in one place
  (`tensorlake::tensorlake_dir`)."

**R-REZPK**, `CONTRACT/hosts-connection.md`, PR 4. The notice and its longer time follow from the outcome ("show it as a
notice like the existing security-key one, and allow the longer question time"). The maintainer accepted the gap on
2026-12-24 (`browser-check-link-trust`). The maintainer confirmed this rule on 2026-09-07.

- Current summary: "Session sign-in can ask for a verification code, password, key passphrase or unknown host key's
  confirmation through OpenSSH's askpass, and show a security-key notice; Tensorlake never prompts."
- Proposed summary: "Sign-in for sessions or setup can ask for a verification code, password, key passphrase or unknown
  host key's confirmation through OpenSSH's askpass, and show a security-key notice or the link when Tailscale wants a
  browser check; Tensorlake never prompts."
- Current detail: "The security-key presence notice appears when OpenSSH can show it. Tensorlake uses Farhelm's key
  without prompting."
- Proposed detail: "The security-key presence notice appears when OpenSSH can show it. Tensorlake uses Farhelm's key
  without prompting.

  Tailscale's own SSH server can want the user to confirm a connection in the browser. It sends a link and waits. When
  SSH prints an address starting with `https://login.tailscale.com/` during sign-in to an ordinary SSH host, Farhelm
  shows it as a notice with the whole address, **Open link** and **Cancel**, and opens it only when the user presses
  **Open link**. No other address is offered. The notice has a question's two minutes and counts as a question for
  R-K0SBY: if it is cancelled or expires, or sign-in fails after it, the host waits for an explicit retry. It closes
  when SSH asks something else or ends.

  Accepted gaps: Farhelm cannot tell a connection check from another Tailscale link, such as one that adds a device to
  the user's network, so the notice says that the host sent the link and asks the user to approve only a check of this
  SSH connection. Links at other addresses, such as a self-hosted control server's, are not recognized."

**R-9RGY3**, `crates/farhelm-helm/src/client/CONTRACT.md`, PR 4. Records the planner's decision on `LogLevel=INFO`,
which the notice depends on. No guarantee changes.

- The summary stays.
- Current detail: "Beyond R-REZPK (session sign-in asks its questions through OpenSSH askpass): the sessions actor
  checks for a live shared socket before dialing. With no master on an ordinary SSH host, it starts an interactive
  client in its own process group, with `ControlMaster=auto`, `SSH_ASKPASS_REQUIRE=force` and one password attempt; a
  short remote command leaves the authenticated master behind. Other clients keep `BatchMode=yes`."
- Proposed detail: "Beyond R-REZPK (session sign-in asks its questions through OpenSSH askpass): the sessions actor
  checks for a live shared socket before dialing. With no master on an ordinary SSH host, it starts an interactive
  client in its own process group, with `ControlMaster=auto`, `SSH_ASKPASS_REQUIRE=force`, one password attempt and
  `LogLevel=INFO`; a short remote command leaves the authenticated master behind. The log level overrides the user's
  config, for sessions and setup alike, because a quieter one would hide Tailscale's browser-check link (R-REZPK). Other
  clients keep `BatchMode=yes`."

**R-DCCVX**, `crates/farhelm-helm/src/tensorlake/INTERNALS.md`, PR 4. Wording only. The rule claims more than
Tensorlake: commands to a container host set `LogLevel=ERROR` too (`access.rs`, `environment/podman_probe.rs`), and
other sign-ins now set `INFO`. New title, for "LogLevel only for builders": "LogLevel=ERROR only for Tensorlake's
builder".

- Current summary: "Only the builder adds `LogLevel=ERROR`; host connections leave it out so ssh's stderr tail keeps the
  server's disconnect reason."
- Proposed summary: "For Tensorlake, only the builder adds `LogLevel=ERROR`; connections to sandbox hosts leave it out
  so ssh's stderr tail keeps the server's disconnect reason."
- Current detail: "`LogLevel=ERROR` drops the gateway's login banner from every builder command's stderr.

  OpenSSH logs the server's disconnect reason below `ERROR`. Host connections keep that evidence for diagnosis. R-SGMFC
  limits what reaches the user."
- Proposed detail: "`LogLevel=ERROR` drops the gateway's login banner from every builder command's stderr.

  OpenSSH logs the server's disconnect reason below `ERROR`. Connections to sandbox hosts keep that evidence for
  diagnosis. R-SGMFC limits what reaches the user."

**R-SGMFC**, `crates/farhelm-helm/src/client/CONTRACT.md`, PR 4. Follows from the outcome (it names this rule).

- Current summary: "Failure display shows at most 128 raw bytes per stderr line, then the bounded control-escaped
  normalization; live Connecting detail never shows the attempt's stderr."
- Proposed summary: "Failure display shows at most 128 raw bytes per stderr line, then the bounded control-escaped
  normalization; live Connecting detail never shows the attempt's stderr, whose only part shown while SSH runs is
  Tailscale's browser-check link, in the sign-in notice (R-REZPK)."
- Current detail: "Failure display uses at most 128 raw bytes per stderr line, followed by the existing bounded,
  control-escaped normalization of the assembled diagnostic. Live Connecting detail carries only the closed stage
  vocabulary, never the current attempt's stderr."
- Proposed detail: "Failure display uses at most 128 raw bytes per stderr line, followed by the existing bounded,
  control-escaped normalization of the assembled diagnostic. Live Connecting detail carries only the closed stage
  vocabulary, never the current attempt's stderr. While SSH still runs, the one thing taken from its stderr for display
  is Tailscale's browser-check link, which goes into the sign-in notice (R-REZPK)."

**R-HG9BC**, `CONTRACT/hosts-connection.md`, PR 5. Follows from the outcome ("Resolve the machine once at confirmation
and use it for every step, reusing what Uninstall does"). New title, for "A Tailscale host's Uninstall checks its peer":
"Confirmed work on a Tailscale host checks its peer".

- Current summary: "Uninstall of a Tailscale host with an unchanged destination verifies at confirmation that Tailscale
  still identifies the same peer, and uses that peer throughout the run."
- Proposed summary: "Setup, Update and Uninstall of a Tailscale host with an unchanged destination verify at
  confirmation that Tailscale still identifies the same peer, and use that peer for every step except the sessions
  connection that ends a Setup or Update, which is checked afterwards."
- Current detail: "The run keeps that peer's address, advertised SSH keys and connection policy for its checks and
  removals. This narrows R-MXNY1.

  Why: the same name can come to resolve to another machine."
- Proposed detail: "The run keeps that peer's address, advertised SSH keys and connection policy for its checks,
  installation and removals. An automatic Update makes the same check when its run starts. If any of these changed since
  the plan was made, the run stops before it changes anything on the machine, and a new plan is needed; a host being
  added stays in the list. Setup and Update end by waiting for the host's sessions connection, which finds the peer for
  itself. If that connection does not match them, the run fails and says so. Accepted gap: the entry then stays
  connected to the machine it reached, and a host set up for the first time has recorded that machine's identity. This
  narrows R-MXNY1.

  Why: the same name can come to resolve to another machine."

**R-MXNY1**, `CONTRACT/hosts-connection.md`, PR 5. Follows from the outcome (same sentence). The maintainer confirmed
this rule on 2026-10-10; the Decision adds to its exceptions.

- The summary stays.
- Current detail: "Correcting an entry's destination, or adopting a new identity for it, changes the machine or
  installation behind the entry, not which host it is to the user; a user who wants a different host replaces the entry
  instead. An operation still in flight when the destination changes or a new identity is adopted (an approved stop,
  restart, rename, create or clone, an "Always allow" answer, a change to the setting for running `farhelm` commands
  without asking, a confirmed uninstall) may be carried out against the entry's new machine, and Farhelm adds no check
  of the installation identity to prevent that.

  Exceptions: agent host edits and removals (R-N4JZD), a Tailscale host's Uninstall (R-HG9BC), and an ordinary SSH
  host's credential choices and outbound tunnels. Saving either checks the identity the user saw, and adopting a new
  identity resets both (R-NQMYN)."
- Proposed detail: "Correcting an entry's destination, or adopting a new identity for it, changes the machine or
  installation behind the entry, not which host it is to the user; a user who wants a different host replaces the entry
  instead. An operation still in flight when the destination changes or a new identity is adopted (an approved stop,
  restart, rename, create or clone, an "Always allow" answer, a change to the setting for running `farhelm` commands
  without asking, a confirmed uninstall) may be carried out against the entry's new machine, and Farhelm adds no check
  of the installation identity to prevent that.

  Exceptions: agent host edits and removals (R-N4JZD), a Tailscale host's setup, Update and Uninstall (R-HG9BC), and an
  ordinary SSH host's credential choices and outbound tunnels. Saving either checks the identity the user saw, and
  adopting a new identity resets both (R-NQMYN)."

**R-4B4CD**, `crates/farhelm-helm/src/client/CONTRACT.md`, PR 5. Follows from the outcome: a confirmed run no longer
resolves the peer at each step.

- Current summary: "With Tailscale on, each SSH boundary resolves the peer with a bounded local
  `tailscale status --json` and reaches userspace peers via `tailscale nc` (falling back to
  `~/Applications/Tailscale.app/Contents/MacOS/Tailscale` then `/Applications/Tailscale.app/Contents/MacOS/Tailscale` on
  macOS and unconditionally setting `TAILSCALE_BE_CLI=1` on every Tailscale child), and OpenSSH verifies the host key
  against a private known-hosts snapshot under the helm's state directory."
- Proposed summary: "With Tailscale on, each SSH boundary resolves the peer with a bounded local
  `tailscale status --json` (planning a setup, Update or Uninstall prepares it once for its commands, and confirmation
  once for the run's, R-HG9BC) and reaches userspace peers via `tailscale nc` (falling back to
  `~/Applications/Tailscale.app/Contents/MacOS/Tailscale` then `/Applications/Tailscale.app/Contents/MacOS/Tailscale` on
  macOS and unconditionally setting `TAILSCALE_BE_CLI=1` on every Tailscale child), and OpenSSH verifies the host key
  against a private known-hosts snapshot under the helm's state directory."
- Current detail: "Beyond R-8NGCK and R-FQ3VN (the helm resolves a Tailscale host through Tailscale on its own machine
  and checks its key against Tailscale's advertised keys): enabling the bit makes each SSH boundary prepare its access
  from a bounded local `tailscale status --json` request. Discovery checks `PATH` for `tailscale` and, on macOS, falls
  back to `~/Applications/Tailscale.app/Contents/MacOS/Tailscale` (when `HOME` is set to a non-empty absolute path) and
  then `/Applications/Tailscale.app/Contents/MacOS/Tailscale`, matching Apple's standard user-before-local Applications
  domain precedence. OpenSSH receives the resolved address and verifies the host key against an immutable, private
  known-hosts snapshot under the helm's state directory. OpenSSH still reads its config for credentials and ports. In
  Tailscale's userspace networking mode, OpenSSH reaches the peer through `tailscale nc`. Every Tailscale child
  invocation (`status --json` and `nc`) unconditionally sets `TAILSCALE_BE_CLI=1`, regardless of whether the executable
  came from `PATH` or the macOS app-bundle fallback and independent of login-shell `PATH` discovery, so a unified macOS
  `Tailscale.app` binary runs in CLI mode without a wrapper or terminal variables."
- Proposed detail: "Beyond R-8NGCK and R-FQ3VN (the helm resolves a Tailscale host through Tailscale on its own machine
  and checks its key against Tailscale's advertised keys): enabling the bit makes each SSH boundary prepare its access
  from a bounded local `tailscale status --json` request. Setup, Update and Uninstall are the exception. Planning
  prepares the access once for its own commands, and confirmation prepares it once more for all of the run's (R-HG9BC).
  A sign-in that planning starts, and the sessions connection that ends a setup or Update, still prepare their own.
  Discovery checks `PATH` for `tailscale` and, on macOS, falls back to
  `~/Applications/Tailscale.app/Contents/MacOS/Tailscale` (when `HOME` is set to a non-empty absolute path) and then
  `/Applications/Tailscale.app/Contents/MacOS/Tailscale`, matching Apple's standard user-before-local Applications
  domain precedence. OpenSSH receives the resolved address and verifies the host key against an immutable, private
  known-hosts snapshot under the helm's state directory. OpenSSH still reads its config for credentials and ports. In
  Tailscale's userspace networking mode, OpenSSH reaches the peer through `tailscale nc`. Every Tailscale child
  invocation (`status --json` and `nc`) unconditionally sets `TAILSCALE_BE_CLI=1`, regardless of whether the executable
  came from `PATH` or the macOS app-bundle fallback and independent of login-shell `PATH` discovery, so a unified macOS
  `Tailscale.app` binary runs in CLI mode without a wrapper or terminal variables."

**R-NDRWS**, `crates/farhelm-helm/src/provisioning/CONTRACT.md`, PR 6. Follows from the outcome ("Run the check only
when the new host has no name of its own, and run it up front for unnamed ones").

- Current summary: "With the Add marker, the helm refuses an existing destination or an alias equal to any display name,
  at three points (list in detail)."
- Proposed summary: "With the Add marker, the helm refuses an existing destination, an alias equal to any display name,
  or, for a new host without an alias, a destination equal to another host's alias, at three points (list in detail)."
- Current detail: "Beyond R-0JSSM (adding an existing destination is refused, naming that entry, before anything
  contacts the destination): with the Add dialog marker, the alias must pass the alias syntax rules, and the helm
  refuses a destination that already has a row (naming that row's display name) or an alias equal to any host's current
  display name. It checks at three points: a read before the probe contacts ssh; again when a pending setup confirmation
  is confirmed, before the run claims the host; and inside the registration transaction, which is the only race-free
  check and writes the alias together with the new row."
- Proposed detail: "Beyond R-0JSSM (adding an existing destination is refused, naming that entry, before anything
  contacts the destination): with the Add dialog marker, the alias must pass the alias syntax rules, and the helm
  refuses a destination that already has a row (naming that row's display name), an alias equal to any host's current
  display name, or, for a new host without an alias, a destination equal to another host's alias or to the unaliased
  local host's name. It checks at three points: a read before the probe contacts ssh; again when a pending setup
  confirmation is confirmed, before the run claims the host; and inside the registration transaction, which is the only
  race-free check and writes the alias together with the new row."

**R-SD8RV**, `CONTRACT/hosts-connection.md`, PR 7. The outcome says to "decide separately whether to accept SSH's own
words"; the maintainer accepted them on 2026-12-24 (`ssh-words-behind-alias`). The other places that show the
destination, and SSH's sign-in questions, record what other rules and the app already do.

- Current summary: "A host's optional alias replaces its destination everywhere except host details; aliases are unique
  among host display names, and the local host may have one."
- Proposed summary: "A host's optional alias replaces its destination as the host's name everywhere; the destination
  still shows in host details, where a rule shows it on purpose, and in what SSH or Tailscale reports (list in detail).
  Aliases are unique among host display names, and the local host may have one."
- Current detail: "The host details view keeps the real destination visible."
- Proposed detail: "The host details view keeps the real destination visible. So do the failed command that Hosts shows
  and copies (R-H3RQE), the rail avatar's hover (R-TNNA4), the plan shown before setup, Update or Uninstall, and the
  approval card for an agent's host edit or removal (R-N4JZD).

  Accepted gap: what SSH itself prints can name the address. That covers its sign-in questions and its error text, also
  on the card over a session and in a refusal an agent gets. When a Tailscale name matches several machines, Farhelm's
  error names candidates in the same places, because the user has to pick one. The limits on that text stay: it is
  bounded and escaped (R-SGMFC, R-07RYQ), and text printed after a sign-in question never reaches an agent (R-9AFPY).
  Farhelm's version-mismatch sentence and its sentences about the host a container runs on use the alias."

History lines in `spec-lore/HISTORY.md`, dated 2026-12-24, each naming its outcome file as the source:

- PR 2, "Security" (R-R70J7): added `SessionType`, `StdinNull` and `ForkAfterAuthentication` to the settings that
  Farhelm overrides.
- PR 4, "Hosts and host entries" (R-REZPK): the maintainer decided that adding, updating, removing and resuming a host
  never leave the user stuck. A host can send any Tailscale link, and the maintainer decided that Farhelm shows it and
  says that the host sent it.
- PR 5, "Hosts and host entries" (R-MXNY1, R-HG9BC): the maintainer decided to fix the cases where Farhelm acts on a
  machine it did not check. Setup and Update of a Tailscale host now stay on the peer checked at confirmation, as
  Uninstall does, which adds to R-MXNY1's exceptions.
- PR 7, "Hosts and host entries" (R-SD8RV): the maintainer accepted that SSH's own words, and the names suggested for an
  ambiguous Tailscale name, can show the address of a host that has an alias, also to agents.

### Concerns

- R-3BX7G: no. Nothing changes between helm and supervisor.
- R-6D400: no. Terminal and agent hosts are not touched.
- R-RDJKN: no. Nothing is fetched from Farhelm's sites.
- R-ZM4W8: no. No stored data changes. A browser check that was cancelled or expired uses the existing stored wait.
- R-QMPWJ: no. No session or launch is involved.
- R-C5698: no. The installed files and the installer stay.
- Does it change what an older or newer component sees? No. `SshQuestion` gets an optional field, but only the app and
  the helm inside it exchange it. No fixture pins it.
- Does it change what survives a restart? No.
- Does it change the installer's or updater's layout, the Mac bundle, or the release site? No.
- Does it change the CLI agents are taught, or what an agent sees? Yes, in PR 7: a refusal names an aliased host by its
  alias. R-85V5V, R-SD8RV and R-9AFPY were opened.
- Does it add an outbound connection, a credential flow, a trust decision or a destructive action? Yes. PR 4 offers a
  link that a host sent (R-REZPK, R-BN9KY, R-07RYQ, R-V3N05). PR 5 adds a refusal when the machine changed (R-HG9BC,
  R-FQ3VN). The app itself makes no new connection; the user's browser does.
- Does it add a per-harness or per-provider branch outside the named places? No.

## Release note

No release note needed.

## Decisions

### 2026-12-25: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-25 (claim e5be36).
>
> ### What is done
>
> This plan is about signing in to remote hosts over SSH. Ten review findings described cases where a sign-in, or the
> work right after it, failed without need, acted on the wrong machine or gave an unhelpful reason. For example, Farhelm
> hid the link Tailscale sends when it wants you to confirm a connection in the browser, so the sign-in timed out. And
> setup or Update of a Tailscale host could end up working on two machines when the host's name moved. On 2026-12-24 you
> decided to fix these, to show the Tailscale link and say that the host sent it, and you approved the new rule texts.
>
> All of it is built, in eight draft pull requests: [#6334](https://github.com/scode/farhelm/pull/6334/changes),
> [#6335](https://github.com/scode/farhelm/pull/6335/changes),
> [#6345](https://github.com/scode/farhelm/pull/6345/changes),
> [#6346](https://github.com/scode/farhelm/pull/6346/changes),
> [#6347](https://github.com/scode/farhelm/pull/6347/changes),
> [#6348](https://github.com/scode/farhelm/pull/6348/changes),
> [#6349](https://github.com/scode/farhelm/pull/6349/changes) and
> [#6350](https://github.com/scode/farhelm/pull/6350/changes). The tests pass, and the code reviews and the
> spec-compliance review are finished. The delivery report is written.
>
> ### What is missing
>
> Every plan that changes text a user sees gets one last review of that wording. The repository's rules allow only one
> reviewer for it, Gemini Neon through the Antigravity command line tool, and forbid a substitute. That tool is signed
> out on the machine this plan ran on, and signing in needs your account. So nobody has done that review for these
> texts:
>
> - The sign-in dialog when Tailscale wants a browser check: "The host sent a Tailscale link and is waiting. Approve it
>   only if Tailscale asks about this SSH connection." Below it are the link, **Cancel** and a new button **Open link**
>   with the hover help "Open this link in your browser".
> - When a sign-in gave up waiting behind another one: "Another SSH sign-in to this computer has not finished. If it is
>   asking you something, answer or cancel that first, then try again."
> - When the way Tailscale reaches a host changed after its plan was shown and before the work started: "How Tailscale
>   reaches this host changed after the plan was made: its address, its SSH keys or the network path. It may be another
>   machine." followed by "Run setup again." or "Choose Update again."
> - When setup or Update worked on one machine and the connection for sessions reached another: "The sessions connection
>   doesn't match the Tailscale address, SSH keys and network path checked for this run, so it may have reached another
>   machine. Check the host's destination, then reconnect it."
> - The messages about a host with another Farhelm version, and about the host a container runs on, now name the host by
>   its alias. Their sentences are unchanged.
> - When Farhelm's own data folder has a character in its path that SSH can't handle, the error says "older OpenSSH
>   versions cannot use safely" instead of "supported OpenSSH versions cannot use safely".
>
> ### The question
>
> How should the wording review be settled?
>
> 1. **Run the review on a machine where Antigravity is signed in, and give its findings in the answer.** The review
>    covers the whole stack, commits `744d216cf..afa9c1883`. Its prompt is ready in this plan's record
>    (`plan/ssh-sign-in-completes`, among the notes). Earlier plans that stopped for the same reason were settled this
>    way, on the machine of the agent that lands the plans. The next agent to take this plan applies the findings and
>    delivers. This needs nothing from you as long as that machine is still signed in. Otherwise it costs you one
>    sign-in to Antigravity, on that machine or on the one this plan ran on.
> 2. **Accept the wording as it is above, as an exception to that rule for this plan only.** The next agent delivers
>    without the review, and the report says so. The risk is small: the texts can be reworded later. The one that
>    matters most is the browser check, because it is what keeps you from approving a link meant for something else. You
>    approved what it has to say on 2026-12-24, but not this exact sentence.
>
> Recommendation: the first. If no machine is signed in and that can't change for a while, the second is reasonable,
> because these fixes let sign-ins succeed that fail today, and shouldn't wait long for wording.

The maintainer's answer:

The landing monitor answered this block on the maintainer's behalf, under `plans/.agents/landing.md`, "Answering
blocks". If the maintainer later decides differently, that is a follow-up, not a reason to stop this plan.

**The answer is the first option. The wording review is done, so nobody has to sign in for this plan, and nothing is
waived.** The landing monitor's machine is signed in to Antigravity. The monitor ran the review there as
`.agents/user-facing-text-review.md` requires: on `gemini-4-neon` at `high` effort, over the whole stack as pushed
(`744d216cf..afa9c1883`, #6334, #6335 and #6345 to #6350). Its findings follow in full. Treat them like the findings of
a review you ran yourself: take what is right, keep the meaning, and say in the report which ones you took and who ran
the review.

- Don't run the review again, unless you change user-visible wording beyond these findings. If you have to and
  Antigravity is signed out where you are, block again and name the changed sentences.
- The first finding says "this host". Sign-ins wait for each other when they share an SSH connection, so the sign-in in
  the way can belong to another entry for the same machine. Take the plainer words, but don't say that the other sign-in
  is this entry's. The sentence must not say that a prompt is open, because the other sign-in can be finishing after its
  answer.
- The second, third and fourth findings name controls. Before you take a name, check in the app's code that the control
  is there in the state in which the message shows: **Re-run** after a setup that failed, **Update** after an update
  that failed, and **Retry** on a host that may be connected. If it is not there, name one that is. For the fourth, what
  the user has to do is to correct the destination and connect again.
- Uninstall has a sentence of its own for a changed Tailscale peer. The user does see a plan there, so its words can
  stay.
- The fifth finding changes a line that this plan only touches. Take it if every place that shows the line shows it by
  itself. If one puts it inside another sentence, leave it and say so in the report.
- Where a rule, a test, a changelog draft or a reference picture quotes a sentence you change, change it too. The rules'
  meaning stays as it is.
- Then rerun the tests that quote the messages and deliver.

### Findings

1. **Location**: `crates/farhelm-helm/src/ssh_sign_in.rs:29-30` (`Add host` error line; `Hosts` connection, setup,
   update, and uninstall failure details)
   - **Before**:
     `"Another SSH sign-in to this computer has not finished. If it is asking you something, answer or cancel that first, then try again."`
   - **After**:
     `"Another SSH sign-in to this host hasn't finished. If a sign-in prompt is open, finish or cancel it first, then try again."`
   - **Why**: Uses `"this computer"` (which Farhelm uses for the user's local machine) instead of settled `"host"`
     (`website/EDITORIAL_RULES.md`, "Vocabulary"), personifies the sign-in (`"If it is asking you something"`), and says
     `"answer"` where the open prompt may be a security-key touch or Tailscale browser check rather than a text
     question.

2. **Location**: `crates/farhelm-helm/src/provisioning/service.rs:4690-4696` (`Hosts` -> failed `Host setup` run message
   and progress card)
   - **Before**:
     `"How Tailscale reaches this host changed after the plan was made: its address, its SSH keys or the network path. It may be another machine. Run setup again."`
   - **After**:
     `"Tailscale's address, SSH keys, or network path for this host changed after Farhelm checked it, so it may be another machine. Choose Re-run to run setup again."`
   - **Why**: Surface accuracy and clarity — this failure only appears on an already-listed host in Hosts, where the
     menu item is **Re-run** (not `"Run setup"`), and `"after Farhelm checked it"` stays accurate when
     `"Set up new hosts without asking"` skips the confirmation dialog while trimming the clunky
     `"How Tailscale reaches..."` lead-in.

3. **Location**: `crates/farhelm-helm/src/provisioning/service.rs:4691-4696` (`Hosts` -> failed manual or automatic
   `Host update` run message and progress card)
   - **Before**:
     `"How Tailscale reaches this host changed after the plan was made: its address, its SSH keys or the network path. It may be another machine. Choose Update again."`
   - **After**:
     `"Tailscale's address, SSH keys, or network path for this host changed after Farhelm checked it, so it may be another machine. Choose Update to try again."`
   - **Why**: Surface accuracy — Update never shows a plan to the user (`R-WXT75`), so `"after the plan was made"`
     exposes an internal two-step flow, and `"Choose Update again"` doesn't fit an automatic update the user never
     initiated.

4. **Location**: `crates/farhelm-helm/src/provisioning/service.rs:4674-4675` (`Hosts` -> failed `Host setup` /
   `Host update` run message and progress card)
   - **Before**:
     `"The sessions connection doesn't match the Tailscale address, SSH keys and network path checked for this run, so it may have reached another machine. Check the host's destination, then reconnect it."`
   - **After**:
     `"The connection for sessions doesn't match the Tailscale address, SSH keys, and network path checked for this run, so it may have reached another machine. Check this host's destination in Host settings, then choose Retry to reconnect."`
   - **Why**: Unfollowable advice and spec jargon — there is no `"Reconnect"` control on a host in Hosts (and the host
     can be sitting at green `Connected`), so the user needs to be pointed to **Host settings** and **Retry** (matching
     sibling remedies), and `"sessions connection"` is spec jargon (`"For sessions"` is the UI wording).

5. **Location**: `crates/farhelm-helm/src/provisioning/service.rs:2467-2474` (`Add host` error line; `Hosts` refusal
   dialog and failed run message)
   - **Before**: `"preparing Tailscale {action} access"` (with `action` as `"setup"`, `"Update"`, or `"uninstall"`,
     rendered standalone as `"preparing Tailscale {action} access: {error}"`)
   - **After**: `"Couldn't prepare Tailscale access for {action}"` (with `action` as `"setup"`, `"update"`, or
     `"uninstall"`)
   - **Why**: Composed-string hygiene — every caller surfaces this error standalone, producing a lowercase standalone
     sentence with inconsistent mid-sentence capitalization (`"Update"` vs `"setup"` and `"uninstall"`).

6. **Location**: `crates/farhelm-helm/src/ssh.rs:497-498` (`Hosts` connection / setup / Tensorlake builder failure
   detail)
   - **Before**:
     `"path {raw} contains {character:?}, which older OpenSSH versions cannot use safely in their {keyword} option; move Farhelm's state directory (--state-dir) to a path without it"`
   - **After**:
     `"path {raw} contains {character:?}, which Farhelm can't pass safely to ssh's {keyword} option. Move Farhelm's state folder (--state-dir) to a path without it."`
   - **Why**: Blaming `"older OpenSSH versions"` repeats an internal historical rationale (`website/EDITORIAL_RULES.md`,
     "Rules from feedback") and misleads users on modern OpenSSH because Farhelm refuses these characters
     unconditionally; also replaces `"directory"` with settled `"folder"` and splits the semicolon-chained sentence
     (`R-M3X3G` does not quote this wording verbatim).
