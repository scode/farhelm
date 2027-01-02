+++
summary = "The helm's top of the agent relay: every verb an agent may ask, confinement of session-owned origins, idempotency keys and their digests, created-reference validation, clone and Restart verbs routed through the same session functions as REST, listing caps, agent create/spawn resolution through templates, environment verbs, host add/edit/remove verbs, notify."
depends = ["crates/farhelm-helm/src/approvals","crates/farhelm-helm/src/client","crates/farhelm-helm/src/environment","crates/farhelm-helm/src/launches","crates/farhelm-helm/src/manager","crates/farhelm-helm/src/notices","crates/farhelm-helm/src/provisioning","crates/farhelm-helm/src/session_list","crates/farhelm-helm/src/sessions","crates/farhelm-helm/src/store","crates/farhelm-helm/src/tensorlake","crates/farhelm-proto","crates/farhelm-proto/src/gui_api","crates/farhelm-proto/src/launch"]
wire_depends = ["crates/farhelm-supervisor/src/service","crates/farhelm-supervisor/src/service/core","crates/farhelm-supervisor/src/service/status","crates/farhelm/src/agent"]
implements = ["agent-cli-core","agent-cli-launch","agent-cli-environments","agent-cli-approvals","destructive-consent","sessions-delete","sessions-restart","environments-sandbox-sessions","hosts-connection","templates","templates-quick-launch","open-url-and-tunnels","session-creation","session-identity","launcher-flow","launch-agent-options","notifications-alerts","session-status-row","direct-agents","harness-codex","harness-cursor","harness-grok","environments-containers"]
implements_rules = ["R-EY4Z6","R-7S8S4","R-MNKMN","R-XR5J9","R-ZKT83","R-06X43","R-W070H","R-PHXYW","R-W9SPS","R-VMD4Q","R-83Q6H","R-5ET5A","R-8885F","R-FZD2N","R-QK6P5","R-V1P6N","R-WJ1HG","R-YXP5M","R-8TTK1"]

[[owns]]
path = "crates/farhelm-helm/src/agent_launch.rs"
tag = "move"
reason = "agent create/spawn resolution through templates and the launcher"

[[owns]]
path = "crates/farhelm-helm/src/agent_requests.rs"
tag = "permanent"
reason = "module file beside its directory"

[[allowance]]
file = "CONTRACT.md"
kind = "size"
reason = "about seventy wire-facing rules for every agent verb (keys, digests, listings, environments, templates, hosts); splitting by verb family needs a module redesign"

[[allowance]]
file = "CONTRACT.md"
kind = "summary"
reason = "66 rule summaries come to 10.9 KB, over the 2.5 KB summary cap for a module CONTRACT; left for summary maintenance"

[[allowance]]
file = "INTERNALS.md"
kind = "summary"
reason = "35 rule summaries come to 5.7 KB, over the 3.0 KB summary cap for a module INTERNALS; left for summary maintenance"
+++

# Agent requests

What the supervisor relay, the `farhelm` command line agents run, and the rest of the helm may rely on when an agent's
request reaches the helm (`crates/farhelm-helm/src/agent_requests.rs`, with create, replace and spawn resolution in
`crates/farhelm-helm/src/agent_launch.rs`). The consent each acting verb needs is the approvals module's; what agents
see on the command line is in the agent-cli parts. Rules for changing the verb handlers are in this module's INTERNALS.

## Summary

**Trust and shared paths**

- R-DYWG3: The helm checks that an agent request's connection is still the current one for that host row.
- R-1QASV: The five lifecycle verbs (rename, stop, restart, replace, delete) and the two creating verbs (create, clone)
  go through the same helm functions as their REST routes, so shared refusals read exactly as in the UI, except that a
  restart refused because the target is working names `--stop-if-running`, and agent creates publish like the dialog's.
  Replace's refusals that point to an app control name the command-line way instead, and its partial outcome names both
  IDs.
- R-V6QWK: The failed request's class, not the verb's, picks the error vocabulary; clone's source listing failure is a
  retry-safe listing failure.

**Creating verbs, hosts and keys**

- R-AG9QY: Creating verbs answer with the distinct `Created` tag, and Replace with its own `Replaced` tag, which the CLI
  checks before printing an id. A keyed replay also arrives as `Created`.
- R-M0J81: Creating verbs name their target host by display name (`AgentHost::name`); registry IDs are not destination
  selectors.
- R-BKQQT: A host name matching two registered hosts is refused as a `Conflict` naming the collision, never resolved to
  one of them.
- R-1SJQ4: A registered host name with a control character cannot be named by an agent; the not-found refusal says so by
  count.
- R-XYRYT: An agent's key is stored on the target as
  `agent-v3-<SHA-256 of registry namespace, host entry UUID, session, agent ID if there is one, and key>`. Without an
  agent ID the hash stays byte for byte the same as before agents had IDs.
- R-AAMCS: A durable random registry namespace and the host entry UUID tie an approved retry to its registry and its
  logical host across adoption, so another registry or a host number reused after rollback cannot inherit it.
- R-K0DSQ: Adding the host entry UUID to keys means a keyed retry in flight across that upgrade needs approval again and
  creates anew (known gap).
- R-D59F5: A created session's ID and origin are checked at helm ingress with the bare-ID rule and refused, not
  sanitized, on failure.
- R-3ACJG: An accepted create reports `canonical_cwd`, which binds folder history to the destination the target
  supervisor actually accepted.

**Clone**

- R-8W6MT: Clone resolves the named source's live owner, drains its pinned connection and rechecks the owner before
  dispatch; it never uses the helm's cache.
- R-J3MR8: A clone whose result is the asking session or the named source is refused rather than reported, before
  anything durable is recorded for that result.
- R-AK4TN: A clone result is matched against the source and the asking session by id and reporting entry together; a
  keyed replay is never reported as a new child.

**Discovery**

- R-R1PFW: Agent discovery verbs answer from the helm's own listings, narrowed to what an agent can name and act on.
- R-MTH87: The agent session listing is the UI's whole-fleet listing cut at `LIST_SESSIONS_CAP` and at 6 MiB (the only
  second cut in any listing path), with `truncated` set when either cuts.
- R-Y95TV: The listing's per-session `agent` field is a closed-vocabulary label: the recorded launch type's word, or
  without one the integrated agent kind's word. It is `custom` for an undeclared command, any custom agent and a session
  with neither. Keep that agent's own label but omit `launch` while the launch is disputed (R-86HKJ). The separate
  `launch` field carries only the recorded agent type, custom agent ID, model, effort and permission word, and whether a
  wrapper is set. No session row carries a command, the composed command line, wrapper words or custom permission flags.
- R-BHDF1: A template catalog too big for one 8 MiB agent reply (about 130 max-size templates) is unsupported; agent
  template listing may fail (known gap).
- R-V03Z5: The agents listing is the built-in types then the helm's catalog in ID order, without configured commands;
  confined sessions get the same projection.

**Agent create and spawn**

- R-PNGFN: The helm resolves an agent's create from template names and launcher edits; an agent cannot supply raw
  start/resume commands under an agent launch's YOLO verdict.
- R-H2DPE: `farhelm agent create` and non-inheriting `farhelm spawn` send the helm launcher edits (templates in order,
  flags as `TemplateFields`, host name, whether it is a spawn), not a launch.
- R-EPJHB: The resolved CLI launch needs a folder (or for agent create a managed checkout via `--gh`/`--github`), plus
  an agent type or command and a YOLO answer; spawn refuses checkouts.
- R-ACPZM: Only `--command` sets the launch kind; agent-launch flags on a command template are refused naming the flag.
- R-D4D9C: `--model`/`--effort`/`--permissions default` reset a template's choice and `--no-resume-command` resets the
  resume command; the CLI cannot clear a template's declared agent type (accepted gap).
- R-215W0: A request's own `--title` is Fixed, applied in the helm (also for older CLIs); a template's name kind
  survives resolution.
- R-8AECG: A spawn's host is the asking session's own (a template host is then refused). Otherwise refuse a separate
  `--host` with a final recipe destination (R-D3FC0). For an ordinary host use `--host`, then a template's install among
  rows not in identity mismatch.
- R-D3FC0: Resolve destination assignments in template order. If the result is a sandbox or container, refuse a separate
  `--host` before approval or launch. Otherwise the flag wins even over a reinstalled or removed template host.
- R-5Z9R4: An inheriting spawn is placed the same way with its supervisor-filled launch; a host row that vanished during
  the request refuses it instead of falling back.
- R-73PH3: For a managed-checkout agent create, approval and create carry the resolved title and accepted path; no such
  create is retried automatically, and the keyed request identity stays the original intent.
- R-Q6W9B: A create with a prompt or named conversation uses a card kind that a window unable to show either supplied
  choice cannot decode. For Codex (Farhelm), authorize the command before inspecting the goal. Wrapper cards still
  require a direct Allow (R-H87KX). An active or unknown goal needs its own card kind and a separate direct Allow. Send
  the same inspection with the operation, even for an inactive goal.

**Keyed retries**

- R-SCFE9: The helm digests a dedicated versioned input: `agent_create_v1` (host name, templates, flags, whether it is a
  spawn) or `agent_clone_v1` (source, host, overrides), never `confirm_yolo`.
- R-791W0: The digest input's JSON is frozen because it lands in reservations that outlive builds: a new shape gets a
  new tag.
- R-0Z7AZ: The digest's SHA-256 travels as `request_fingerprint`; the supervisor stores ("agent_request_v1", digest) as
  the reservation fingerprint, so a retry after a template or source edit still replays (exception for a pending first
  attempt in detail).
- R-Y4BD2: The supervisor honors `request_fingerprint` only beside a key, never beside a managed checkout, and only from
  the helm's full-authority connection.
- R-A0RYG: An inheriting spawn sends no request fingerprint and keeps the resolved-launch fingerprint.
- R-DWH4Q: A managed-checkout agent create uses the frozen `agent_create_v1` digest as the checkout's `client_identity`,
  without a `request_fingerprint`.
- R-391QK: The helm still sends `key_lives_with_session` on a spawn's create, but the supervisor ignores it: every
  authorized keyed create gets session-lifetime key scope.
- R-AWEB0: If recovery removes the stranded row, the key replays that refusal for 24 hours for every create (spawn
  included); explicit Delete frees the key at once.
- R-EXKJD: Reservations from before protocol 43 hold resolved-launch fingerprints, so a retry spanning that upgrade is
  refused as key reuse, never duplicated.

**Environments**

- R-P0J9P: Each verb applies an origin's confinement where it resolves its host or target, before any card (per-verb
  behavior in detail).
- R-TQG7C: A confinement refusal is an ordinary `Unauthorized` agent error with one fixed message; no notification,
  metadata or acknowledgement, and the relay still fails closed without a helm.
- R-2Y9AW: A confined Delete of another session, or a confined Replace's removal of one, in the same environment is a
  session-only supervisor delete that never seals.
- R-9EWET: Agent Deletes and Replaces never pass through the user's environment Delete, which only an explicit user
  confirmation reaches.
- R-24Q9F: From outside an environment, an agent's Delete or Replace of a session-owned target is refused before any
  card, and session-owned rows stay out of `resolve_host` and template host identities.
- R-J23JK: Restart and Replace keep the actual sandbox host; ordinary creates reject session-owned hosts, except an
  agent create from inside that environment.
- R-5A0QJ: An agent's environment launch is its own verb, `AgentVerb::CreateEnvironment` (protocol 75), so an older helm
  fails to decode it instead of creating an ordinary session.
- R-4M20R: Clone of an environment session plans a new environment at the source's recipe and place with the source's
  launch and repository intent read live (a suspended or unreachable source is refused), and starts the copy in the new
  environment's home or its own checkout of the source's repository.
- R-TQM8X: Before showing an environment launch's card the helm checks the place's cached availability and the
  launcher's validation, so the user is not asked to approve a launch those checks would refuse.
- R-XRQAT: An environment launch's card is `ApprovalAction::LaunchEnvironment`, carrying the admission `CreationScope`
  under the `launch_environment_v2` wire kind tag for all new-environment cards, which `requires_direct_allow` and which
  an older UI fails to decode.
- R-4K56R: An agent's environment launch answer waits for the launch task's result.
- R-GX2TV: The helm waits for an approved environment launch's task until `ENVIRONMENT_LAUNCH_WAIT` (thirty minutes)
  after Allow, until a user's Delete or Replace of the asking session needs its fence (R-XMMNT), or until the asking
  connection ends. The first two answer `Timeout` saying the launch carries on. No end of this wait, nor of the relay's,
  cancels the helm-owned task.
- R-YJGJ9: Templates hold a recipe separately from the install-identity host field; both together make the Host field
  inapplicable.

**Templates written by agents**

- R-R06S3: Agent template writes (`TemplateCreate`, `TemplateEdit`, `TemplateDelete`; protocol 42) go through the same
  approval card as other agent actions.
- R-V36Z3: An agent's template edit is merged with the stored template before the card, so the card shows the whole
  result, including command text the listing withholds.
- R-FZ48T: An agent's ⚡ and number-key edits travel separately from template fields, because the bindings are fleet
  preferences, not composable template choices.
- R-3YGV0: The fields a template edit clears travel in their own strict payload, `TemplateFieldClear`, separate from
  `TemplateFields`. Clearing permissions clears their custom flags too.
- R-GCNBH: An agent write that changes a binding uses the distinct `TemplateWriteWithShortcuts` approval kind, whose
  card shows each change; an older UI cannot decode it.
- R-J058T: While a `TemplateWriteWithShortcuts` card waits, an older UI's approval-list decode fails and it keeps
  showing its last decoded list; accepted, not a supported downgrade.

**Host verbs**

- R-11H1F: An agent's host add is `AgentVerb::HostAdd` / `HostAddAccepted` with its own `host_add` approval tag, which
  always requires a direct Allow.
- R-DS99D: A host-add answer carries only the edited destination (and the Tailscale choice), required on a HostAdd Allow
  and refused on every other answer, bounded and nonempty.
- R-H4KCC: A HostAdd Allow's POST returns 204 only after the waiting handler took it and passed its final origin check;
  otherwise Gone, and no discovery probe may start.
- R-WBKFM: The Tailscale choice travels on the HostAdd request, card, answer and acceptance (a protocol bump, since an
  older helm would add an ordinary SSH host).
- R-1PKY9: The request only seeds the card and the dialog's checkbox; the dialog reads the checkbox once at Add, and the
  answer, the reply and the first probe use that value.
- R-XVDJH: An Add from a dialog reopened after a refused setup is an ordinary add the agent is not told about.
- R-F3NE7: Agent host edit and remove have their own verbs and approval kinds, always require a direct Allow, never
  offer Always allow, and the answer route refuses one.
- R-GT7BV: Host edit and remove cards have their own tags, so an older UI fails to decode them instead of offering Allow
  on a change it cannot show.

## Rules

### R-DYWG3: The arriving connection must still be current

Why: registry rows outlive the machines behind them.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::a_superseded_connection_is_refused

### R-1QASV: One path with REST

Each verb uses the corresponding REST operation's routing, supervisor call and result handling (R-86HKJ, R-D3VHJ). For
an unknown session, a disconnected host or a title the owning supervisor rejects, the refusal is the identical sentence
the UI would have shown, and a session an agent creates is seeded into the helm's cache and published exactly as one the
create dialog made.

Two kinds of shared refusal are reworded for the command line. The supervisor's `ErrorKind::RestartNeedsStopConsent`
asks for a confirmation a command line cannot give (R-R73TB). Replace's refusals that point to an app control, and its
partial outcome, use the command line's own words. Delete's and Replace's override refusals change only their kind and
keep the supervisor's words (R-BE18C). Checks the agent path makes before the shared operation (R-CRBR1 judged on the
last listed status, R-K5YDV) have their own wording.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::rename_refusal_reaches_the_agent_verbatim,
test:crates/farhelm-helm/src/agent_requests.rs::agent_restart_preserves_the_supervisors_consent_check,
test:crates/farhelm-helm/src/agent_requests.rs::a_create_refusal_from_the_target_reaches_the_agent_verbatim,
test:crates/farhelm-helm/src/agent_requests.rs::a_lifecycle_verb_on_an_unknown_session_is_not_found,
test:crates/farhelm-helm/src/agent_requests.rs::a_lifecycle_verb_on_a_disconnected_hosts_session_is_a_conflict, review

### R-V6QWK: The failed request decides the vocabulary

Clone is where the two come apart: it snapshots its source with an ordinary listing before any create is dispatched, so
a transport failure there is a listing's (retry-safe, with no remedy attached) even though the verb around it mutates.
The helm marks that phase at the read itself rather than inferring it at the classifier, since only the caller knows
which of its requests had nothing at stake.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::a_read_only_phase_of_a_mutating_verb_is_classified_as_a_listing,
test:crates/farhelm-helm/src/agent_requests.rs::a_dead_target_connection_is_classified_by_phase_and_verb_class

### R-AG9QY: The `Created` reply

`Created` carries the same payload as `Session`; the tag is the only thing separating "what your creating verb produced"
from "the row you changed". It is not a novelty claim: a create or clone carrying an idempotency key the target has
already served replays that session under this same tag.

enforced_by: test:crates/farhelm/tests/agent_cli.rs::a_session_reply_to_a_creating_verb_is_refused,
test:crates/farhelm-helm/src/agent_requests.rs::agent_replace_holds_both_steps_to_the_card, review

### R-M0J81: Hosts are named by display name

Registry IDs join host and session discovery and distinguish duplicate labels.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::create_resolves_by_alias_once_one_is_set,
test:crates/farhelm-helm/src/agent_requests.rs::create_on_the_raw_destination_is_refused_once_aliased,
test:crates/farhelm-helm/src/agent_requests.rs::create_on_an_unknown_host_name_is_not_found

### R-BKQQT: An ambiguous host name is refused

The refusal never picks whichever row the listing ordered first.

Why: display names are not unique by construction (the local row renders as `this machine`, and an ssh destination may
be spelled the same), and guessing between them would put a session on a machine nobody chose.

enforced_by: review

### R-1SJQ4: Host names an agent can never type

The relay refuses a control character in `--host`, so such a host can never be named. The refusal counts how many such
hosts exist, because the fix is a rename and an agent has no rename verb for hosts.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::the_unknown_host_refusal_names_hosts_that_can_never_be_targeted

### R-XYRYT: The stored key

Hash each string length-delimited, including the asking agent's ID when present. Otherwise two different pairs of agent
ID and key could yield the same input to the hash. Omit the field altogether for a first agent so a retry across the
update still finds the original session.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::agent_intent_keys_are_scoped_to_the_registry_host_and_session

### R-AAMCS: What scopes an agent key

Each helm database has a durable random namespace, minted at creation or migration, so a fresh registry cannot reuse an
earlier registry's approved retry when numeric host rows coincide. The entry UUID keeps approvals tied to the logical
host across adoption, and a host number reused after rollback cannot inherit another entry's approval.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::agent_intent_keys_distinguish_fresh_registries,
test:crates/farhelm-helm/src/store.rs::registry_namespace_is_durable_and_distinguishes_databases

### R-K0DSQ: Keys changed across the entry-UUID upgrade

Known gap: an in-flight keyed retry across this upgrade needs approval again and, if approved, creates a new session or
checkout instead of returning the earlier one.

enforced_by: review

### R-D59F5: Created references are checked at ingress

The check happens where the reply enters the helm: the ID and working copy origin each satisfy the same non-empty,
control-free, 40-byte bare-ID rule used for listed rows, including the refusal of `.` and `..`.

Why: the created ID has a machine consumer (it is printed on the CLI's stdout, where a newline would forge a second
line), and a scrubbed id is not the session's id, so everything done with it would address something that does not
exist.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::an_unusable_created_session_id_is_outcome_unknown_for_every_shape

### R-3ACJG: The accepted folder is the one recorded

`canonical_cwd` is the identity fact the target supervisor reports for the destination it accepted.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::a_replayed_keyed_create_records_the_sessions_own_folder

### R-8W6MT: Clone reads its source live

Why: a clone built from a cached row could copy a title or directory the session no longer has, or read from a host that
stopped owning it.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::clone_refuses_when_the_source_owner_changes_after_its_live_read,
test:crates/farhelm-helm/src/agent_requests.rs::clone_sends_the_source_launch_verbatim

### R-J3MR8: A clone whose result is its source or asker is refused

The refusal covers any result that R-AK4TN matches to the source or the asking session; a keyed replay is the case it
exists for.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::a_clone_that_replays_the_asking_session_is_refused,
test:crates/farhelm-helm/src/agent_requests.rs::clone_replay_refuses_both_source_and_caller_ids

### R-AK4TN: Clone results are matched by entry

Beyond R-J3MR8: a result matches when its id and reporting entry together identify the source or the asking session.
Equal bare suffixes on different entries are distinct sessions.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::clone_replay_refuses_both_source_and_caller_ids, review

### R-R1PFW: Discovery comes from the helm's listings

The two contractual narrowings are R-MTH87 and R-Y95TV.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::the_production_handler_lists_the_whole_fleet_with_its_flags,
test:crates/farhelm-helm/src/agent_requests.rs::hosts_are_projected_with_the_helms_own_phase_vocabulary

### R-MTH87: The agent session listing's cuts

`LIST_SESSIONS_CAP` is a few hundred rows. The 6 MiB encoded-byte allowance leaves the reply's envelope room under the 8
MiB frame limit: the helm stops projecting rows before the reply could exceed a frame. It is the one deliberate second
cut anywhere in the listing paths. A partial fleet listing is otherwise shaped exactly like a complete one, and "that
session does not exist" would be indistinguishable from "that session is past the cut".

Why: rows bound nothing about size. Session creation admits tens of kilobytes of caller-supplied text per row, and a
fleet of legally fat records would otherwise produce an answer no frame could carry, discarded whole and reaching the
agent as `Internal` rather than as the partial listing the verb promises.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::a_fat_fleet_is_cut_at_the_reply_byte_allowance,
test:crates/farhelm-helm/src/agent_requests.rs::a_fleet_past_the_row_cap_is_cut_at_the_cap

### R-Y95TV: The `agent` field is a closed vocabulary

`agent` is the word of the recorded launch type (the selection or a command's declaration), else of the integrated agent
kind the supervisor recorded, and never text derived from the invocation. A disputed launch of one agent (R-86HKJ) keeps
this word, since Restart with can't change the agent type (R-VE4WN). Never show one agent's word with another's ID. For
Grok, only a recorded unified choice yields `grok-build`. Even the program's basename is not safe, since a leading
`NAME=secret` assignment is the first word.

`launch` comes from the stored selection, never from the composed command. Model, effort and custom agent ID are text
the user typed, accepted under R-51PNZ. Leave `launch` out while the launch is disputed (R-86HKJ).

Why: users put credentials in command lines, this listing is readable with any one attached session's credential, and
its reader is a model that will quote what it read.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::session_labels_follow_the_recorded_agent_type,
test:crates/farhelm-helm/src/agent_requests.rs::session_labels_never_come_from_the_command_line,
test:crates/farhelm-helm/src/agent_requests.rs::disputed_launches_keep_their_agent_labels,
test:crates/farhelm-helm/src/agent_requests.rs::grok_session_labels_and_offers_follow_the_recorded_launch,
test:crates/farhelm-helm/src/agent_requests.rs::session_listing_withholds_commands_wrappers_and_permission_flags,
test:crates/farhelm-helm/src/agent_requests.rs::listed_launch_distinguishes_custom_agents_and_shells,
test:crates/farhelm-helm/src/agent_requests.rs::listed_launch_keeps_missing_and_unsupported_permissions_absent,
test:crates/farhelm-helm/src/agent_requests.rs::listed_launch_waits_for_confirmation_after_a_dispute

### R-BHDF1: Template catalogs past one frame

Known gap: agent template listing may fail for a catalog whose listing exceeds one reply frame, until templates are
removed. The GUI's template listing is unaffected by that frame limit.

enforced_by: review

### R-V03Z5: The agents listing

Beyond R-V2D8N (the agents listing omits configured commands): the projection is `LaunchHarness::BUILT_INS` followed by
the custom-agent catalog, into a dedicated `AgentListingEntry`. Model, effort and initial-prompt support come from the
selected type. For a custom agent, named starts (an existing conversation) use the registration's resumption setting.

enforced_by: review

### R-PNGFN: The helm composes an agent's launch

The request is described in R-H2DPE. The helm resolves it to either a command launch, whose YOLO answer comes from the
declaration or an explicit answer, or an agent launch, whose commands it composes from the agent type and its choices
exactly as for the launcher.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::a_template_supplies_the_launch_folder_title_and_host,
review

### R-H2DPE: What a create sends

`AgentVerb::Create` (protocol 40) carries the template names in order, the flags as one more
`farhelm_proto::launcher::TemplateFields` (`--cwd` as the destination folder, `--title` as the name), an optional host
name, and for a spawn a placement, which marks it as created on the asking session's own host.

enforced_by: test:crates/farhelm/tests/agent_cli.rs::create_sends_every_flag_and_prints_only_the_new_id_on_stdout,
test:crates/farhelm-helm/src/agent_requests.rs::a_template_supplies_the_launch_folder_title_and_host

### R-EPJHB: What a resolved launch needs

Beyond R-MENHR (agent create's managed checkout through `--gh`/`--github`): `--gh` sets `TemplateDestination::Github`
and conflicts with `--cwd`.

enforced_by:
test:crates/farhelm-helm/src/agent_launch.rs::a_launch_without_its_required_fields_is_refused_naming_the_flag,
test:crates/farhelm-helm/src/agent_requests.rs::create_with_no_launch_is_refused

### R-ACPZM: Only `--command` sets the launch kind

The agent-launch flags leave the kind alone, so on a command template they are refused naming the flag, as the same edit
is refused in the launcher.

enforced_by: test:crates/farhelm-helm/src/agent_launch.rs::refusals_name_the_template_or_flag_at_fault, review

### R-D4D9C: Resetting a template's choices

`default` is sent as `null`; an omitted flag sends nothing.

Accepted gap: the CLI has no way to clear a command launch's declared agent type that a template set.

enforced_by: test:crates/farhelm-helm/src/agent_launch.rs::flags_edit_the_templates_result_and_win_over_it, review

### R-215W0: A request's title is exact

Beyond R-2G3Q7 (fixed template names and `--title` stay exact): `agent_launch::Resolution` carries the template's name
kind, and the helm sets a request's own title to Fixed when it applies the request flags.

enforced_by:
test:crates/farhelm-helm/src/agent_launch.rs::template_name_kinds_survive_resolution_but_request_titles_are_fixed

### R-8AECG: Where a create lands

Beyond R-4FDET (spawn refuses a template that sets a host): for a spawn, the template's host is refused through the
launcher's host-fixed rule. An ordinary create checks the final template placement before using the flag (R-D3FC0).

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::a_spawn_creates_on_its_own_host,
test:crates/farhelm-helm/src/agent_requests.rs::a_template_host_that_now_reaches_another_install_is_refused

### R-D3FC0: An explicit `--host` overrides only an ordinary host

Keep a template's host assignment when applying the templates because it can replace an earlier recipe. With `--host`,
that assignment need not identify a current install. Only the flag selects the install. If a recipe survives instead,
give the remedy in R-RWJSJ.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::an_explicit_host_wins_over_a_templates_host,
test:crates/farhelm-helm/src/agent_requests.rs::a_host_flag_cannot_bypass_a_recipe_template,
test:crates/farhelm-helm/src/agent_launch.rs::placement_templates_stack_and_the_last_one_decides

### R-5Z9R4: Inheriting spawns

An inheriting spawn is `--inherit-agent`.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::an_inherited_spawn_creates_the_supplied_launch_on_its_own_host, review

### R-73PH3: No automatic retries

Beyond R-WYPWZ (only previews search for a free name, and a create that loses its approved directory never resubmits
automatically): the keyed request identity is the request as sent (R-SCFE9, R-DWH4Q), not what it resolved to.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::template_base_checkout_names_are_previewed_before_approval_and_replayed,
review

### R-Q6W9B: Card kinds for initial prompts and named starts

An older window could ignore a new field on a card it already understands. Even a window that shows the first message
(R-1K3Z6) could then let the user approve sending it without seeing the target conversation (R-PQBQ7). The same risk
applies to spawn, which goes through the helm as a create (R-BE7NZ).

Wrapper cards still require a direct Allow (R-H87KX). For Codex (Farhelm), authorize the command for Restart or a create
or spawn with a named conversation before inspecting the goal (R-C5P91). Recheck the asking and destination connections
across both waits. An active or unknown goal gets `LaunchWithGoal` or `RestartWithGoal` so a window unable to warn that
work and spending may start before the first prompt cannot approve it. Keep the conversation ID and goal state on the
card, along with any initial prompt and wrapper warning. The helm keeps the inspection across the wait and sends it with
the operation. The asking agent supplies no part of the goal decision.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::named_spawn_approval_keeps_the_inspected_goal,
test:crates/farhelm-proto/src/approvals.rs::goal_cards_require_a_window_that_can_warn,
test:crates/farhelm-helm/src/agent_requests.rs::initial_prompt_create_cards_show_and_dispatch_the_same_message,
test:crates/farhelm-helm/src/agent_requests.rs::named_launch_cards_show_and_dispatch_the_same_conversation,
test:crates/farhelm-proto/src/approvals.rs::initial_prompt_cards_fail_an_older_action_decoder

### R-SCFE9: The request digest

The input is `agent_requests::AgentRequestDigest`. `agent_create_v1` holds the `--host` name, the template names in
order, the flags as `TemplateFields`, the `--conversation` value when one is given, and whether it is a spawn. Its
`parent` member is always null and stays because the JSON is frozen (R-791W0). `agent_clone_v1` holds the source
session, the host name and the `--cwd`/`--title` overrides as given. Neither holds the `confirm_yolo` field an older CLI
may still send.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::agent_request_digests_follow_the_request_as_sent

### R-791W0: The digest is frozen

`TemplateFields` is the one protocol type inside it. That is safe because its JSON is already the stored template format
and omits unset fields, so a launcher field added later leaves existing digests alone.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::agent_request_digests_follow_the_request_as_sent, review

### R-0Z7AZ: The fingerprint replaces the resolved fields

The SHA-256 is of the digest input's JSON, and travels beside the asker-scoped key as
`CreateSession::request_fingerprint`. A retry that resolves differently replays while its retry record is retained.
Delete prunes that record like any other reservation. A create the first attempt left pending is not replayed on the
retry's resolution: it is relaunched from its stored row only when launch, folder and title agree, and is otherwise
refused (R-1F0W7, R-WS66A).

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::a_keyed_create_sends_its_request_digest_across_a_template_edit,
test:crates/farhelm-helm/src/agent_requests.rs::a_keyed_clone_sends_its_request_digest_across_a_source_change,
test:crates/farhelm-supervisor/src/service/core.rs::an_agent_create_is_matched_by_its_request_fingerprint_not_its_launch

### R-Y4BD2: Who may send a request fingerprint

A session-authenticated create is refused before any field is read (protocol 41), so only the helm can send one.

enforced_by:
test:crates/farhelm-supervisor/src/service/handlers.rs::a_request_fingerprint_beside_a_fresh_checkout_is_refused, review

### R-A0RYG: Inheriting spawns keep the launch fingerprint

Beyond R-3VCPS (a keyed `spawn --inherit-agent` retry is compared by its inherited launch): an inheriting spawn is the
exception to R-0Z7AZ, so its keyed create carries no `request_fingerprint`.

enforced_by: review

### R-DWH4Q: The managed-checkout identity

enforced_by: review

### R-391QK: A vestigial key marker

Beyond R-9W2C0 (agent create and clone keys live as long as the created session): the field (protocol 40) remains
accepted on the wire, and the supervisor ignores whether it is present.

enforced_by:
test:crates/farhelm-supervisor/src/service/handlers.rs::every_helm_create_key_has_the_created_sessions_lifetime

### R-AWEB0: A stranded row's refusal

Beyond R-EVMXY (refusals with no session are replayed for 24 hours): after expiry the next retry creates afresh from the
request as it resolves then.

enforced_by: review

### R-EXKJD: Reservations from before request fingerprints

Beyond R-J3J0B (old-shape reservations are refused as key reuse and never run twice).

enforced_by: review

### R-P0J9P: Confinement per verb

Beyond R-8WQ9G (what spawn and agent create do from inside an environment): listings filter to the origin host;
lifecycle verbs compare the resolved target's host with the origin's; create resolves an absent or own-named host to the
origin and refuses any other host, any template or flag that sets one, or a recipe target. Replace refuses any template
that sets a host or a recipe target the same way. Clone, the template verbs and the host verbs refuse outright. All of
this happens before any approval card.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::confined_agents_reach_only_their_own_environment,
test:crates/farhelm-helm/src/agent_requests.rs::confined_requests_still_ask_on_the_environment_hosts_card

### R-TQG7C: The confinement refusal

Beyond R-G8KPB (an environment-scope refusal adds no notification): the error kind is `Unauthorized`.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::confined_agents_reach_only_their_own_environment, review

### R-2Y9AW: Deleting a neighbour inside the environment

Beyond R-CH25D (from an environment, lifecycle verbs act only on sessions in that environment): it is the same
supervisor operation Replace uses for its source.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::confined_agents_reach_only_their_own_environment,
test:crates/farhelm-helm/src/agent_requests.rs::agent_replace_keeps_the_asking_environment, review

### R-9EWET: The environment Delete is the user's

The user's environment Delete is `sessions::sandbox::delete_whole_environment`.

enforced_by: review

### R-24Q9F: Session-owned targets from outside

Beyond R-Y6BQB (such entries are absent from agents' host listings and refused as `--host`).

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::ordinary_agents_cannot_delete_or_target_other_environments

### R-J23JK: Session-owned hosts as destinations

Beyond R-E9HP7 (only the environment's own launch, Restart, Replace and agents use a disposable host): the host is kept
internally.

enforced_by: review

### R-5A0QJ: The environment launch verb

The verb names a recipe and, for a container, the container host's display name. It is a verb of its own rather than a
field on `AgentVerb::Create`.

Why: a helm that predates it fails to decode the request instead of ignoring the placement and creating an ordinary
session.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::environment_launches_always_ask_and_deny_creates_nothing,
review

### R-4M20R: Cloning an environment session

Beyond R-PQX7A (clone targets the source's recipe at the source's place, carrying its launch and repository intent, and
starts in the new environment): the clone builds the same plan as an environment launch from the source's row (recipe
and place) and its launch and repository intent. The launch and repository intent are read live from the owning
supervisor as ordinary clone reads them, since a cached launch may not be the session's current one. A suspended or
unreachable source is refused until it is resumed. The copy starts in the new environment's home, or in its own checkout
of the source's repository when the source has one, never in the source's directory (R-06X43 covers ordinary hosts
only).

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::an_environment_clone_rechecks_its_source_owner_after_the_allow,
test:crates/farhelm-helm/src/agent_requests.rs::an_environment_clone_keeps_a_launch_todays_catalog_would_refuse

### R-TQM8X: Environment launches are checked before the card

The launcher's validation is its own environment-launch validation. These checks do not cover what changes after the
card is shown: an approved launch can still be refused before it starts, for example when its container place changes
while the card waits or after Allow.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::environment_launches_refuse_what_they_cannot_honor_without_a_card,
test:crates/farhelm-helm/src/agent_requests.rs::oversized_snapshot_refuses_agent_launch_before_the_card,
test:crates/farhelm-helm/src/agent_requests.rs::a_recipe_that_cannot_run_there_is_refused_without_a_card

### R-XRQAT: The environment launch card

Beyond R-YKJJ5 (the new-environment card uses a kind an older UI cannot decode): `ApprovalAction::LaunchEnvironment`
carries the exact `CreationScope` passed to admission (R-6CE4M) under the single wire kind tag `launch_environment_v2`
for both Tensorlake sandboxes and Podman containers, so an older UI decoding `launch_environment` fails to decode the
approval list rather than offering Allow without showing bound machine size and conditional billed preparation.

enforced_by: test:crates/farhelm-proto/src/approvals.rs::environment_launch_cards_fail_an_older_decoder_and_force_allow,
test:crates/farhelm-helm/src/agent_requests.rs::environment_launches_always_ask_and_deny_creates_nothing,
test:crates/farhelm-helm/src/agent_requests.rs::agent_allow_refuses_a_changed_size_even_with_skip_enabled

### R-4K56R: The answer is the launch's result

Beyond R-J2P84 (the command waits and prints the new session's ID): the result is the new session's ID.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::an_allowed_environment_launch_runs_the_launch_task,
test:crates/farhelm-helm/src/agent_requests.rs::an_allowed_container_launch_answers_with_the_new_session

### R-GX2TV: The helm's own bound on that wait

Beyond R-003Z9 (after Allow the helm runs the launcher's launch task): the allowance is the one the relay adds for
environment launches (`ENVIRONMENT_LAUNCH_WAIT`), so the agent normally hears the helm's `Timeout` before its relay
gives up. A user's Delete, or a user's Replace's removal, of the asking session ends the wait early with the same
`Timeout` kind. An agent's Delete or Replace does not.

When the asking connection ends, nobody is left to answer. The wait ends there too. Only a failure eligible under
R-6Y7V6 reaches the notices bell.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::retiring_the_asking_connection_ends_the_wait_for_an_environment_launch,
test:crates/farhelm-helm/src/agent_requests.rs::a_users_delete_or_replace_ends_the_wait_for_an_environment_launch,
test:crates/farhelm-helm/src/agent_requests.rs::an_agents_delete_leaves_the_wait_for_an_environment_launch_running,
test:crates/farhelm-helm/src/approvals.rs::only_a_mark_that_ends_launch_waits_ends_one, review

### R-YJGJ9: Recipe and host in templates

Beyond R-43XN2 (templates keep a recipe and place apart from host identity): shared template application treats them as
one placement choice.

enforced_by: review

### R-R06S3: Template writes are carded

Beyond R-RS4TZ (template writes are acting verbs that ask for the user's approval): the verbs came in protocol 42.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::template_writes_create_merge_and_delete

### R-V36Z3: The card shows the whole template

The merge happens before the approval card is built.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::a_template_write_card_shows_the_whole_template,
test:crates/farhelm-helm/src/agent_requests.rs::the_templates_listing_withholds_command_text

### R-FZ48T: Bindings travel apart from template fields

They have travelled separately since protocol 60.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::agent_template_shortcut_only_edit_and_listing

### R-3YGV0: Removing fields on edit

`TemplateFields` already uses absent for "not given" and null for a reset (R-TQZ9Q), so it has no value left for
"remove". It is also the stored template format (R-ZRHPM), where a removal means nothing. Clears are merged before the
card is built, so the card shows the result (R-V36Z3).

enforced_by: test:crates/farhelm-proto/src/lib.rs::template_edit_round_trips_clears_and_refuses_unknown_fields,
test:crates/farhelm-helm/src/agent_requests.rs::agent_template_edits_clear_only_the_requested_choices

### R-GCNBH: The shortcut-changing card

Beyond R-Z7K9Q (template-write cards show the whole result and any ⚡ or key moves): the distinct kind is what keeps an
older UI from approving it.

Why: so an older UI cannot approve a move it cannot show.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::a_shortcut_card_shows_moves_and_refuses_stale_bindings,
test:crates/farhelm-proto/src/approvals.rs::shortcut_template_cards_fail_an_older_action_decoder

### R-J058T: Older UIs and the shortcut card

As with `LaunchWithPrompt`, the older UI fails the whole list. This is the accepted older-UI behavior under the
product's upgrade rule, not a supported downgrade path.

enforced_by: test:crates/farhelm-proto/src/approvals.rs::shortcut_template_cards_fail_an_older_action_decoder, review

### R-11H1F: The host-add verb

Beyond R-P0GA9 (host add, edit and remove always need the user's own Allow): the verb came in protocol 64.

enforced_by: test:crates/farhelm-proto/src/approvals.rs::host_cards_fail_an_older_decoder_and_force_allow,
test:crates/farhelm-helm/src/agent_requests.rs::host_cards_refuse_always_allow_and_a_denial_changes_nothing

### R-DS99D: The host-add answer

The Tailscale choice has been part of the answer since protocol 92. The text is checked before the entry is taken. The
alias stays in the dialog's ordinary add binding; it is not part of the answer.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::host_add_validates_edits_and_has_one_receipted_winner,
test:crates/farhelm-helm/src/approvals.rs::foreign_host_add_payload_preserves_other_cards

### R-H4KCC: The host-add receipt

A HostAdd Allow carries a oneshot receipt with its destination. A failed send, expiry, or dropped receipt returns Gone.
Sending the positive receipt is the last fallible approval step, with no intervening await or later origin veto. For
other actions the waiter sends its receipt when it takes the answer.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::host_add_origin_loss_before_receipt_refuses_both_sides,
test:crates/farhelm-helm/src/approvals.rs::host_add_failed_send_and_dropped_receipt_are_gone,
test:crates/farhelm-helm/src/approvals.rs::expired_host_add_cannot_acknowledge_a_late_answer

### R-WBKFM: The Tailscale bit

The `tailscale` field is on `AgentVerb::HostAdd`, the `host_add` card, `HostAddAnswer` and `HostAddAccepted`, all since
protocol 92.

Why: an older helm would have dropped the request's Tailscale bit and added an ordinary SSH host.

enforced_by: test:crates/farhelm/tests/agent_cli.rs::host_add_sends_the_tailscale_request_and_reports_the_users_choice,
test:crates/farhelm-proto/src/lib.rs::host_verbs_wire_shapes_and_authority_are_explicit, review

### R-1PKY9: The user's Tailscale choice wins

Beyond R-DJJX6 (Add answers Allow with the dialog's current values): the dialog reads the checkbox with the fields when
Add is pressed, so the reply reports what the approved add's first probe uses.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::host_add_tailscale_is_checked_before_the_card_and_answered_by_the_user,
review

### R-XVDJH: A reopened dialog's Add

This is as it already was for the destination.

enforced_by: review

### R-F3NE7: Host edit and remove are direct-Allow

Beyond R-P0GA9 (host changes always need the user's own Allow): the verbs are `AgentVerb::HostEdit` and `HostRemove`
(protocol 63), answered by `AgentReply::HostEdited` and `HostRemoved`, with the kinds `ApprovalAction::HostEdit` and
`HostRemove`. Both return true from `ApprovalAction::requires_direct_allow`, the mechanism agent-supplied wrappers
already used, so `approvals::ask` cards them even when the host's command setting is on.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::host_cards_refuse_always_allow_and_a_denial_changes_nothing,
test:crates/farhelm-helm/src/agent_requests.rs::host_edit_always_asks_and_writes_only_the_cards_fields

### R-GT7BV: Host edit and remove cards fail old decoders

enforced_by: test:crates/farhelm-proto/src/approvals.rs::host_cards_fail_an_older_decoder_and_force_allow
