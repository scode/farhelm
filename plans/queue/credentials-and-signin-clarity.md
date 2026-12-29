# Clarify offline credential saves, endpoint URL errors, SSH agent forwarding, and second sign-ins

**Executor effort:** Small — two focused PRs spanning `farhelm-proto`, `farhelm-helm`, and `farhelm-gui` that extend
`HostCredentialDelivery`, split `check_base_url` refusal messages, and clarify SSH agent forwarding and the
two-connection sign-in popover, with targeted tests and routine spec updates.

**Dependencies:** Must run after `host-ssh-error-clarity.md` has landed on `main` (`host-ssh-error-clarity.md` updates
`crates/farhelm-proto/src/ui_channel.rs`, `crates/farhelm-helm/src/hosts.rs`, `crates/gui/farhelm-gui/src/hosts/add.rs`,
`crates/gui/farhelm-gui/src/sign_in.rs`, and `R-D1FSJ`).

## Project identity and checkout check

This plan targets GitHub repository `scode/farhelm`. Run it inside the nearest Git worktree or Jujutsu workspace
containing your working directory (a `.git` file counts as a checkout; do not walk past the nearest checkout to an
enclosing one). Before running the resume protocol or writing anything — the working log included — verify that at least
one remote of that nearest checkout points at `scode/farhelm` (comparing host, owner, and repository name across SSH and
HTTPS forms, with or without `.git`). If it does not, stop immediately, write nothing, and report that this goal must
start from a checkout of `scode/farhelm`.

Every repository path in this file is relative to the root of the checkout the executing session runs in.

## Goal and acceptance criteria

Improve four verified credential and SSH sign-in usability rough edges from `efforts/user-experience-tweaks/` (three
other findings in this area — `subscription-sign-in-option-unexplained`, `token-with-space-called-too-long`, and
`security-key-notice-lacks-touch-instruction` — are already fixed on `main`, and Add host's inline sign-in form already
notes the two-connection sign-in):

1. **Distinguish offline host credential saves from unconfirmed deliveries
   (`offline-credential-save-reads-as-fault.md`):**
   - Add `HostCredentialDelivery::Offline` (`"offline"`) in `crates/farhelm-proto/src/ui_channel.rs` (embedded helm–GUI
     channel only; no supervisor wire change), and reword `HostCredentialDelivery::Unconfirmed`'s doc comment so it no
     longer claims an offline host at commit is `Unconfirmed` (citing `R-KRECB`).
   - In `crates/farhelm-helm/src/provisioning/credential_delivery.rs` (`push_host`), return
     `HostCredentialDelivery::Offline` when `record_saved_choices` returns `None` (no live supervisor connection when
     the save committed, so nothing was sent and the next connection delivers it), recording in a local comment why
     `None` translates to `Offline` (`R-R73TB`). Keep `HostCredentialDelivery::Unconfirmed` for interrupted,
     disconnected-mid-delivery, superseded, or skipped deliveries.
   - In `crates/gui/farhelm-gui/src/hosts/settings/credentials.rs`:
     - Map `HostCredentialDelivery::Offline` to a distinct `Saved::Offline` state and render:
       - When `!self.identity_changed`: `"Credentials saved. Farhelm will send them when this host connects."`
       - When `self.identity_changed`: `"Credentials saved. The host was offline, so this save sent nothing."`
         (`outcome_lines` already prints the replaced-host or first-contact explanation beside it, so this line stays
         accurate for both cases, keeps pending/unsent delivery explicit per `R-VJ0D4`, and never promises future
         delivery for a changed installation).
     - Keep `"Credentials saved, but delivery to the host couldn't be confirmed."` for `Saved::Unconfirmed`
       (interrupted, superseded, or skipped deliveries).
     - Add a sentence to `INTRO` explaining offline delivery beforehand (matching `hosts/settings/tunnels.rs`), e.g.
       `"If this host is offline, Farhelm sends the saved credentials the next time it connects."`
   - Update `R-KRECB` (`crates/farhelm-proto/src/gui_api/CONTRACT.md`) in the same PR, preserving all existing promises
     in its final paragraph.

2. **Name the actual fault in endpoint base URL validation refusals (`endpoint-address-refusal-names-wrong-fault.md`):**
   - Keep the set of accepted endpoint base URLs identical (`R-595EX`, `R-CC2S1`; do **not** start accepting underscores
     in host names or otherwise widen `check_tunnel_host`).
   - In `crates/farhelm-proto/src/recipes.rs` (`check_base_url`), split out fixed, non-echoing messages (`&'static str`,
     never quoting user input) for the faults users hit:
     - Empty URL: `"enter a base URL"` (unchanged).
     - Contains whitespace (`url.contains(char::is_whitespace)`):
       `"base URL can't contain spaces, tabs or line breaks"`.
     - Over `BASE_URL_CAP` (2048) bytes, other non-visible ASCII bytes, wrong scheme, query (`?`), fragment (`#`),
       backslash (`\`), or userinfo (`@` in authority): keep `SHAPE`
       (`"use an http or https base URL without credentials, query or fragment"`).
     - Bad host (unclosed `[` or trailing text after `]` in bracketed IPv6, or `!check_tunnel_host(host)` — including
       underscores such as `http://ollama_server:11434/v1` or an empty host):
       `"use a valid host name (letters, digits, dots and hyphens), IPv4 address or bracketed IPv6 address"`.
     - Bad port (empty after `:`, non-digits, `0`, or above `65535`, such as `:114340`):
       `"port must be a whole number from 1 to 65535"`.
   - Keep `crates/farhelm-helm/src/environment/recipes.rs` (`resolve_endpoint`) as defense-in-depth after
     `check_base_url`.

3. **Explain that Farhelm turns SSH agent forwarding off (`ssh-agent-forwarding-off-unsaid.md`):**
   - Keep `CONNECTION_OVERRIDES` (`ForwardAgent=no`) in `crates/farhelm-helm/src/ssh.rs` untouched (`R-R70J7`).
   - In **Add host** (`crates/gui/farhelm-gui/src/hosts/add.rs`, `ssh_fields`), add one concise sentence noting that
     Farhelm disables SSH agent forwarding, so for Git on the host keep an SSH key on the host for Git over SSH or
     choose a GitHub token in **Host settings → Credentials** for `github.com` over HTTPS (`R-AJ5AV`).
   - In **Host settings → Credentials** (`crates/gui/farhelm-gui/src/hosts/settings/credentials.rs`, `GITHUB_HELP`),
     note that Farhelm disables SSH agent forwarding, so choose a GitHub token here for `github.com` over HTTPS or keep
     an SSH key on the host for Git over SSH (`R-AJ5AV`).
   - Update `R-06JRG` (`CONTRACT/session-creation.md`) summary and detail: point the summary to the deliberate
     exceptions in detail (such as no forwarded SSH agent on a remote host) and add no forwarded SSH agent on a remote
     host (`R-R70J7`) to the detail's list of deliberate exceptions to the SSH-and-type test.
   - Leave `website/src/content/docs/docs/get-started/add-a-remote-host.mdx` untouched (`website/AGENTS.md`, "Regular
     changes do not edit docs pages"). Optionally leave a short factual pointer note in `website/docs-notes.d/` noting
     that `add-a-remote-host.mdx` does not yet mention `ForwardAgent=no` (`R-R70J7`).

4. **Explain in the sign-in popover that sessions and setup sign in separately
   (`second-sign-in-question-unexplained.md`):**
   - Leave Add host's existing inline sign-in guidance (`crates/gui/farhelm-gui/src/hosts/add.rs`,
     `"Farhelm signs in once to check and set up the host, then again for sessions."`) in place.
   - Add no helm state and no wire field (`ssh_sign_in.rs` and `SshQuestion` stay untouched).
   - In `crates/gui/farhelm-gui/src/sign_in.rs` (`QuestionPopover`), extend the two saved-address purpose arms on
     `HostSentence::new("ssh-sign-in-purpose")` (preserving assistive-technology exposure per `R-R6TZG`) while leaving
     the `new_address` arm unchanged (`R-17698`):
     - `(None, SshConnectionPurpose::Sessions)`: `"For sessions. Farhelm signs in separately for setup and updates."`
     - `(None, SshConnectionPurpose::Setup)`: `"For setup and updates. Farhelm signs in separately for sessions."`
   - Update `R-D1FSJ` (`CONTRACT/hosts-connection.md`) in the same PR (keeping `host-ssh-error-clarity.md`'s text).

5. **Effort bookkeeping and TODO cleanup:**
   - Remove each resolved finding file under `efforts/user-experience-tweaks/` and its entry (and decrement the section
     count) in `efforts/user-experience-tweaks/INDEX.md` in the PR that resolves it:
     - PR 1: `offline-credential-save-reads-as-fault.md`, `endpoint-address-refusal-names-wrong-fault.md`
     - PR 2: `ssh-agent-forwarding-off-unsaid.md`, `second-sign-in-question-unexplained.md`
   - Remove this plan's `TODO.md` entry in the final code PR (PR 2).

## Decisions already made

- **No grammar relaxation for endpoint URLs:** Keep `check_tunnel_host` and `check_base_url` accepting the exact same
  URLs as today (`R-595EX`, `R-CC2S1`); do not accept underscores in host names. Split out fixed non-echoing messages
  for host, port, and whitespace while keeping over-length and other non-visible ASCII on `SHAPE`.
- **Keep SSH agent forwarding off:** Preserve `ForwardAgent=no` in `crates/farhelm-helm/src/ssh.rs` (`R-R70J7`). Only
  document the behavior in Add host, Host settings → Credentials, and `R-06JRG`'s deliberate-exceptions list.
- **Fixed two-connection copy in the sign-in popover (no helm sign-in history):** Add host's inline sign-in form already
  explains the two connections, and Farhelm always keeps two SSH connections. Extending the two saved-address purpose
  arms in `QuestionPopover` with fixed copy needs no helm state or wire field, works even when both connections prompt
  concurrently, and can never conflict with Wave-1's `"The last sign-in was not accepted."` notice.
- **Execution mode:** No-workhorse mode (settled for Farhelm plans).
- **Per-PR review gate:** Option 4 — a single fresh-context agent with the full general charter below on `gpt-6.3-astra`
  at `medium` reasoning effort (no skill, no swarm), launched natively if available or through
  `$scode-harness-shellout`.
- **Effort brief & docs boundaries:** This is an ordinary code plan. Leave `efforts/user-experience-tweaks.md` untouched
  (leave `Status:`, direction, existing decisions, `## Review of credentials-and-signin-clarity`, and any new TODOs to
  plan review); reassess the effort in the delivery report. Do not edit user-facing docs pages under
  `website/src/content/docs/` or screenshot specs under `scripts/docs-shots/` (`website/AGENTS.md`, "Regular changes do
  not edit docs pages"); add a brief factual pointer note under `website/docs-notes.d/` only if a non-obvious gotcha
  would otherwise be easy to miss from the diff and `CONTRACT/`.

## Implementation outline and requirement sources

### Requirement sources

- **User request & settled triage decisions:** Resolve the four kept `user-experience-tweaks` findings above across two
  clean PRs, following no-workhorse mode and the Option 4 per-PR review gate (`gpt-6.3-astra` at `medium` reasoning
  effort, no skill). Any entries in `## Decisions` take precedence over planner defaults below.
- **Binding repository constraints:**
  - `CONTRACT/global.md`: `R-0GZCQ`, `R-BN9KY`, `R-RCF9H`, `R-KJ5VF`, `R-EF0DR`, `R-D81RN`
  - `INTERNALS.md`: `R-48XTJ`, `R-S6GA7`, `R-R73TB`
  - `CONTRACT/security.md`: `R-R70J7`, `R-07RYQ`, `R-6DKB4`, `R-Q11V7`, `R-GTD84`
  - `CONTRACT/durability-and-upgrades.md`: `R-CC2S1`
  - `CONTRACT/session-creation.md`: `R-06JRG`
  - `CONTRACT/environments-credentials.md`: `R-WTKZZ`, `R-4GJDX`, `R-R7KJH`, `R-CZ971`, `R-GGTZ5`, `R-AJ5AV`, `R-865TB`,
    `R-8SJ0X`, `R-8C32M`, `R-RW2E7`, `R-87W6Z`, `R-CQFT2`, `R-52Y2H`, `R-15CW7`
  - `CONTRACT/environments-recipes.md`: `R-M2496`, `R-Q5RRJ`
  - `CONTRACT/hosts-connection.md`: `R-S63TE`, `R-REZPK`, `R-CVWH9`, `R-K0SBY`, `R-9AFPY`, `R-1DB87`, `R-D1FSJ`,
    `R-Q2R2Z`, `R-17698`, `R-G8CKR`, `R-FDMZZ`, `R-48RSY`, `R-NQMYN`
  - `CONTRACT/hosts-provisioning.md`: `R-8R68W`, `R-NNKM3`, `R-6F85B`
  - `CONTRACT/keyboard-focus.md`: `R-R6TZG`
  - `crates/SHARED/agent-credentials.md`: `R-WPGZ2`, `R-5XH5Y`, `R-EAJ19`
  - `crates/farhelm-proto/CONTRACT.md`: `R-5MTN3`, `R-GHG95`, `R-62WE3`, `R-BHMV9`, `R-595EX`, `R-MV2BV`, `R-EAETN`
  - `crates/farhelm-proto/src/gui_api/CONTRACT.md`: `R-KRECB`, `R-17MA0`
  - `crates/farhelm-helm/src/credentials/CONTRACT.md`: `R-M6FBY`, `R-VGMBW`, `R-HK5RP`, `R-XVWGW`, `R-VWMFB`, `R-GNCXH`,
    `R-TD045`
  - `crates/farhelm-helm/src/store/CONTRACT.md`: `R-XQSR9`
  - `crates/farhelm-helm/src/manager/CONTRACT.md`: `R-MBSGY`
  - `crates/farhelm-helm/src/client/CONTRACT.md`: `R-07TAA`, `R-0NXFM`, `R-9RGY3`, `R-MX1T3`, `R-CGPVE`
  - `crates/gui/farhelm-gui/src/components/CONTRACT.md`: `R-N9C6S`
  - `crates/gui/farhelm-gui/src/store/CONTRACT.md`: `R-67WK1`
  - `crates/gui/farhelm-gui/src/hosts/CONTRACT.md` & `INTERNALS.md`: `R-D7K2G`, `R-VJ0D4`
  - `.agents/spec-compliance-review.md`, "Short UI operations"
  - `AGENTS.md`, "Conventional Commits", "Changelog fragments", "Tests and validation"
  - `.agents/test-evidence.md`, `.agents/validation.md`, `.agents/test-authoring.md`
- **Planner-proposed implementation choices:** Two-PR slicing, adding `HostCredentialDelivery::Offline` directly on the
  embedded helm–GUI channel enum, and extending `QuestionPopover`'s two saved-address purpose arms with fixed text
  rather than adding helm-side sign-in history.

### Existing mechanisms to reuse or generalize

- **`HostCredentialDelivery` (`crates/farhelm-proto/src/ui_channel.rs`):** Extend the existing delivery enum with
  `Offline` alongside `Confirmed`, `Unconfirmed`, and `Failed(String)` so the helm reports "no live connection at
  commit" explicitly instead of collapsing it into `Unconfirmed`, and `HostCredentialsSection` maps it directly onto a
  new `Saved::Offline` status variant.
- **`check_base_url` (`crates/farhelm-proto/src/recipes.rs`):** Split the existing host, port, and whitespace validation
  branches into fixed static messages (`&'static str`) shared automatically by recipes and ordinary SSH hosts via
  `check_credential_selections` (`crates/farhelm-proto/src/credentials.rs`).
- **`QuestionPopover` (`crates/gui/farhelm-gui/src/sign_in.rs`):** Extend the two existing saved-address arms on
  `HostSentence::new("ssh-sign-in-purpose")` rather than adding helm state or wire fields.

### PR slicing (2 PRs)

1. **PR 1 (`plan/credentials-and-signin-clarity/01-offline-credential-save-and-url-errors`) — Offline credential save
   status and specific endpoint URL validation errors**
   - `crates/farhelm-proto/src/ui_channel.rs`: add `HostCredentialDelivery::Offline` (`"offline"`) and reword
     `HostCredentialDelivery::Unconfirmed`'s doc comment so it no longer covers a host that was offline at commit,
     citing `R-KRECB`.
   - `crates/farhelm-helm/src/provisioning/credential_delivery.rs`: in `push_host`, return
     `HostCredentialDelivery::Offline` when `self.record_saved_choices(host, expected.clone())` returns `None`,
     recording in a comment why no live lease/route at commit translates to `Offline` (`R-R73TB`). Keep
     `HostCredentialDelivery::Unconfirmed` for all other unconfirmed paths (lost connection mid-delivery, superseded by
     a later save, or no-op).
   - `crates/gui/farhelm-gui/src/hosts/settings/credentials.rs`: add `Saved::Offline`, map
     `HostCredentialDelivery::Offline` to `Saved::Offline`, render
     `"Credentials saved. Farhelm will send them when this host connects."` when `!self.identity_changed` and
     `"Credentials saved. The host was offline, so this save sent nothing."` when `self.identity_changed` (keeping
     unsent delivery explicit per `R-VJ0D4` and never promising future delivery after an identity change). Keep
     `Saved::Unconfirmed` on `"Credentials saved, but delivery to the host couldn't be confirmed."`. Add a sentence to
     `INTRO` explaining offline delivery before Save.
   - `crates/farhelm-proto/src/recipes.rs`: split `check_base_url` so empty stays `"enter a base URL"`, whitespace
     returns `"base URL can't contain spaces, tabs or line breaks"`, invalid host (`!check_tunnel_host(host)` or
     malformed bracketed IPv6) returns
     `"use a valid host name (letters, digits, dots and hyphens), IPv4 address or bracketed IPv6 address"`, invalid port
     (outside 1..=65535) returns `"port must be a whole number from 1 to 65535"`, and over-length, other non-visible
     ASCII, wrong scheme, query, fragment, backslash, or userinfo stay on `SHAPE`. Keep the accepted URL set unchanged.
   - Spec update: `crates/farhelm-proto/src/gui_api/CONTRACT.md` (`R-KRECB` detail final paragraph, preserving all
     existing promises and existing `enforced_by` entries while adding the two updated GUI offline-save tests per
     `### Must change`).
   - Tests:
     - `crates/farhelm-proto/src/tensorlake/recipes_tests.rs`: test underscore host (`http://ollama_server:11434/v1`),
       empty/malformed bracketed IPv6 host, bad ports (`:114340`, `:0`, `:/v1`, `:abc`), and whitespace, and verify none
       echoes input.
     - `crates/farhelm-helm/src/hosts.rs`
       (`saving_a_disconnected_ssh_hosts_credentials_commits_them_with_no_delivery_failure` and its doc comment citing
       `R-KRECB`) and `crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs` (including updating the three
       `push_host` checks where `record_saved_choices` returns `None` — after the last lease is dropped, after `forget`,
       and with a routeless lease — to expect `Offline`, and the doc comments of
       `slow_ended_and_forgotten_ssh_connections_settle_cleanly` and
       `a_pass_with_no_route_leaves_an_earlier_warning_in_place`, which call those cases unconfirmed): verify offline
       host save returns `Offline` while interrupted/superseded deliveries stay `Unconfirmed`.
     - `crates/gui/farhelm-gui/src/hosts/settings/tests.rs`: update `a_done_save_says_whether_the_host_received_it` and
       `first_contact_before_an_offline_save_reply_keeps_the_confirmation` (and cover replaced-host identity change for
       `HostCredentialDelivery::Offline`) to verify
       `"Credentials saved. Farhelm will send them when this host connects."` when `!self.identity_changed` and
       `"Credentials saved. The host was offline, so this save sent nothing."` when `self.identity_changed` without
       promising future delivery.
   - Remove `efforts/user-experience-tweaks/offline-credential-save-reads-as-fault.md`,
     `efforts/user-experience-tweaks/endpoint-address-refusal-names-wrong-fault.md`, and their entries in
     `efforts/user-experience-tweaks/INDEX.md` (updating the section count). Add changelog fragment.

2. **PR 2 (`plan/credentials-and-signin-clarity/02-ssh-sign-in-and-forwarding-guidance`) — Explain two SSH sign-in
   connections and disabled SSH agent forwarding**
   - `crates/gui/farhelm-gui/src/sign_in.rs`: in `QuestionPopover`, extend the two saved-address purpose arms on
     `HostSentence::new("ssh-sign-in-purpose")` (`R-R6TZG`, `R-N9C6S`):
     - `(None, SshConnectionPurpose::Sessions)` → `"For sessions. Farhelm signs in separately for setup and updates."`
     - `(None, SshConnectionPurpose::Setup)` → `"For setup and updates. Farhelm signs in separately for sessions."`
       Leave the `new_address` arm unchanged (`R-17698`).
   - `crates/gui/farhelm-gui/src/hosts/add.rs` (`ssh_fields`) and
     `crates/gui/farhelm-gui/src/hosts/settings/credentials.rs` (`GITHUB_HELP`): note clearly that Farhelm disables SSH
     agent forwarding, so for Git on the host keep an SSH key on the host for Git over SSH or choose a GitHub token in
     Host settings → Credentials for `github.com` over HTTPS (`R-AJ5AV`). Keep the Add host note to one concise
     sentence, leave Add host's existing inline two-connection sign-in line untouched, and keep
     `crates/farhelm-helm/src/ssh.rs` `CONNECTION_OVERRIDES` untouched (`R-R70J7`).
   - Spec updates: `CONTRACT/hosts-connection.md` (`R-D1FSJ` summary and detail, preserving
     `host-ssh-error-clarity.md`'s text) and `CONTRACT/session-creation.md` (`R-06JRG` summary and detail: point the
     summary to the deliberate exceptions in detail and add `no forwarded SSH agent on a remote host (R-R70J7)` to the
     detail's deliberate exceptions). If `review_feedback_queue/trailing-mac-session-limit-routing.md` is still open
     when PR 2 is written, narrow it in PR 2 to its remaining `crates/farhelm/CONTRACT.md` manifest half (`AGENTS.md`,
     "Flows", Review feedback; `review_feedback_queue/AGENTS.md`).
   - Optional factual pointer note in `website/docs-notes.d/` noting `add-a-remote-host.mdx` omits `ForwardAgent=no`
     (`R-R70J7`); do not edit any page under `website/src/content/docs/`.
   - Tests:
     - `crates/gui/farhelm-gui/src/sign_in/tests.rs`: verify `QuestionPopover` shows the two-connection explanation on
       both `Sessions` and `Setup` saved-address questions and keeps the `new_address` arm unchanged.
   - Update any affected GUI goldens (`scripts/check-gui-goldens.py --update` and `scripts/gui-goldens.py publish` after
     inspecting changed scenes) if sign-in, Add host, or Host settings golden renders change.
   - Remove `efforts/user-experience-tweaks/ssh-agent-forwarding-off-unsaid.md`,
     `efforts/user-experience-tweaks/second-sign-in-question-unexplained.md`, their entries in
     `efforts/user-experience-tweaks/INDEX.md` (updating the section count), and this plan's `TODO.md` entry. Add
     changelog fragment.

### Validation

Follow `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`, and the applicable entries in
`.agents/validation.md` (recording runtime test runs through `python3 scripts/record-test-run.py`, running
`python3 -B scripts/spec-for check`, `python3 releasing/check-changelog.py format`,
`python3 -B scripts/todo-picker.py check`, `dprint check`, and `scripts/check-gui-goldens.py` — updating and publishing
goldens via `scripts/gui-goldens.py publish` if any rendered GUI golden intentionally changed, after inspecting every
changed image). Apply `.agents/test-authoring.md` when authoring or editing tests and supply its full text verbatim to
the independent PR reviewer. Use boats or the SSH test worker when the slot's settings assign them
(`plans/.agents/outside-files.md`, "The maintainer's settings").

## Scope reassessment

Before implementing a substantial departure from the outline above, run a fresh-context review at your own model and
effort with the charter below. Supply the original request, settled decisions, this outline, the current diff, and the
proposed departure (what changed, why it is necessary, and which simpler alternative was ruled out). A new persistent
state store, helm-side sign-in history map, or duplicate mechanism for something the repository already has can signal
such a departure, and so can a generalization the outline did not plan. A close reuse-versus-duplication call within
agreed scope is a routine fork: decide it after the reassessment and log it as `DECISION`. Repeated corrective reviews
of the same component also require reassessing its necessity before another repair round. Give any sub-agents bounded
units within the outline; unapproved new mechanisms are outside their task.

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

## Resume protocol

Right after confirming the checkout identity, invoke the `agent-resumeable` skill with this plan's working log: `log.md`
in the directory `cargo xtask records path plan/credentials-and-signin-clarity` prints
(`plans/.agents/outside-files.md`, "Files outside the repository"; never create a working log beside the checkout). If
`log.md` already exists, read it in full and resume where the previous session left off — cross-checking the log against
VCS state and GitHub's open `plan/credentials-and-signin-clarity/*` PRs (per `plans/.agents/executing.md`, "Executing
one plan", step 7) — rather than starting over. If it does not exist, this is a fresh start.

## Execution mode

Run in **no-workhorse mode**. Do not send any unit of your own decomposition to a weaker model or a lower effort than
your own, and do **not** invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If
`scode-galaxy-brain` is already active when the run starts, this explicit no-workhorse choice is the user's instruction
to stop it.

Same-model sub-agents at your own model and effort are allowed whenever they are likely to finish the work sooner
without costing quality (you may run concurrent writers in separate worktrees or jj workspaces and merge results back,
while keeping ownership of the `jjstack` stack and every PR). The required sub-agents listed in `plans/AGENTS.md`,
"Sub-agents this file requires" — the resume check, Blocked-question and report cold reads, the whole-stack
spec-compliance review (step 11, at the executing session's own model and effort), and the holistic user-facing text
review (`gemini-4-neon` at `high` effort via Antigravity at step 11) — as well as the per-PR review gate below
(`gpt-6.3-astra` at `medium` reasoning effort) and any scope reassessment review (at the executing session's own model
and effort), are exempt from no-delegation limits and are never routed through `scode-galaxy-brain`. When a demanded
reviewer model is not available as a native sub-agent type, launch it through `$scode-harness-shellout`.

## PR discipline

Build the work as a linear stack of draft PRs using the `jjstack` skill:

- Bookmarks: `plan/credentials-and-signin-clarity/<nn>-<short-name>` (`01-offline-credential-save-and-url-errors`,
  `02-ssh-sign-in-and-forwarding-guidance`).
- Base: `main@origin` on a fresh start, or the plan's own open `plan/credentials-and-signin-clarity/*` PRs on resume
  (set up once at step 6 of `plans/.agents/executing.md`, "Executing one plan"). Never stack on another plan's PRs and
  never rebase onto `main@origin` mid-stack or before delivery.
- Keep every PR a draft; never mark ready and never merge.
- Restructure an earlier PR in place rather than stacking a fixup PR on top if review or testing finds a defect in it.
- Never edit anything under `plans/`.
- Follow `AGENTS.md`, "Conventional Commits" for commit messages and PR titles, and `AGENTS.md`, "Changelog fragments"
  for adding a fragment under `releasing/changelog.d/` in every user-facing PR.

## Review gate

Before finishing each PR in the stack, delegate a fresh-context review of that PR's changes to a **single fresh-context
agent with the general charter below on `gpt-6.3-astra` at `medium` reasoning effort (no skill)** (Option 4; launched
natively if available, otherwise via `$scode-harness-shellout`). Supply the checkout root, the commit range or bookmark
to review, the relevant acceptance criteria from this goal, the full text of `.agents/test-authoring.md` verbatim when
tests or fixtures changed, and a private findings file in your scratch directory, with this charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved. Report findings to the supplied private file,
> most severe first, with the file, the quoted code, what is wrong, and the smallest fix. Edit nothing and touch no VCS
> state.

Address every valid finding before moving on to the next PR. Per `plans/.agents/executing.md`, "Executing one plan",
step 8, do **not** run a spec-compliance review or a user-facing text review per PR; run the whole-stack spec-compliance
review once at step 11, followed by one holistic user-facing text review (`gemini-4-neon` at `high` effort via
Antigravity per `.agents/user-facing-text-review.md`) over `<stack-base>..<stack-tip>` because this stack changes
user-visible in-app wording.

## Resource watchdog

Right after the resume protocol and before any delegation, start the `scode-build-goal` resource watchdog to monitor
memory and disk for the rest of the run. Resolve `scripts/watchdog` inside the `scode-build-goal` skill directory with
`realpath` at run time so every harness runs the same file.

- **Status file:** `farhelm-plan-credentials-and-signin-clarity-watchdog.json` in the parent directory of the executing
  checkout (derived per `scode-build-goal`, "Placing the files"), never inside the `plan/credentials-and-signin-clarity`
  record directory.
- **Watched paths** (each passed to `sample` as `--path`): the root of the executing checkout, the home directory, the
  system temporary directory, the directory holding the status file, your own scratch directory, and any worktree or
  build directory you later create on another filesystem (restart the sampler with it added). Interval: 60 seconds, with
  the script's default alert levels (filesystem under 5 GiB free, or under a quarter of its size for one smaller than 20
  GiB, or under 10% free while under 20 GiB; memory including any cgroup limit under 10% available while under 4 GiB).
- **Verification:** In each session before starting the real monitors, prove the mechanism on fresh throwaway status
  files in your scratch directory with `--interval 5`: a sampler with `--synthetic-alert` delivers an `ALERT`; a sampler
  killed via the `pid` in its status file reports an exit; and a sampler with `--stall-after 2` watched by its own
  observer armed first produces `STALE` within two intervals of the missed sample. Stop the throwaway runs afterward.
- **Claude Code:** Run `watchdog observe --status <file>` under the Monitor tool and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at maximum timeout (30 minutes). Keep
  the two in step: whenever either is re-armed or restarted, stop the other, arm observer first then sampler, and run
  `check`.
- **Codex:** Arm `watchdog observe --status <file> --exit-on-event` first, then
  `watchdog sample --status <file> --path <dir>...`, as two separate runs via `skillette-codex-wake-on-exit` (load
  `skillette` and follow that entry), then run `check`. On an observer callback (exit 10), acknowledge it, arm a fresh
  observer (and on `STALE`, stop the hung sampler via `wake-on-exit stop`, act on any alert in its `stdout.log`, and arm
  a new sampler), then run `check` and act.
- **Acting on it:** On `ALERT`, `WORSE`, or a failing `check`, stop launching new delegates, remove gated worktrees and
  build caches you own, wait for or kill the delegate most likely responsible, and resume launches only once `check`
  passes again; if nothing you own can free enough, log a blocker and keep launches paused. On `STALE`, `ERROR`, a
  monitor exit, or `check` failing on heartbeat age or an unreadable source, pause launches until monitoring is restored
  and `check` passes (stopping any hung sampler first so two never write the same status file); if a sampler dies again
  before writing a sample or stays unreadable, log a blocker and keep launches paused. Run
  `watchdog check --status <file>` before every new workload launch and at natural boundaries.
- **Fallback:** If the harness has neither mechanism or verification fails, log that, run `sample` as a plain background
  process, and rely on `check` before launches and at boundaries (never poll in a loop).
- **Shutdown:** When the run ends, stop your own sampler and observer processes cleanly.

## Unattended fallback

Follow `plans/AGENTS.md`, "Unattended means no questions", and `plans/.agents/executing.md`, "Executing one plan"
(Blocking): never ask the maintainer anything in conversation, not even an optional question, an offer of extra work, or
a harness question prompt. Every fork goes one of two ways:

- **Decide and log:** Routine implementation choices within this goal, its `## Decisions`, and the specs are yours to
  make; pick the option that best fits, log it as `DECISION` in the working log, and carry on. Things the maintainer
  should know and genuine follow-ups go into the delivery report as statements, never as questions or blocks.
- **Block:** A genuine product decision only the maintainer can make, a material scope change outside agreed bounds, or
  an unlisted spec change that qualifies under `.agents/spec-compliance-review.md`, "Rules that need the maintainer", is
  a block: write the question per `plans/.agents/maintainer-writing.md`, "Writing for the maintainer", and run
  `queue block` (step 10).

## Done criterion

Every planned PR (`01-offline-credential-save-and-url-errors`, `02-ssh-sign-in-and-forwarding-guidance`) exists as a
draft PR on its `plan/credentials-and-signin-clarity/*` bookmark, passes validation and its `gpt-6.3-astra` (`medium`)
review gate, satisfies all acceptance criteria above and the latest `## Decisions` entry (if any), and cleans up the
four resolved finding files, `efforts/user-experience-tweaks/INDEX.md`, and this plan's `TODO.md` entry. Leave
`efforts/user-experience-tweaks.md` untouched for plan review, and reassess the effort in the delivery report (step 11).
Delivering the report is the executor's closing step, not part of the goal.

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

### Routing commands

```
python3 -B scripts/spec-for crates/farhelm-proto/src/ui_channel.rs crates/farhelm-proto/src/recipes.rs crates/farhelm-helm/src/provisioning/credential_delivery.rs crates/farhelm-helm/src/hosts.rs crates/gui/farhelm-gui/src/hosts/add.rs crates/gui/farhelm-gui/src/hosts/settings/credentials.rs crates/gui/farhelm-gui/src/sign_in.rs
python3 -B scripts/spec-for --part environments-credentials
python3 -B scripts/spec-for --part environments-recipes
python3 -B scripts/spec-for --part hosts-connection
python3 -B scripts/spec-for --part hosts-ui
python3 -B scripts/spec-for --part session-creation
python3 -B scripts/spec-for --part security
python3 -B scripts/spec-for --part keyboard-focus
```

### Must honor

- `CONTRACT/security.md` `R-R70J7`, `R-07RYQ`, `R-6DKB4`, `R-Q11V7`, `R-GTD84`,
  `crates/farhelm-helm/src/client/CONTRACT.md` `R-07TAA`, and `crates/gui/farhelm-gui/src/components/CONTRACT.md`
  `R-N9C6S`: Keep `ForwardAgent=no` and all `CONNECTION_OVERRIDES` unchanged on every SSH connection; never echo URL
  input in refusals; keep accepted URLs unchanged so bundle imports stay valid; escape host-supplied text outside
  terminals once and keep host text inside `HostSentence`.
- `CONTRACT/durability-and-upgrades.md` `R-CC2S1`: Imports keep accepting the exact same endpoint URLs.
- `CONTRACT/environments-credentials.md` `R-WTKZZ`, `R-4GJDX`, `R-R7KJH`, `R-CZ971`, `R-GGTZ5`, `R-AJ5AV`, `R-865TB`,
  `R-8SJ0X`, `R-8C32M`, `R-RW2E7`, `R-87W6Z`, `R-CQFT2`, `R-52Y2H`, `R-15CW7`,
  `crates/farhelm-helm/src/credentials/CONTRACT.md` `R-M6FBY`, `R-VGMBW`, `R-HK5RP`, `R-XVWGW`, `R-VWMFB`, `R-GNCXH`,
  `CONTRACT/hosts-connection.md` `R-NQMYN`, `crates/farhelm-helm/src/manager/CONTRACT.md` `R-MBSGY`,
  `crates/SHARED/agent-credentials.md` `R-WPGZ2`, `R-5XH5Y`, `R-EAJ19`, `crates/gui/farhelm-gui/src/store/CONTRACT.md`
  `R-67WK1`, and `crates/gui/farhelm-gui/src/hosts/INTERNALS.md` `R-VJ0D4`: Keep host credential saves
  complete-replacement with required `expected_identity`, report delivery separately from saving, count only confirmed
  delivery as sent, leave pending or unconfirmed delivery explicit regardless of connection state, keep still-delivering
  replies at the 20-second bound distinct from offline, never undo saves on delivery failure, keep compatible-connection
  delivery and `None` removal intact, describe GitHub tokens as covering `github.com` over HTTPS, freeze saves and never
  promise future delivery after an identity change, and keep untouched/touched draft semantics and busy close-holding
  intact.
- `crates/farhelm-proto/CONTRACT.md` `R-5MTN3`, `R-GHG95`, `R-62WE3`, `R-BHMV9`, `R-595EX`, `R-MV2BV`, `R-EAETN`,
  `crates/farhelm-proto/src/gui_api/CONTRACT.md` `R-17MA0`, `crates/farhelm-helm/src/store/CONTRACT.md` `R-XQSR9`, and
  `crates/farhelm-helm/src/credentials/CONTRACT.md` `R-TD045`: Keep all UI-channel wire types in `farhelm-proto` with no
  supervisor protocol change; keep ordered GUI command semantics; accept the exact same endpoint URLs through one shared
  check; leave tunnel hosts untouched; keep refusals fixed and non-echoing; keep configuration bundles importable.
- `CONTRACT/hosts-connection.md` `R-S63TE`, `R-REZPK`, `R-CVWH9`, `R-K0SBY`, `R-9AFPY`, `R-1DB87`, `R-Q2R2Z`, `R-17698`,
  `R-G8CKR`, `R-FDMZZ`, `R-48RSY`, `CONTRACT/hosts-provisioning.md` `R-8R68W`, `R-NNKM3`, `R-6F85B`,
  `crates/farhelm-helm/src/client/CONTRACT.md` `R-0NXFM`, `R-9RGY3`, `R-MX1T3`, `R-CGPVE`,
  `crates/gui/farhelm-gui/src/hosts/CONTRACT.md` `R-D7K2G`, and `CONTRACT/keyboard-focus.md` `R-R6TZG`: Never store,
  log, or echo SSH sign-in answers; keep the two-connection model (`Setup` and `Sessions`), one sign-in form per
  question, expiry/cancellation/retry-freeze rules, automatic-update sign-in focus/sharing/failure behavior, inline
  sign-in questions, Host settings sections/drafts, Wave-1's repeated-prompt and refused-sessions retry notices, and
  assistive-technology exposure for the sign-in purpose line and saved status line intact.
- `CONTRACT/environments-recipes.md` `R-M2496`, `R-Q5RRJ`: Keep shared host grammar and recipe endpoint URL acceptance
  unchanged.
- `CONTRACT/global.md` `R-0GZCQ`, `R-BN9KY`, `R-RCF9H`, `R-KJ5VF`, `R-EF0DR`, `R-D81RN` and `INTERNALS.md` `R-48XTJ`,
  `R-S6GA7`, `R-R73TB`: Surface clear actionable errors without leaking secrets or adding subscription-login handling;
  keep new wire values between the embedded helm and its own window; record why "no live lease/route at commit" maps to
  `Offline` where `push_host` translates it; keep host-kind and provider dispatch exhaustive.

### Must change

None of the three rule edits below meets `.agents/spec-compliance-review.md`, "Rules that need the maintainer" (no
security boundary, fundamental cross-cutting principle, or unsettled product ambiguity changes). Carry each edit in its
owning PR:

1. **`R-KRECB`** (`crates/farhelm-proto/src/gui_api/CONTRACT.md`, PR 1 — follows directly from settled behavior):
   - **Current (detail, final paragraph):** "`SavedHostCredentials` reports delivery separately from the committed
     selection. Only confirmed delivery of that selection counts as sent. Report a failed attempt with its reason and
     distinguish unconfirmed delivery, including a skipped, interrupted or offline attempt. A later connection state or
     warning proves nothing about this delivery. The reason can say that delivery is still in progress at the reply
     bound (R-MBSGY). A failure never undoes the save."
   - **Proposed (detail, final paragraph):** "`SavedHostCredentials` reports delivery separately from the committed
     selection. Only confirmed delivery of that selection counts as sent. Report a failed attempt with its reason.
     Report separately when the host had no live connection at commit: nothing was sent, and its next connection
     delivers the stored choices (R-HK5RP). The GUI promises that later delivery only while the host's identity is
     unchanged. Distinguish unconfirmed delivery, including a skipped, interrupted or superseded attempt. A later
     connection state or warning proves nothing about this delivery. The reason can say that delivery is still in
     progress at the reply bound (R-MBSGY). A failure never undoes the save." Keep the summary and all existing
     `enforced_by` entries, and add
     `test:crates/gui/farhelm-gui/src/hosts/settings/tests.rs::a_done_save_says_whether_the_host_received_it` and
     `test:crates/gui/farhelm-gui/src/hosts/settings/tests.rs::first_contact_before_an_offline_save_reply_keeps_the_confirmation`
     to `enforced_by`.
2. **`R-06JRG`** (`CONTRACT/session-creation.md`, PR 2 — follows directly from settled behavior; records pre-existing
   `R-R70J7`):
   - **Current (summary):** "A session process behaves as if the user had SSHed in and typed the command in their
     interactive shell (PATH, rc-file variables, locale); that test settles sourcing disputes."
   - **Proposed (summary):** "A session process behaves as if the user had SSHed in and typed the command in their
     interactive shell (PATH, rc-file variables, locale); that test settles sourcing disputes, apart from the deliberate
     exceptions in detail (such as no forwarded SSH agent on a remote host)."
   - **Current (detail, second paragraph):** "Deliberate exceptions: Farhelm's own directory on PATH (R-HV33S), the
     credentials chosen for the host in Farhelm (R-MQEMM, R-865TB) with the Git settings that go with a GitHub token
     (R-AJ5AV), and, on a Mac, the raised open-file limit (R-HS9EM) and a UTF-8 language when nothing has set one, which
     the user's startup files can still change (R-C1KZ2)."
   - **Proposed (detail, second paragraph):** "Deliberate exceptions: Farhelm's own directory on PATH (R-HV33S), no
     forwarded SSH agent on a remote host (R-R70J7), the credentials chosen for the host in Farhelm (R-MQEMM, R-865TB)
     with the Git settings that go with a GitHub token (R-AJ5AV), and, on a Mac, the raised open-file limit (R-HS9EM)
     and a UTF-8 language when nothing has set one, which the user's startup files can still change (R-C1KZ2)."
3. **`R-D1FSJ`** (`CONTRACT/hosts-connection.md`, PR 2 — follows directly from settled behavior; builds on
   `host-ssh-error-clarity.md` PR 3):
   - **Current (summary + detail, after `host-ssh-error-clarity.md`):** Describes the purpose label, repeated-prompt
     notice, and refused-sessions retry notice, without noting that sessions and setup sign in separately.
   - **Proposed (append to summary, keeping `host-ssh-error-clarity.md`'s text):** "For a host's saved address, the
     purpose line also explains that Farhelm signs in separately for the host's other SSH connection (setup and updates
     vs sessions). For a new-address check, the purpose line names only the address (R-17698)."
   - **Proposed (append to detail, keeping `host-ssh-error-clarity.md`'s text):** "For a host's saved address
     (`new_address` is `None`), the purpose line names this connection's role and states that Farhelm signs in
     separately for the other connection (for sessions, that Farhelm signs in separately for setup and updates; for
     setup and updates, that Farhelm signs in separately for sessions). For a new-address check (`R-17698`), the purpose
     line names only the address." Add the new GUI popover test to `enforced_by`.

### Concern checklist

- **`R-3BX7G` (supervisor wire):** No. No helm–supervisor protocol messages, framing, hello, streams, or stored launches
  change (`PROTOCOL_VERSION` unchanged). Only the embedded helm–GUI `ui_channel` enum gains
  `HostCredentialDelivery::Offline`.
- **`R-6D400` (terminal and agent host wire):** No. Terminal-host and agent-host wire formats, framing, adoption, and
  checkpoints are untouched.
- **`R-RDJKN` (release site and web):** No. No changes to `get.farhelm.io`, `farhelm.io`, or feedback endpoints.
- **`R-ZM4W8` (persisted state):** No. No database schema, file format, state-directory layout, or default changes.
  `check_base_url` keeps the exact same accepted URL set, so stored recipes, host credentials, and configuration bundles
  (`R-CC2S1`) are unaffected.
- **`R-QMPWJ` (running sessions):** No. No running-session paths, hook CLI surfaces, or resumed-conversation
  compatibility changes.
- **`R-C5698` (installer and updater layout):** No. No installer, updater, Mac bundle, or release-site layout changes.
- **Path-independent concerns (`.agents/spec-compliance-review.md`, "Checks beyond the verdicts"):**
  - Wire/protocol/persisted format/default/snapshot fixtures: Embedded helm and desktop GUI ship together (`R-D81RN`);
    `HostCredentialDelivery::Offline` touches only the embedded helm–GUI channel, with no supervisor protocol or
    persisted schema change. Rendered GUI screenshot goldens in `crates/gui/farhelm-gui/tests/goldens.txt` are updated
    and inspected if touched scenes change.
  - Restart survival / running sessions across update: No.
  - Installer/updater/Mac bundle/release site: No.
  - Agent CLI surface / agent terminal: No.
  - Outbound connection / credential flow / trust decision / destructive action: **Yes** (credential UI/delivery status
    and SSH sign-in wording only). Opened `CONTRACT/security.md` (`R-R70J7`, `R-07RYQ`),
    `CONTRACT/environments-credentials.md` (`R-WTKZZ`, `R-52Y2H`, `R-8C32M`), `CONTRACT/hosts-connection.md` (`R-9AFPY`,
    `R-D1FSJ`), `crates/farhelm-proto/src/gui_api/CONTRACT.md` (`R-KRECB`), and
    `crates/farhelm-helm/src/credentials/CONTRACT.md` (`R-M6FBY`). No security boundary, forwarding override, secret
    handling, or accepted URL grammar changes; `ForwardAgent=no` stays enforced, and no secret or input is echoed in
    validation errors.
  - Per-harness or per-provider branching outside `AGENTS.md`, "Code rules": No.
- **Short UI operations (`.agents/spec-compliance-review.md`, "Short UI operations"):** Checked. Host settings'
  Credentials save still holds the dialog open while a save is in flight (`R-VJ0D4`). Offline delivery reporting, URL
  validation wording, forwarding guidance, and sign-in popover copy introduce no new async UI actions or overlap.

### Execution-time spec review

Run the whole-stack spec-compliance review once at step 11 (`plans/.agents/executing.md`, "Executing one plan", step 11,
never per PR), governed by `.agents/spec-compliance-review.md`, "Repeating a review". Any rule change not listed in
`### Must change` (or `## Decisions`) that qualifies under `.agents/spec-compliance-review.md`, "Rules that need the
maintainer" is a block (`plans/.agents/executing.md`, "Executing one plan", step 10). Verified local text and spec
corrections do not restart ordinary code review, scope reassessment, or unaffected runtime checks.

## Release note

No release note needed.
