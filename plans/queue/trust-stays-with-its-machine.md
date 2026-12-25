# Trust stays where you gave it

NOTE: This is a plan for an unattended run, not a spec. The module spec tree wins over it, except where this file
carries a rule edit as an explicit step.

You are the executing agent. This file is your goal, and you have no other context from its planning. It schedules
triage outcomes recorded in `TRIAGE_OUTCOMES.md`, which the maintainer decided on 2026-12-24.

## Where to run, and how to resume

This goal runs inside a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace
containing your working directory. Confirm first that one of that checkout's remotes points at the repository (SSH and
HTTPS URLs both match). If none does, stop, write nothing, and say that the goal has to be started from a checkout of
the project. Project paths in this file are relative to the checkout's root.

Then follow `plans/.agents/executing.md`, "Executing one plan". The working log is `log.md` in the directory that
`cargo xtask records path plan/trust-stays-with-its-machine` prints, once you hold the plan's claim. Invoke the
`agent-resumeable` skill with that file's path. If the log exists, read it and resume where it left off, checking it
against the version control state and the open `plan/trust-stays-with-its-machine/` pull requests. If it does not exist,
this is a fresh start.

Before the first change, read what the "Executing triage outcomes" section of `review_feedback_queue/AGENTS.md` lists.
For each finding, read its ledger entry and its feedback file. The code has moved since the triage: confirm each problem
still exists before fixing it, and put a problem that is already gone in the report instead of inventing work.

## How to work

- The maintainer requires that no part of your own work goes to a weaker model or a lower effort than your own. Do not
  invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`. If galaxy-brain is already active, stop it: this
  file is the maintainer's instruction to do so. Sub-agents at your own model and effort are fine, and worth considering
  where they finish the work sooner at the same quality. Agents that could conflict can work in separate worktrees or jj
  workspaces, and you merge the results. You own the stack and every pull request. Launch a model you cannot reach
  natively through `scode-harness-shellout`.
- The reviews this file and the plans flow require are not delegation of your work and are exempt from that rule: the
  review gate, the scope reassessment (at your own model and effort), and the sub-agents `plans/AGENTS.md`, "Sub-agents
  this file requires", lists, the spec-compliance review among them.
- Build a linear stack with the `jjstack` skill, on `main@origin` or on this plan's own open pull requests when
  resuming, never on another plan's. One draft pull request per triage outcome, as
  `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes", requires, with the bookmarks given
  under "Pull requests". When a pull request turns out wrong, restructure it instead of stacking a correction on top.
  Never mark one ready, and never merge.
- Never edit anything under `plans/`. The plan's state moves only through the queue script.
- Log design decisions that could have gone another way in the working log as they happen, labelled DECISION.

### Resource watchdog

Right after the resume protocol and before any delegation, start the watchdog that ships with the `scode-build-goal`
skill: `scripts/watchdog` next to that skill's `SKILL.md`, with symlinks resolved. Follow the skill's "Resource
watchdog" item for arming, proving, acting on and stopping it. Write no watchdog of your own.

- Status file: `farhelm-plan-trust-stays-with-its-machine-watchdog.json` in the parent directory of the executing
  checkout (`plans/.agents/outside-files.md`, "Files outside the repository").
- Watched paths: the checkout's root, the home directory, `/tmp`, the status file's directory, your scratch directory,
  and any build directory you later create on another filesystem. Interval 60 seconds, default alert levels.
- Run `watchdog check` before every launch of a delegate or a large build, and at natural boundaries. A shortage means:
  stop launching, free what this run owns, and resume once the check passes.

### Scope reassessment

Before you build something substantially different from the outline below (a new subsystem, persistent state or a
compatibility layer it does not name, or a second copy of an existing mechanism), have a fresh-context sub-agent review
the departure. Give it this file, the outcomes, the current diff, what you want to change and why, and the simpler
alternative you ruled out, with this charter:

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

Do the same when a component keeps needing corrections after repeated reviews, before another round of repairs.

### Review gate

Before you finish a pull request, one fresh-context agent reviews its changes. The maintainer requires Opus at high
effort for it. Give the reviewer the checkout's root, the commit range, the file its findings go to, this file's goal
and acceptance criteria, and this charter in full. When tests or fixtures changed, include the whole text of
`.agents/test-authoring.md`.

> Review the changes of one pull request in the range you are given. Look for general correctness (bugs, unhandled
> cases, broken invariants, behavior that departs from the goal's acceptance criteria), design (whether the shape of the
> change fits the codebase and the goal, and whether a simpler shape would do) and idiomatic code for the languages
> involved. For changed tests, also apply the checklist included in this prompt. Report findings to the named file, most
> severe first, each with the file, the quoted code, what is wrong and the smallest fix. Say so when you find nothing.
> Edit nothing and touch no version control state.

Address the findings before moving on. Then run the spec-compliance review on every pull request that needs one, as
`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, describe.

### When something is unclear

Nobody is watching this run. Never ask the maintainer anything in conversation: no question tool, no approval prompt, no
offer of more work, no turn that ends waiting for a reply. Decide a fork that stays within the agreed scope yourself and
log it. If a decision only the maintainer can make is missing (a real change of scope, a weakened guarantee, dropped
behavior, or a rule change that needs them and that this file does not list), finish what does not depend on it, then
block as `plans/.agents/executing.md`, "Executing one plan", step 10, describes. Things worth knowing and possible
follow-ups go in the report as statements.

## Goal

A choice you make for one machine, or for one session, should not carry over to something you did not choose. Today
there are four rare ways it can: Replace as guarded can save a wrapper command a remote host reported as your own
default; a container template keeps pointing at a host entry after you accept a different machine there; a Tailscale
short name can match a name another machine gave itself; and turning off automatic folder trust can be undone by a power
loss. This plan closes each of them with a small, separate change.

Findings, by their `TRIAGE_OUTCOMES.md` headings: `guarded-replace-remembers-host-chosen-wrapper.md`,
`container-template-follows-host-to-new-machine.md`, `tailscale-short-name-matches-self-reported-name.md` and
`folder-trust-off-lost-on-power-loss.md`.

## Acceptance criteria

- After **Replace as guarded instead**, from a row, the open session's header or marked sessions, the New session dialog
  offers the same remembered wrapper, permission mode and recent setups as before. The replacement itself starts as it
  does today. (`guarded-replace-remembers-host-chosen-wrapper`)
- Replace with…, where you review and press Launch yourself, still remembers what you chose. (same finding)
- After you accept a new machine for a container host, every template that starts containers there says its container
  host is unavailable, and applying it changes nothing. It works again once you pick a container host in the template.
  (`container-template-follows-host-to-new-machine`)
- After the same acceptance, recent container setups for that host are gone, and Farhelm no longer remembers it as the
  last container host used. New container then starts on the first usable container host, which can be this one.
  Templates for other container hosts and for Tensorlake are unchanged. (same finding, and R-505C2)
- A Tailscale short name finds the machine Tailscale itself gave that name. A machine that only calls itself by that
  name is never chosen and never makes the name ambiguous. Only on a network whose control server gives no machine a DNS
  name, where there are no assigned names, do reported names work as today.
  (`tailscale-short-name-matches-self-reported-name`)
- Once Farhelm shows automatic folder trust for an agent as off, a power loss does not turn it back on (on macOS within
  the limit R-0MBZD accepts). (`folder-trust-off-lost-on-power-loss`)

## Settled decisions

### Decided by the maintainer

- 2026-12-24, on the question "Should Farhelm close the rare gaps that leave a secret or permission in place, or destroy
  files and work?": "Close them all". The option said: "Each gets its smallest fix."
- The ledger's outcomes, all fix spec+code:
  - `guarded-replace-remembers-host-chosen-wrapper` (R-2ET33): "Remember nothing from a copied session".
  - `container-template-follows-host-to-new-machine` (R-43XN2 or R-82KPV): "Disable such templates when a new machine is
    accepted".
  - `tailscale-short-name-matches-self-reported-name` (R-8NGCK): "Prefer Tailscale's own unique name". "Hosts added by
    the other name would need their address edited."
  - `folder-trust-off-lost-on-power-loss` (R-7D4YH): "Save it the same way", meaning the way other trust revocations are
    saved.

### Repository constraints

- Only what the user explicitly selects in the app shapes its defaults, never what a host lists (R-0S4WZ).
- The guarded answer keeps compiling as Replace with does, with the destination's trust policy (R-W7PNN).
- A container place whose host is unknown points at host 0, which no host entry ever has (R-YQD2C).
- Trust-revoking writes run at FULL sync before they are acknowledged (R-7D4YH); other small settings do not (R-ZVRRD).
- An SSH host's recorded name for a Tailscale node decides which host keys are trusted, so an unknown name must fail
  rather than guess.

### Planner's choices

- **A flag on the Replace request says the settings were copied.** The helm cannot tell the guarded answer from Replace
  with…, since both send a full launch. The app knows which one it is. The desktop app and its helm are always the same
  build, so this is not a compatibility question.
- **Templates are parked on host 0, not deleted or marked.** The existing "container host is unavailable" path then does
  everything: refusal, wording and repair by picking a host. No new state or wording is needed.
- **Setups are forgotten, templates kept.** A recent setup is a convenience and R-505C2 already says it does not follow
  the entry. A template is something the user wrote.
- **All templates for that host are disabled on every adoption**, also when the new installation is on the same machine
  after a reinstall. Farhelm cannot tell the two apart, and accepting means "this is a different install".
- **A template whose stored content cannot be read is skipped with a warning** and does not block the adoption. It
  cannot be applied anyway.
- **A self-reported name counts only when the whole Tailscale status lists no DNS name.** Then no name is assigned to
  anyone, and refusing would cut off hosts that work today. Where any node has an assigned name, a node without one is
  reached by its Tailscale IP.
- The PRs are independent. They follow the ledger's order.

## Implementation outline

**Guarded Replace.** `guarded_create` in `crates/gui/farhelm-gui/src/session_list/replace_yolo.rs` builds a full launch
from the listed row and sends it as `with` through `replace::command` in `session_list/replace.rs`. In the helm,
`replace_session_inner` (`crates/farhelm-helm/src/sessions.rs`) sets `settings_from_source = with.is_none()`, so this
counts as the user's own selection. `do_create_session` already records nothing when `settings_from_source` is true.

- Add a boolean to `ReplaceSessionBody` (`crates/farhelm-proto/src/session_requests.rs`), omitted when false, and to the
  helm's `ReplaceReq` with a false default. Its doc says `with`'s settings came from the listed source.
- `replace::command` sets it exactly when the guarded answer supplies `with`. The launcher's Replace with…
  (`launcher/request.rs`) leaves it false.
- The helm uses `settings_from_source = with.is_none() || <flag>`. Trust, YOLO and Delete checks stay as they are.

**Container templates.** `adopt_identity` in `crates/farhelm-helm/src/store.rs` already runs one FULL-sync transaction
that resets what belonged to the old install. In that transaction, for the adopted host's ID:

- Rewrite each `launch_templates` row whose target place is that container host so that it names host 0. Reuse
  `Place::remap_host_id` (`crates/farhelm-proto/src/environment.rs`) and `remap_target` (`store/config_bundle.rs`),
  which configuration import uses for the same purpose.
- In `environment_launch_history` (`store/environment_history.rs`), clear `selection_json` on the rows whose stored
  target place is this container host. The reader already skips such rows, and keeping them stops the same create from
  being recorded again. NOTE: `origin_host_id` is the container's own host, not the place. Set
  `preferences.last_container_host` to null when it names this host.
- `ConnectionManager::adopt` bumps the shared feed after the commit, the same feed that template and preference saves
  bump. Confirm with a test that an open app sees the changed templates and preferences without another action.

NOTE: an edited template, launch or setup that already sits open in a dialog is not covered. The helm's ordinary
identity checks on a create still apply there.

**Tailscale names.** In `Status::resolve` (`crates/farhelm-helm/src/ssh/tailscale.rs`), the short-name step matches a
peer's self-reported `host_name` or the first label of its `dns_name`. Match only the first label of `dns_name`. If
every node in the status, this machine included, has an empty `dns_name`, match `host_name` instead. IPs, full names and
the "More than one" error stay. Do not add a hint about which name to use instead. The existing "Enter its node name or
Tailscale IP" stays true.

**Folder trust.** `set_agent_trust` in `crates/farhelm-helm/src/checkout_config.rs` writes through a plain connection at
the ordinary sync level. Write through `call_full_sync_if(true, ..)` as `set_agent_hook_setup` in `agent_hook_setup.rs`
does, for turning trust on and off alike.

No new persistent state, schema step or subsystem.

Out of scope: wrappers, templates or hosts already saved by earlier versions; container hosts without a Farhelm
installation, which have no recorded install identity and so no accept step; other checkout settings' sync level; a hint
for hosts added under a self-reported Tailscale name.

## Pull requests

1. **`plan/trust-stays-with-its-machine/01-guarded-replace-remembers-nothing`** —
   `fix: keep replace as guarded from changing your defaults`. Finding:
   `guarded-replace-remembers-host-chosen-wrapper.md`. Adds the flag and uses it. Rules: R-2ET33, R-TN5FC, R-5KF5P,
   R-0S4WZ. Tests: in `sessions_tests.rs`, beside the test that a plain Replace remembers nothing, the same for a
   guarded-answer body with a wrapper, and one that an ordinary Replace with body still remembers; the app's
   `guarded_answer_replaces_with_the_saved_choices_and_delete_guard` also checks the flag; the exhaustive body test in
   `sessions_tests.rs` covers the new field.
2. **`plan/trust-stays-with-its-machine/02-templates-stay-with-the-old-machine`** —
   `fix: disable container templates when a host becomes a new machine`. Finding:
   `container-template-follows-host-to-new-machine.md`. Rules: R-43XN2, R-9E7MH; R-43XN2 and R-505C2 gain the adoption
   test. Tests in `store.rs`: adoption parks this host's templates and leaves another container host's and a Tensorlake
   template alone, removes its setups and clears the default only when it named this host; an unreadable template does
   not block adoption; a refused adoption changes nothing. One test through the manager or UI channel shows the pushed
   templates changed.
3. **`plan/trust-stays-with-its-machine/03-tailscale-assigned-names`** —
   `fix: use only the names Tailscale assigns for short names`. Finding:
   `tailscale-short-name-matches-self-reported-name.md`. Rules: R-8NGCK. Tests in `tailscale.rs`: a node reporting `dev`
   next to the real `dev.<tailnet>` is ignored; a node reporting `dev` with another assigned name is not found as `dev`;
   a node without a DNS name that reports `dev` is neither found nor makes the real `dev.<tailnet>` ambiguous; in a
   status without any DNS name, a reported name is still found, and two equal ones are refused.
   `requires_one_node_with_a_key` uses two nodes that both report `race`: change its fixture so the ambiguity comes from
   assigned names (`race.a.example`, `race.b.example`). The changelog fragment says that a host added under a machine's
   own name may need its address changed to the name Tailscale shows.
4. **`plan/trust-stays-with-its-machine/04-folder-trust-off-is-durable`** —
   `fix: keep folder trust off after a power loss`. Finding: `folder-trust-off-lost-on-power-loss.md`. Rules: R-7D4YH.
   Test: extend `trust_revocations_commit_with_full_sync` with a trigger on the trust columns of `checkout_config`, and
   turn trust on and off for each supported agent.

## Done

Every pull request listed above exists as an open draft, holds its ledger and queue bookkeeping, and has passed its
review gate, and the latest `## Decisions` entry in this file, if there is one, is satisfied. Delivering the report is
your closing step, not part of the goal. Merging is not your job.

## Spec compliance

The planning review checked this plan against the module spec tree. `plans/.agents/executing.md`, "Executing one plan",
steps 8 and 11, run the review again on the built work, and `.agents/spec-compliance-review.md`, "Repeating a review",
says when a pass has to be repeated. Each rule edit below belongs in the pull request named with it. A rule change that
needs the maintainer and is not listed here is a block. Verified local text and spec corrections do not restart ordinary
code review, scope reassessment or unaffected runtime checks.

Each pull request that settles or changes a rule below by the maintainer's decision also adds one dated entry to that
rule's `HISTORY.md` under `spec-lore/`: the rule IDs, what the maintainer decided and on which date, and the triage
outcome as the source. The date is 2026-12-24 unless this file gives another. Where the history already records a
confirmation or a choice this replaces, the entry says so (R-SMCM7, R-4DGJ9).

### Must honor

- R-4VQPH, R-1V5XT, R-M29V6, R-GHG95: remembered settings come from the user's submitted selection, what the guarded
  answer sends otherwise, and the app's own API to its helm.
- R-W7PNN (`CONTRACT/launch-agent-options.md`): what Replace as guarded keeps and sends does not change.
- R-M429Y (`crates/farhelm-proto/CONTRACT.md`): marked Replace keeps its batch precondition through the guarded answer.
- R-YQD2C (`crates/farhelm-helm/src/store/CONTRACT.md`): host 0 never names a host, and import's remapping stays as it
  is.
- R-RHA5A (`CONTRACT/launcher-flow.md`): recipe and place travel together; a missing place host makes the placement
  inapplicable.
- R-82KPV (`CONTRACT/templates.md`): an environment target never reinterprets a host identity string.
- R-N5PTQ, R-94924 (`CONTRACT/templates.md`): how an inapplicable template is shown and refused.
- R-2D97P, R-WF938 (`CONTRACT/launcher-flow.md`): how New picks its default container host does not change. PR 2 only
  clears the remembered one.
- R-Z3F5J, R-A5HE0, R-5G9C4 (`crates/farhelm-helm/src/environment/INTERNALS.md`): clearing a setup keeps its row, so a
  replayed create neither restores nor recounts it.
- R-3FF5Q, R-25TBR: adoption bumps the feed and drops the container check after the commit.
- R-XQSR9: a bundle with parked templates still exports and imports.
- R-505C2 (`CONTRACT/hosts-connection.md`): defaults and recent setups do not follow the entry to a new identity. PR 2
  makes this true for containers and adds a test to its `enforced_by`.
- R-5QZ93 (`CONTRACT/launcher-flow.md`): history is kept per installation.
- R-KYHFQ, R-NQMYN, R-GNCXH: what adoption already clears, and the order in which it is published.
- R-45WQF, R-S6JK2 (`CONTRACT/environments-containers.md`): existing containers and their host entries are untouched.
- R-ZVRRD (`crates/farhelm-helm/src/store/CONTRACT.md`): ordinary writes stay at NORMAL sync.
- R-4B4CD, R-B9B3D, R-FQ3VN: an unresolved name stops before SSH runs, and host key checks stay.
- R-0MBZD, R-RPWDP, R-YW7E3: the macOS limit, and how trust switch writes are ordered and announced.
- R-R70J7 (`CONTRACT/security.md`): how Farhelm's SSH connections use configuration does not change.

### Must change

**R-2ET33**, `crates/farhelm-helm/src/sessions/CONTRACT.md`, PR 1. Confirmed by the maintainer: ledger entry
`guarded-replace-remembers-host-chosen-wrapper.md` ("Remember nothing from a copied session").

- Current summary: "The helm compiles the guarded replacement with the destination's workspace trust policy and the
  ordinary Replace-with bookkeeping."
- New summary: "The helm compiles the guarded replacement with the destination's workspace trust policy and remembers
  nothing from it, since its settings come from a listed session."
- Current detail: "The guarded answer of plain Replace's YOLO question sends a Replace-with body; the helm compiles that
  new launch with the destination's workspace trust policy and records launch history and remembered defaults as any
  Replace with does."
- New detail: "The guarded answer of plain Replace's YOLO question sends a Replace-with body marked as copied from the
  source; the helm compiles that new launch with the destination's workspace trust policy. Like a plain Replace it
  records no launch history and no remembered default, because the settings, a wrapper included, are what the owning
  host listed and not a selection the user made (R-0S4WZ)."

**R-TN5FC**, `CONTRACT/launch-agent-options.md`, PR 1. Follows from the settled decision.

- Current summary: "Agent-origin launches and command launches do not change the remembered prefix."
- New summary: "Agent-origin launches, command launches and Replace answers that copy a listed session (plain Replace,
  Replace as guarded instead) do not change the remembered prefix."

**R-5KF5P**, `crates/farhelm-helm/src/preferences/CONTRACT.md`, PR 1. Follows from the settled decision.

- Current summary ends: "agent-origin and command launches leave the map alone."
- New summary ends: "agent-origin launches, command launches and Replace answers that copy a listed session leave the
  map alone."
- Current detail: "Beyond R-TN5FC (agent-origin and command launches do not change the remembered prefix):"
- New detail: "Beyond R-TN5FC (agent-origin launches, command launches and Replace answers that copy a listed session do
  not change the remembered prefix):"

**R-0S4WZ**, `CONTRACT/launcher-flow.md`, PR 1. Follows from the settled decision. The summary stays.

- Current detail: "the settings a plain Replace copies from a listed row".
- New detail: "the settings plain Replace or Replace as guarded instead copies from a listed row".

**R-43XN2**, `CONTRACT/environments-sandbox-sessions.md`, PR 2. Confirmed by the maintainer: ledger entry
`container-template-follows-host-to-new-machine.md` ("Disable such templates when a new machine is accepted").

- Current summary: "Templates store an immutable recipe name and place apart from host identity; missing recipes or
  non-home Folder recipes are inapplicable."
- New summary: "Templates store an immutable recipe name and place apart from host identity; missing recipes or non-home
  Folder recipes are inapplicable, and so are a container host's templates once a new machine is accepted for it, until
  the user picks a container host again."
- Added to the detail: "When the user adopts a new identity for a container host, that host's container templates lose
  their place in the same step: they name no host, stay listed and are refused when applied until the user picks a
  container host for them. A container host without a Farhelm installation has no identity to adopt, so its templates
  keep naming its entry."
- `enforced_by` gains the adoption test.

**R-9E7MH**, `CONTRACT/environments-containers.md`, PR 2. Follows from the settled decision and R-505C2.

- Current detail: "A missing recipe or container host stays unavailable until the user changes that choice."
- New detail adds: "Adopting a new identity for a container host removes its recent container setups and forgets it as
  the last container host used (R-505C2). It can still be the default as the first usable host (R-2D97P)."

**R-8NGCK**, `CONTRACT/hosts-connection.md`, PR 3. Confirmed by the maintainer: ledger entry
`tailscale-short-name-matches-self-reported-name.md` ("Prefer Tailscale's own unique name").

- Current summary ends: "the destination is a node name, Tailscale DNS name or Tailscale IP, with an optional SSH
  login."
- New summary ends: "the destination is a node name (the one Tailscale assigned, not one a machine reports for itself;
  detail for networks without assigned names), Tailscale DNS name or Tailscale IP, with an optional SSH login."
- Added to the detail: "A node name is the first label of the DNS name Tailscale assigned to the node, matched without
  regard to case. A machine chooses the hostname it reports, so that name neither matches nor makes a node name
  ambiguous, also for a node Tailscale lists without a DNS name, which is reached by its Tailscale IP. Only when the
  control server lists no DNS name for any node does the reported hostname serve as the node name. A node name that fits
  more than one node is refused."

**R-7D4YH**, `crates/farhelm-helm/src/store/CONTRACT.md`, PR 4. Confirmed by the maintainer: ledger entry
`folder-trust-off-lost-on-power-loss.md` ("Save it the same way").

- Current detail: "saving an agent's hook-setup consent (`set_agent_hook_setup`),"
- New detail: "saving an agent's hook-setup consent (`set_agent_hook_setup`) or its automatic folder trust
  (`set_agent_trust`),". The summary ("list in detail") stays.

### Concern answers

- R-3BX7G (supervisor wire): no. The new field is on the app's request to its own helm; nothing sent to a supervisor
  changes.
- R-6D400 (terminal and agent host wire): no.
- R-RDJKN (release site and web): no.
- R-ZM4W8 (persisted state): yes, narrowly. Adoption rewrites some stored templates to host 0, which today's builds
  already read, and removes setups. No schema step. Contract: `crates/farhelm-helm/src/store/CONTRACT.md`.
- R-QMPWJ (running sessions): no. No stored launch or running session is touched.
- R-C5698 (installer and updater layout): no.
- What another component or version sees: yes, one optional field from the app to its own helm, always the same build.
  Contract: `crates/farhelm-proto` CONTRACT for the GUI API. The body's snapshot test changes with it.
- What survives a restart: yes. Folder trust off now survives a power loss. Contract: R-7D4YH.
- Installer, updater, Mac bundle or release site: no.
- CLI surface or what an agent sees: yes, narrowly. An agent that uses a disabled template gets the existing refusal for
  a missing container host. Contract: `CONTRACT/templates.md`; no new words.
- Outbound connection, credential flow, trust decision or destructive action: yes. Which Tailscale node's host keys are
  trusted, and when folder trust is off. Each change only narrows trust. Contracts: R-8NGCK, R-7D4YH.
- Per-harness or per-provider branch: no. The adoption step uses the place type's own exhaustive method.

### Routing

- `scripts/spec-for crates/farhelm-helm/src/sessions.rs crates/farhelm-helm/src/store.rs crates/farhelm-helm/src/checkout_config.rs crates/farhelm-helm/src/ssh/tailscale.rs crates/farhelm-proto/src/session_requests.rs crates/gui/farhelm-gui/src/session_list/replace_yolo.rs crates/gui/farhelm-gui/src/session_list/replace.rs`
  (one command; two shards)
- `scripts/spec-for --part templates`
- `scripts/spec-for --part hosts-connection`
- `scripts/spec-for --part environments-containers`
- `scripts/spec-for --part launcher-flow`

## Release note

No release note needed.

## Decisions

### 2026-12-25: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-25 (claim 640fa9).
>
> ### The question
>
> This plan makes Farhelm find a Tailscale host only by the name Tailscale gave it. A container host saved under another
> name can't be reached, and Farhelm refuses to change its address while it holds containers. Is renaming the machine in
> Tailscale an acceptable way out, or should Farhelm allow the address change there?
>
> This is the one open decision. The four changes in the plan are otherwise built, tested and reviewed.
>
> ### What you decided
>
> You add a Tailscale host by a short name such as `dev`. Until now Farhelm also matched the hostname a machine reports
> for itself, and any machine can report any name. Another machine calling itself `dev` could stop yours from
> connecting. If yours was gone, Farhelm could connect to the other one and send it the password you type.
>
> On 2026-12-24 you chose to close this gap together with 16 others. For this one the outcome was to use Tailscale's own
> unique name, and it named the cost: "Hosts added by the other name would need their address edited."
>
> ### What execution found
>
> For some hosts that edit isn't possible. This takes both of the following:
>
> - The host is saved under a short name that the machine reports for itself but that isn't its name in Tailscale. That
>   happens when the machine was renamed in Tailscale, or when Tailscale added "-1" because the name was taken. It isn't
>   only a problem at the update: renaming a container host in Tailscale later has the same effect.
> - The host still holds a container session, a stopped container, or an image built for a recipe.
>
> None of such a host's sessions can be reached, in a container or not. They keep running, and nothing is deleted. What
> the user sees depends on who has the saved name in Tailscale:
>
> - Nobody has it: the host used to connect and now stops. The app says that no Tailscale machine matches, and asks for
>   another name or IP.
> - Another machine has it: Farhelm now tries that machine. Until now it refused the name as ambiguous, so this host
>   didn't connect before either.
>
> Either way the user then goes in a circle. Farhelm refuses to change the address, turn off the Tailscale setting or
> remove the host until the containers and images are cleaned up, and that can't be done while the host is unreachable.
> An older rule causes the refusal: it protects a container host's address so that its containers can always be cleaned
> up.
>
> Renaming the machine in Tailscale to the saved name makes the host connect again. That works only while no other
> machine holds the name. Otherwise that machine has to be renamed or removed first. The person also needs permission to
> rename machines on that Tailscale network, and other devices then see the new name too.
>
> Networks where Tailscale gives no machine a name aren't affected.
>
> ### Options
>
> 1. **Accept the rename, and explain it only in the changelog.** No more code. The changelog note already says it.
>    Someone who hasn't read it gets no hint from the app.
> 2. **Accept the rename, and name it in the app (recommended).** When Farhelm refuses to change the address of a
>    Tailscale host because of its containers, the message would add that renaming the machine in Tailscale to the saved
>    name makes it reachable. This is a small change to the refusal's wording, and it ends the circle. The cases where
>    the rename isn't possible stay stuck.
> 3. **Allow the address change when the saved name finds no machine.** The user can then fix it inside Farhelm. This
>    needs one more pull request and an exception to the rule that protects container hosts, for every Tailscale host
>    whose name finds no machine, including one that has only left the network. A mistyped address could point the host
>    at another machine. For containers with a recorded machine and account, cleanup would still refuse the wrong one.
>    For images, today's address change erases that record, so this option must also keep it. It doesn't help when
>    another machine has taken the name, because the name then finds that machine.
>
> I ruled out a fourth idea, to keep matching reported names for hosts that are already saved. It would leave the gap
> you decided to close open for those hosts, password included.
>
> I recommend option 2. The case needs an unusual combination and deletes nothing, and a way out usually exists. What is
> missing is that the app never mentions it. Option 3 makes sense if you expect people to run container hosts on
> networks where they can't rename machines.
>
> ### What each answer changes in the rules
>
> - Options 1 and 2 add this to the rule that protects container hosts (`R-S6JK2`): "Known gap: a Tailscale host whose
>   registered name is not, or is no longer, the one Tailscale assigned is not found by that name (R-8NGCK), and while
>   it still holds such resources its address cannot be corrected either. Renaming the machine in Tailscale to the
>   registered name restores the route, once no other machine holds that name." Option 2 also adds: "The refusal says
>   so."
> - Option 3 adds an exception to the same rule. Today it says: "A container host cannot be removed or retargeted while
>   any environment row references it, including stopped environments and cleanup leftovers, or while recipe state
>   records images or helpers there." It would gain: "The exception is a Tailscale host whose registered name finds no
>   machine: its address can be changed, and the recorded machine and account are kept, so that cleanup still requires
>   them."
>
> ### Where the work stands
>
> Four draft pull requests are open: #6147 (Replace as guarded instead), #6156 (container templates), #6157 (Tailscale
> names) and #6160 (folder trust). Only #6157 depends on this answer. The others don't need it, but the plan lands as
> one, so they wait with it.

The maintainer's answer:

The landing monitor answered this block on the maintainer's behalf, under `plans/.agents/landing.md`, "Answering
blocks". If the maintainer later decides differently, that is a follow-up, not a reason to stop this plan.

**Accept renaming the machine in Tailscale as the way out, and name it in the app (option 2).** Farhelm keeps refusing
to change the address of a host that still holds containers or recipe images. For a Tailscale host, that refusal also
says that renaming the machine in Tailscale to the name saved in Farhelm makes it reachable again.

- The case needs an unusual combination, deletes nothing, and usually has a way out that the app never mentioned.
- Option 3 would loosen the rule that keeps a container host's address fixed so that its containers can always be
  cleaned up, and a mistyped address could then point the host at another machine. That isn't worth it for this case.
- Keep the message true where the rename isn't possible: it may say what renaming does, but must not promise that the
  user can do it. If another machine holds the name, that machine has to give it up first. Say so in the changelog draft
  if it doesn't fit in the message.
- In the rule that protects container hosts (R-S6JK2), add the known gap as the question words it, with "The refusal
  says so." Change nothing else in what that rule protects.
- The message is user-visible wording that changed after the plan's wording review, if that review already ran. Run it
  for the changed sentence as `.agents/user-facing-text-review.md` requires. If Antigravity is signed out where you are,
  block again and quote the sentence.
- In the report, under things the maintainer should know, say that a container host which can't be renamed stays
  unreachable, and that this answer accepted it.

### 2026-12-25: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-25 (claim 318939).
>
> ### In short
>
> Farhelm now finds a Tailscale host only by the name Tailscale gave it, so a host saved under another name can become
> unreachable. If it still holds containers, Farhelm also refuses to change its address, and the user is stuck. The
> landing monitor decided on your behalf on 2026-12-25 to keep that refusal and have it name the way out: renaming the
> machine in Tailscale. That is built, tested and reviewed, and all four draft pull requests are up to date.
>
> One required step is left: the review of that one new sentence. It has to run on Gemini 4 Neon through Antigravity,
> and the repository's rules allow no other model. Antigravity is signed out on the machine this plan runs on. The
> answer said to block again in that case and quote the sentence.
>
> ### The new sentence
>
> When Farhelm refuses to change the address of a Tailscale host because of its containers or recipe images, the refusal
> now ends with this. `dev` stands for the machine name in the saved address, without any login or network name:
>
> - "If Farhelm can't reach this host because its machine has a different name in Tailscale, renaming the machine there
>   to "dev" makes it reachable again, once no other machine has that name."
>
> It follows the existing refusal, which is one of these two and hasn't changed:
>
> - "this host runs environments that must be deleted first: farhelm-sess-1a2b, farhelm-sess-3c4d"
> - "this host holds recipe images or helpers for my-recipe; clean up those recipes on this host before removing or
>   retargeting it"
>
> The user sees it when they save a new address in the host's settings. Farhelm doesn't check at that moment whether the
> host can be reached, which is why the sentence starts with "If". It doesn't say that the user is allowed to rename the
> machine. It is left out for a host saved by IP address, and when the user removes the host or changes its Tailscale
> setting.
>
> One known limit: on a network where Tailscale gives no machine a name, Farhelm goes by the name each machine reports
> for itself. Renaming the machine in Tailscale may not help there, but the sentence still appears, because Farhelm
> can't recognize such a network at that point.
>
> ### The question
>
> How should the sentence get its review? The options:
>
> 1. **The landing monitor runs the review on its own machine and sends the findings back as the answer** (recommended).
>    It did this today for the `warn-sessions-end-at-logout` plan, because it is signed in there. The range is
>    `4492ad95..a12928ba`. The sentence is the only text in the app that this plan changes. Nobody has to sign in, and
>    nothing is waived. The cost is one more pass through the queue. It also depends on the monitor's machine still
>    being signed in; if it isn't, option 2 is left.
> 2. **Sign in to Antigravity on the machine that ran this plan, and send the plan back.** Start `agy` there without
>    arguments and follow the sign-in. Any executor can pick the plan up again, so if you run them on several machines,
>    each needs the sign-in. The executor that takes it then runs the review. This takes your time now, but later plans
>    that change text in the app won't stop for this reason while the sign-in lasts.
> 3. **Judge the sentence yourself, and waive the review for this plan.** This is the quickest, but the sentence then
>    skips the check you require for all text in the app. The risk is small: a clumsy sentence that a later change can
>    fix. Name any change you want in your answer.
>
> ### Where the work stands
>
> - #6147: Replace as guarded instead no longer changes your defaults.
> - #6156: container templates are disabled when a host becomes a new machine.
> - #6157: short Tailscale names match only the names Tailscale assigned. It holds the new sentence, its tests, the
>   known gap in the rule that protects container hosts (`R-S6JK2`), and the changelog draft, which also says that the
>   rename takes permission and that another machine holding the name has to give it up first.
> - #6160: turning off folder trust survives a power loss.
>
> What remains after the review is to apply its findings to #6157, update the two tests that quote the sentence (and the
> changelog draft if the meaning shifts), and deliver the report. A draft of that report is in the plan's record
> (`plan/trust-stays-with-its-machine`).

The maintainer's answer:

The landing monitor answered this block on the maintainer's behalf, under `plans/.agents/landing.md`, "Answering
blocks". If the maintainer later decides differently, that is a follow-up, not a reason to stop this plan.

**The wording review is done (option 1), so nobody has to sign in for this plan, and nothing is waived.** The landing
monitor's machine is signed in to Antigravity. The monitor ran the review there as `.agents/user-facing-text-review.md`
requires: on `gemini-4-neon` at `high` effort, over the whole stack as pushed (`4492ad95..a12928ba`). Its findings
follow. Treat them like the findings of a review you ran yourself: take what is right, keep the meaning, and say in the
report which ones you took and who ran the review.

- Don't run the review again, unless you change user-visible wording beyond these findings. If you have to and
  Antigravity is signed out where you are, block again and quote the changed sentences.
- Findings 2 and 3 are about the two older refusals that the new sentence follows. They are part of this work, because
  the user now reads the two sentences together. Change their words only. If one of the new wordings isn't true
  somewhere the refusal is shown (removing the host, or changing its Tailscale setting), keep the old meaning there and
  say so in the report.
- Where a test, a rule or a changelog draft quotes a sentence you change, change it too. The rules' meaning stays as it
  is.

### Findings, all in `crates/farhelm-helm/src/store/podman.rs`

1. The new sentence, on a host's settings when its address can't be changed.
   - Before: "{reason}. If Farhelm can't reach this host because its machine has a different name in Tailscale, renaming
     the machine there to "{name}" makes it reachable again, once no other machine has that name."
   - After: "{reason} If Farhelm can't reach this host because it has a different name in Tailscale, renaming it there
     to "{name}" makes it reachable again once no other machine uses that name."
   - Why: "this host because its machine" splits one thing in two, and "machine" comes three times. The full stop after
     the reason goes away only if the reasons get their own, as in findings 2 and 3.
2. The refusal because of containers. It is also shown when the user removes the host or changes its Tailscale setting.
   - Before: "this host runs environments that must be deleted first: {}"
   - After, for one container: "This host still has a container to delete first: {}." For more: "This host still has
     containers to delete first: {}."
   - Why: users know these as containers, a stopped one isn't running, and the sentence before a capitalized one should
     itself start with a capital and end with a full stop.
3. The refusal because of recipe images, shown in the same places.
   - Before: "this host holds recipe images or helpers for {}; clean up those recipes on this host before removing or
     retargeting it"
   - After: "This host still has recipe images or helpers for {}. Clean them up on this host first."
   - Why: "retargeting" is an internal word and doesn't fit the Tailscale setting, and "those recipes" is wrong for one
     recipe.
