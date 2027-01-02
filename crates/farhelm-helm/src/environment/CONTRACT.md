+++
summary = "Disposable environments across providers: the EnvironmentProvider seam and exhaustive decision homes, rows and bindings, status policy, ownership and the seal, environment Delete, environment sessions, shared recipe catalog, build registry and prepared artifacts, outbound tunnels shared with ordinary SSH hosts; and the rootless Podman provider (probe requirements, place claims, per-command identity checks, scoped containers, managed images and Rebuild, leftovers, Suspend/Resume)."
depends = ["crates/farhelm-helm/src/approvals","crates/farhelm-helm/src/client","crates/farhelm-helm/src/credentials","crates/farhelm-helm/src/manager","crates/farhelm-helm/src/notices","crates/farhelm-helm/src/provisioning","crates/farhelm-helm/src/session_list","crates/farhelm-helm/src/sessions","crates/farhelm-helm/src/store","crates/farhelm-helm/src/tensorlake","crates/farhelm-proto","crates/farhelm-proto/src/gui_api","crates/farhelm-proto/src/launch","crates/farhelm-common"]
wire_depends = ["crates/farhelm-supervisor/src/service","crates/farhelm-supervisor/src/service/sweep"]
implements = ["environments-sandbox-sessions","environments-recipes","environments-containers","environments-credentials","agent-cli-environments","agent-cli-approvals","sessions-lifecycle","sessions-delete","destructive-consent","tensorlake-hosts","launcher-flow","security","hosts-connection","host-operation-waits","harness-cursor","harness-grok"]
implements_rules = ["R-6R5W6","R-A39SS","R-CC2S1","R-K8ZS0","R-RZCKS","R-15NM7","R-87FAP","R-YRP81","R-JPHQX","R-9Z36J","R-QSAZ4","R-4MQ7F","R-X1JQC","R-C5RDQ","R-Q8HQG","R-08DR0"]

[[owns]]
path = "crates/farhelm-helm/src/sessions/sandbox.rs"
tag = "move"
reason = "environment session routes (create, Delete, Stop and suspend)"

[[owns]]
path = "crates/farhelm-helm/src/store/environment_history.rs"
tag = "permanent"
reason = "reusable environment history table; persistence stays under store/"

[[owns]]
path = "crates/farhelm-helm/src/store/podman.rs"
tag = "permanent"
reason = "(from podman) Podman place and binding tables; persistence stays under store/"

[[owns]]
path = "crates/farhelm-helm/src/tensorlake/tunnel_process_tests.rs"
tag = "move"
reason = "recipe tunnel lifetime tests"

[[owns]]
path = "crates/farhelm-helm/src/tensorlake/tunnel_relay_tests.rs"
tag = "move"
reason = "recipe tunnel relay tests"

[[owns]]
path = "crates/farhelm-helm/src/tensorlake/tunnels.rs"
tag = "move"
reason = "outbound tunnels shared by both providers and ordinary SSH hosts"

[[allowance]]
file = "CONTRACT.md"
kind = "size"
reason = "about 85 consumer rules: the provider seam, dispatch rules for shared code, and every environment route (launch, Suspend/Resume, Delete and the seal, recipes, leftovers); splitting needs a module redesign"

[[allowance]]
file = "CONTRACT.md"
kind = "summary"
reason = "85 rule summaries come to 13.1 KB, over the 2.5 KB summary cap for a module CONTRACT; left for summary maintenance"

[[allowance]]
file = "INTERNALS.md"
kind = "size"
reason = "about 98 rules for both providers (rows and the seal, host removal, the recipe registry, Podman claims, identity checks, containers, images and tunnels); splitting the Podman provider into its own module is a redesign"

[[allowance]]
file = "INTERNALS.md"
kind = "summary"
reason = "98 rule summaries come to 14.2 KB, over the 3.0 KB summary cap for a module INTERNALS; left for summary maintenance"
+++

# Disposable environments: contract

What the rest of the helm and the GUI may rely on, and must do, around disposable environments: the provider seam that
Tensorlake and Podman implement, the dispatch rules code outside the seam follows, environment host rows, and the routes
for environment launches, Suspend and Resume, environment Delete and the seal, shared recipes and container leftovers.
The product promises are the environments parts this module implements. The Tensorlake provider's own rules (its
account, API client, adding hosts, snapshot builds and prepared snapshots, which keep their own billing and ownership
rules) are in `crates/farhelm-helm/src/tensorlake`.

## Summary

**The provider seam**

- R-8HBF7: Tensorlake and Podman implement one helm-owned provider abstraction; every environment runs an ordinary
  supervisor, and its session-owned host row reuses the ordinary host machinery (list in detail).
- R-YVY2M: Provider-specific work stays at the provider boundary in the helm; the supervisor has no provider-specific
  launch, terminal or lifecycle mechanism.
- R-C01GH: Each provider implements every operation of the provider I/O trait, including confirmed, idempotent
  destruction (list in detail).
- R-QCJBG: Each provider has a required connected hook that acquires connection-scoped credential and tunnel leases.
- R-BB9ZC: Rebuild is a required provider operation that returns once the work is admitted or joined, not when it ends,
  and reads the current recipe definition.
- R-JXS9S: The provider trait is the status source for every environment.
- R-98BXK: A status lookup reports a successful status separately from an unanswered lookup, so a successful unknown
  state is never mistaken for an API failure.
- R-K6QAM: Environment status distinguishes Running, Changing, Suspending, Suspended, Stopped, Missing, not found and an
  unknown provider state (provider mapping in detail).
- R-JKZVP: `EnvironmentHostView.running_state` reports Running, Uncertain or NotRunning from the binding, actor state
  and latest provider observation. A blocked dial alone never proves an environment stopped.
  `ProviderKind::running_cost` decides whether running it incurs charges.
- R-BJG4Y: An unknown vendor state is not usable and is never dialed.
- R-3RFY3: An unanswered status lookup dials anyway for Tensorlake once setup has recorded the install locations
  (R-W601X), showing the API error only if that dial fails, and retries later for Podman.
- R-HMJBJ: Destruction returns provider-confirmed cleanup evidence before the store forgets a resource row; a missing
  resource counts as destroyed, for Tensorlake only when a key known to reach it says so. Forgetting a sandbox that no
  saved key can confirm (R-ZSN74), or a gone container host (R-S6JK2), is not destruction and claims no such evidence.
- R-VD530: A rootless Podman environment runs its supervisor inside the container, and its sessions and terminals use
  ordinary host paths.

**Provider dispatch outside the seam**

- R-0GR9Q: Provider decisions live in named exhaustive homes (list in detail); code outside them asks a home rather than
  deciding by provider.
- R-H9ZJQ: Shared code never compares individual providers, matches a subset of providers, or hides a new provider under
  a wildcard arm.
- R-C2J4H: Per-provider wording, marks and help in the UI live in one exhaustive UI module.

**Places, rows and host kinds**

- R-A4RH6: A place names its provider (the Tensorlake account, or a local or SSH host holding rootless Podman storage),
  and a launch target is recipe plus place as one choice.
- R-QDM1V: The host kind has a Podman variant beside Tensorlake with exhaustive named predicates; only Local and
  ordinary SSH hosts may hold environments.
- R-F45Q3: Host kind, environment name and provider are decoded together by one function that refuses unknown provider
  spellings.
- R-CFBYM: Every reader of `hosts` derives the Tensorlake host kind through the common kind, name and provider decode,
  never from `kind` alone.
- R-EH3SH: A Podman environment row keeps `kind = 'ssh'` with a unique synthetic destination that the SSH-host add path
  refuses and nothing dials.
- R-2TAVV: The credential SQL guard on a non-null `tensorlake_sandbox` admits environment credential delivery for both
  providers.
- R-F9GHF: An environment's ownership is independent of which sessions are members of it.
- R-6A9D5: User-owned environment hosts are Tensorlake-only; there is no user-owned Podman host.
- R-T7Y68: Hosts and the sidebar attention list show session-owned sandbox hosts as ordinary rows with ordinary
  remedies; there is no second diagnostic projection or management path.

**Creation consent**

- R-623VR: For each supported recipe, place and ownership, the provider projects local prerequisites, estimated work,
  applicable resources, billing and confirmation policy. The helm admits only the disclosed scope or a currently
  authorized skip. It checks eligibility directly and keeps the scope through execution. Estimates can change within
  that scope. Only an explicit build allowance permits starting a missing build. Agent launches require their separate
  Allow (R-VC2HW), never a client claim or a skip. For billed user confirmations, Add host and the launcher share a
  summary of work, resources, possible charges, pricing, both idle policies and deletion terms. Reruns use recorded
  ownership.

**Launching an environment session**

- R-74FT7: An environment session create answers 202 with `{host_id, run_id}` once admitted; its outcome lands on that
  run in the pushed host progress. On failure the run carries the full reason under R-0NTQR.
- R-0NTQR: Clients show the failed launch run's complete message without adding a lead. It starts with "Not launched."
  unless `outcome_unknown` is set. Set it for a panicked launch (R-7K6YC) and when a dispatched create gets no usable
  answer and cleanup fails. In the latter case say the session may have started and to check Hosts before deleting or
  launching again. Name what cleanup failed and why without assuming the environment still exists.
- R-DW79S: If a new environment's supervisor does not connect in time, the failed launch includes the public connection
  error its host still shows from after Attach began, if any, without advice or promises that need the removed machine
  or Hosts entry. Other runs keep the plain timeout.
- R-F49YG: On completion the client looks for the new session by reading `GET /api/sessions?host=<host_id>`, not from
  the pushed session list.
- R-4WPC7: When cleanup removes the host, the failed launch's run stays listed in host progress under that host's id
  until the helm restarts, a bounded number of them, never dropping one whose cleanup still runs. Host ids are never
  reused. If cleanup fails, the retained host's own run carries the failure and its reason.
- R-7K6YC: A launch task that panics ends its run failed ("ended without a result") and marks it `outcome_unknown`;
  clients branch on the marker, not the words.
- R-HDMPT: If a run the client waits for has left the listing, the client cannot learn how the launch ended; Hosts shows
  whatever environment it left (known gap).
- R-HGDWZ: What an environment create refuses before admission is an ordinary reply with nothing registered (list in
  detail). For billed user creation the helm checks the answered scope or current skip authorization.
- R-55JHY: A recipe launch has its own protected route and never falls through to ordinary session creation.
- R-428V4: A sandbox launch requires a Tensorlake API key, a readable local SSH key pair and a built snapshot; a local
  key does not prove the account registered it.
- R-HMWNP: An SSH public-key refusal during a sandbox launch offers the key-registration remedy.
- R-S8H3A: A normal sandbox launch that fails before a confirmed create reply tries whole-sandbox cleanup; the host row
  stays if cleanup cannot complete.
- R-JT4JY: A lost sandbox create reply gets no special reconciliation; the new sandbox may be destroyed by the failed
  launch's cleanup (known gap).
- R-VMK55: Environment launches have no launch journal, request fingerprint, exactly-once guarantee or startup
  continuation worker.

**Suspend, Resume and Stop and suspend**

- R-5KNES: Under the provisioning lock and connection hold, every provider records a confirmed suspension's time and
  cause together. Neither field authorizes dialing. Repeating Suspend preserves current attribution, including an
  unknown cause. Resume or a newer Running observation retires both fields.
- R-43KJ4: The transient environment lifecycle host state carries its direction, request or observation time and
  start-from-stopped flag under wire phase `environment-changing`. A retained ownership refusal carries its own
  suspension observation instead (detail).
- R-BN33Z: Suspend, Resume and both Stop and suspend routes answer within 20 seconds of handler start. Suspend and
  Resume reply 504 at that bound and carry on.
- R-865W8: Suspend and Resume refuse a non-environment or a known seal locally before reporting a busy host. Check the
  seal again under the provisioning lock. Busy hosts and Tensorlake hosts without an account key also refuse locally at
  once. Resume on a suspending sandbox needs one status read (R-WM8R9). Podman checks the container locally or over SSH
  within the reply bound.
- R-A4G88: Only the refusal because another operation holds the host's provisioning lock carries the
  `x-farhelm-host-busy` header, the same for every provider; Resume on a suspending sandbox does not, although waiting
  clears it.
- R-H63QD: A Resume carrying a request tag has its final outcome (ready, or failed with its reason) published on that
  host's entry in the hosts list.
- R-RPQZ1: Only the latest tagged Resume outcome per host is kept, in the helm's memory; the next tagged Resume of that
  host replaces it, and a helm restart loses it.
- R-MQN38: The desktop launcher is the one sender of Resume tags and reads only its own outcomes.
- R-7K26T: Untagged Resumes, busy refusals and Resumes whose task panics record no outcome; the sender relies on its
  reply or its own deadline; a late failure of any environment host's Suspend or untagged Resume reaches only the helm's
  log.
- R-F4FQM: One reply bound covers all Stops and the Suspend in a command. Only the helm's 504 at that bound carries
  `StopAndSuspendReplyBound`. A supervisor timeout is a Stop failure.
- R-G5ZC9: Stop and suspend requests one Suspend for the whole environment only if every selected Stop finishes cleanly.
- R-8SEYK: For single-session Stop and suspend the helm marks incomplete cleanup, failed Suspend after a clean Stop and
  expiry of its own reply bound separately. A failed Stop, including a supervisor timeout, carries none of those
  markers.
- R-H0WDZ: Grouped Stop and suspend requires a connected, session-owned host with an environment binding. The helm
  checks the entire nonempty group of distinct sessions on that host before acting, then attempts every Stop in order
  even after a failure. A timely 200 reports each result and the host outcome. A failed Stop takes precedence over
  incomplete cleanup. The helm logs every outcome other than Suspended.
- R-WC0FH: `ProviderKind::session_owned_stop` decides whether Stop and suspend replaces plain UI Stop. For a routable
  session on a session-owned host, plain HTTP Stop refuses the replacement policy or a missing binding (409).
- R-0404Z: `ProviderKind::auto_suspend_when_idle` permits idle suspension for Tensorlake (both ownership models) and
  excludes Podman.
- R-4EN7D: The helm times idle independently per host. Ordinary refresh and expiry both check the raw listing. Confirmed
  background work blocks suspension even while Waiting, and incomplete child observations block it even when the parent
  reads Idle. Expiry requires a complete live listing under the provisioning lock and local checks on both sides of that
  read. Recheck before withdrawing the connection. Failures back off and never trigger Resume. See detail for timeout
  changes, resets and shutdown.
- R-JXX48: From Stopped, ProviderKind::on_stopped permits one automatic start for Podman, whose Stopped answer shows
  that the container host can be used, and requires manual Resume for Tensorlake. An environment the helm knows is
  sealed (marked for deletion) never starts automatically, rechecked under the host's provisioning lock. A start refused
  because another operation holds the host is not the attempt; the next status check tries again. A failed start shows
  its reason and offers Resume, with no timed retry. Suspended environments never auto-resume.

**Environment Delete and the seal**

- R-25VX6: Only clients that send the environment-session query reach the environment session Delete; a plain DELETE of
  a session on a session-owned host is refused, and `delete_sandbox=true` means the whole-environment Delete.
- R-8KXJG: An environment session Delete refuses a request for an agent the helm knows has been replaced. Otherwise it
  denies the session's pending cards, waits its turn behind other Deletes on that host, takes the provisioning lock
  without waiting and rechecks the row before asking the supervisor to check the agent and delete or seal (in detail).
- R-6EA17: Environment session Delete, the whole-environment Delete and Retry of a failed destruction answer within the
  20-second bound from their handler's start, replying 504 and carrying on.
- R-E0MQN: Because the route answers within the host reply bound, only a marker decided within it reaches the client.
- R-ZAA63: Refusals before anything is asked and timely "nothing decided" replies return immediately with their markers
  (cases in detail). Connected session Delete forwards any failed-run check to the supervisor, which must verify the run
  before counting sessions or sealing the environment. Whole-environment Delete refuses the check.
- R-GMSJ7: When the request was not sent or got no timely answer, the helm returns `ENVIRONMENT_UNASKED_HEADER` and the
  client offers the warned whole-environment Delete.
- R-MGMZY: Past the bound, late environment Delete outcomes show through the pushed session list and the seal record.
  The notices bell also says why a session Delete failed or could not be confirmed, and why a whole-environment Delete
  failed on a host not known to be sealed (list in detail).
- R-5T0NE: A late non-final Delete reply that carries a cleanup notice still puts that notice in the bell.
- R-3575J: A whole-environment Delete from a session or Hosts that fails after its reply deadline replaces any previous
  failure notice for that host's whole-environment Delete with a new unread notice giving the reason (best effort). If
  the helm already knew the host's seal when the Delete began, the seal record keeps the reason with Retry instead.
- R-C8CWB: The environment's supervisor is the authority on its finality through its seal; the helm remembers the seal,
  never which sessions the environment holds.
- R-H82M3: The environment's supervisor, not the helm, decides which session, if any, remains.
- R-QS05Z: A listing with `sealed` set for a session-owned, machine-deleting host makes a helm-owned finisher destroy
  that environment, at most one destruction at a time per host.
- R-8TEC5: A sealed listing from any other host is shown as a problem and never acted on.
- R-9D4GG: Before the first destruction attempt the helm saves the host's seal and the attempt time, so a restarted helm
  can finish the destruction even if the supervisor never returns.
- R-9JJ4R: Retry reruns destruction only for a host whose seal record holds a failure.
- R-6JWHW: Whole-environment deletion works while the supervisor is unreachable or suspended and never asks for Resume
  to inspect membership.
- R-QPZ8A: Session names shown in an environment Delete come from the ordinary cache and claim no completeness.
- R-V46F9: Bulk Delete sends one supervisor request per marked session of a connected environment and coalesces, by host
  ID, only the environments it could not ask.
- R-7GYHB: The warned whole-environment Delete may destroy any leftover session, listed or unlisted (accepted).

**Removing an environment host**

- R-TDZ5G: With neither a saved sandbox ID nor an outstanding create, Tensorlake host removal is local even without an
  API key (R-SQ526). With either record and no key, the helm returns 409 and keeps the host listed with the reason.
  Forgetting an eligible unconfirmed entry requires separate consent in Hosts (R-ZSN74, R-V61JM).
- R-91NWJ: The panel's uninstall of a sandbox host is refused with a "delete the sandbox instead" remedy, and an agent's
  host remove is refused before any card.

**Shared recipes and prepared artifacts**

- R-M6SGN: Each recipe base decides its providers exhaustively: managed Ubuntu supports both, Tensorlake image and
  snapshot bases Tensorlake, a container image with its login user Podman.
- R-P15Y8: Tensorlake-capable bases require a valid size. Container-only recipes may omit it, keeping any saved size
  dormant. Base changes leave existing host allocations intact.
- R-MAV0X: Prepared artifacts belong to a recipe and place: Tensorlake keeps snapshots, Podman keeps images in the place
  account's Podman storage.
- R-R00XY: Preparation is stale after strictly more than 86,400 seconds, a different Farhelm version, or a rebuilt
  source.
- R-1FPMZ: Recipe `POST` creates (409 for an existing name), `PUT /{name}` updates (404 for a missing one), and no route
  renames; there is no create-or-replace.
- R-MGEX3: A recipe's display label is stored in its row and replaced by every save. A save without one clears it. A
  label never enters a host row, launch, approval, credential delivery or build, and changing one makes nothing stale.
- R-5ZPB9: A recipe `DELETE` checks, inside its own transaction, that no host row names the recipe, and refuses if one
  does.
- R-S8BCN: When hosts use a recipe, either of Delete's in-use checks that answers in time refuses with HTTP 409, a
  marker header and every host that check read. Past the 20-second reply bound the recipe stays and only the helm's log
  says why (R-4PAYJ, R-KF51V). A retry checks again.
- R-469ZQ: The recipe Delete route refuses an unknown or used recipe from local state before admission and answers
  within the host reply bound while its cleanup carries on.
- R-ST7V9: A recipe whose Tensorlake state needs no cleanup can be deleted without a Tensorlake API key.
- R-GR406: A recipe cleanup refusal names every provider with unresolved resources, including at the final deletion
  check. A container host whose cleanup failed goes by its display name (R-PBV73), "a removed container host" if its
  entry is gone or "a container host" if the list cannot be read, never by an internal number. Look up the name only to
  explain a failure and keep the cleanup reason even if the lookup fails. When containers still use the images, the
  refusal lists a bounded number by name, using the container ID for an empty name. Late failures follow R-KF51V.
- R-Y8CT1: The recipe-place projection qualifies provider availability with recipe state and active jobs, keeping a
  refusal apart from build failure, interrupted or incomplete work, and freshness. The helm pushes typed details keyed
  by immutable recipe name and place, including places without a host. Catalog replies derive the same facts from that
  projection. Build time and agent versions describe the recorded software image even when the prepared image has a
  different source. Report a snapshot larger than the proposed disk as incompatible for new creations, independently of
  freshness. With no job or failure, report unfinished container work even on an unsupported base and keep readiness
  unchanged. For a stale prepared image with only a preparation start, show the stale reason and pending cleanup without
  promising renewal at next launch. When a duplicate Farhelm ID blocks a place, include `duplicate_identity` (R-TDJDG)
  on the place and each affected creation proposal. Omit it otherwise.
- R-XG86S: A Podman Rebuild refuses as busy while a preparation-only job holds that recipe and place.
- R-88QNM: A failed place check is kept in an existing recipe entry for that place, or else only in the build registry's
  memory, from which Settings shows it; it never creates an empty build record.
- R-8N111: A Podman place job bumps the fleet feed when admitted, at each step and once its registry entry is gone, so a
  finished job never shows as building.
- R-4NBG4: Delivery resolves secrets into a transient `ResolvedEndpoint` with neither Debug nor Serialize; the persisted
  `StoredEndpoint` holds only `base_url` and an optional `token_credential` name.

**Container hosts and leftovers**

- R-EKE6Y: Podman checks refresh in the background when the launcher opens, each host's through
  `POST /api/hosts/{id}/podman-probe`; no read schedules one and nothing gates opening the launcher on them.
- R-PD32Z: Each local and ssh host's `/api/hosts` entry carries `container_check`, and a check's start and end bump the
  fleet feed. For a duplicate Farhelm ID refusal include `duplicate_identity` (R-TDJDG) on the check and name a holder
  only if confirmed from the same host list. Omit the field otherwise.
- R-1PB86: Turning lingering on requires the opaque target sent with the warning and changes nothing if a fresh check
  finds another machine or account. If the command's identity guard refuses, finish a new check before reporting the
  refusal (409 within the reply bound, R-A7P8K). Within one run of the helm a confirmed warning survives unreadable
  checks until a check confirms lingering is on or finds another route, machine or account, or the cached check is
  invalidated.
- R-25TBR: Adopting a new installation releases the unused claim in the same transaction and invalidates cached and
  in-flight checks before publishing.
- R-A7P8K: Settings → Containers' leftover listing and Delete, turning lingering on, removing a host whose removal
  deletes its machine, and forgetting a gone container host with the check that offers it, answer within the host reply
  bound. A late failure of the current confirmed Forget shows its reason on the matching host row. If the separate offer
  check times out, choose Remove again to repeat it. A late refusal to turn lingering on reaches only the helm's log.
  Other outcomes show in the next list read, container check, hosts list or notices bell as described below.
- R-9W3V3: A leftover that has a host row is removed through the ordinary confirmed whole-host Delete, with its actor
  hold and provisioning lock.
- R-FXS85: An unanswered Podman capture keeps its ownership tag even when Podman reports it absent; a confirmed recipe
  Delete forgets the tag only after checking absence again.
- R-TXBF3: Nothing cleans Podman leftovers at startup; they are cleaned only by explicit action.

## Rules

### R-8HBF7: One provider abstraction

Session-owned host rows reuse the host actor, session aggregation, provisioning, credentials and the tunnel lifecycle.

enforced_by: review

### R-YVY2M: Provider work stays in the helm

Beyond R-PHRDP (the supervisor does not know its provider or host kind): provider-specific work stays at the provider
boundary in the helm.

enforced_by: review

### R-C01GH: The provider I/O trait

The trait is `EnvironmentProvider` in `crates/farhelm-helm/src/environment/mod.rs`. Each provider implements: places and
cached probe reasons; two-stage preparation with progress; create; status; suspend; resume; confirmed idempotent
destruction; owned-resource discovery; Rebuild admission; and recipe cleanup.

enforced_by: review

### R-QCJBG: The connected hook

The leases last from acquisition through serving and end before a connection hold acknowledges parking.

enforced_by:
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::actor_hold_cancels_the_real_hook_before_acknowledging_parking,
review

### R-BB9ZC: Rebuild is a provider operation

enforced_by: review

### R-JXS9S: One status source

Tensorlake's scripted status fake stays available for the host actor's tests.

enforced_by: review

### R-98BXK: Answered and unanswered status

The lookup returns `Result<EnvironmentStatus, StatusUnanswered>`.

enforced_by: test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::the_status_check_tells_answers_from_unavailability

### R-K6QAM: Status states

Changing and the unknown state each carry a reason. Suspending means the provider reports a suspension in progress.
Suspended carries any resume failure. Tensorlake's Suspended and resume-failed both read as Suspended, while Suspending
stays Suspending. Missing and not found both carry the deletion remedy. Tensorlake answers Missing for a terminated
sandbox, and not found when it has no such sandbox, which settles nothing while a create is outstanding (R-689P5). A
Tensorlake “not found” under a key not known to reach the sandbox is not Missing but an unanswered lookup (R-98BXK).
Podman answers Missing for a recorded container that is gone.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::tensorlake_status_translation_preserves_every_state,
test:crates/farhelm-helm/src/manager.rs::the_environment_gate_decides_every_status,
test:crates/farhelm-helm/src/tensorlake/hosts_key_tests.rs::the_status_check_reads_not_found_by_the_key

### R-JKZVP: Whether an environment is running

The host list projects `EnvironmentRunningState` locally. A connected host is `Running`. The provider handle decides
exhaustively whether the binding records a resource ID or an outstanding create. A reservation alone, with neither
record, no admitted install coordinates and no provider observation, is `NotRunning`.

A provider answer still counts even if a legacy row lacks both records (R-SQ526). Both install coordinates together also
count as evidence of a resource (R-W601X), so an unanswered check on such a row leaves it `Uncertain`. Neither kind of
evidence authorizes deleting a same-name resource.

For a disconnected host with evidence of a resource, use the actor's latest observation in this order.

- Lifecycle transitions (including provider-reported Suspending) and deletion are `Uncertain` even if the last answer
  before the operation was Running.
- Confirmed Suspended (including a failed resume), Stopped, Missing and, unless a create is still outstanding, not found
  are `NotRunning`. This includes a terminated sandbox. Its host still needs Delete (R-BPR6W).
- If the latest check answered Running, the environment is `Running` even if the dial or handshake failed.
- Every unresolved case is `Uncertain`. This includes unfinished setup without a status answer, a pending create without
  confirmation, unknown status and an unanswered status check. An unanswered check supersedes an earlier Running answer
  even if the connection failure looks the same.

Changes in this evidence that change the projection wake the fleet feed (R-3FF5Q). The same view's optional `size` comes
from the binding (Tensorlake's recorded resources, absent for Podman). Editing the recipe cannot change it (R-W34RE).

`ProviderKind::running_cost` decides exhaustively which providers count toward the rail's metered hosts (R-K8ZS0).
Tensorlake is `BilledWhileRunning` and Podman is `Unbilled`, independent of ownership or session count.

enforced_by:
test:crates/farhelm-helm/src/hosts.rs::running_state_distinguishes_connection_evidence_from_provider_status,
test:crates/farhelm-helm/src/hosts.rs::session_owned_hosts_stay_listed_with_offline_manager_metadata,
test:crates/gui/farhelm-gui/src/session_list/host_rail/tests.rs::metered_hosts_count_the_whole_registry_and_reveal_the_first_match,
review

### R-BJG4Y: Unknown vendor states

enforced_by: test:crates/farhelm-helm/src/manager.rs::the_environment_gate_decides_every_status

### R-3RFY3: An unanswered status lookup

Beyond R-MB905 (when Tensorlake cannot settle the status, Farhelm dials anyway): the choice is a consumed exhaustive
provider-kind method, `ProviderKind::when_status_unanswered` (`DialAnyway` for Tensorlake, `RetryLater` for Podman). An
environment without recorded install locations is never dialed (for a sandbox, R-W601X). A sandbox may still be asked
for its status then (R-W601X), but a container is neither checked nor started.

Why: it keeps Tensorlake's outage behavior without treating a successful unknown state as an API failure.

enforced_by: test:crates/farhelm-helm/src/manager.rs::an_unanswered_status_check_dials_anyway,
test:crates/farhelm-helm/src/manager.rs::an_unfinished_sandbox_is_asked_about_only_with_a_record_of_it,
test:crates/farhelm-helm/src/manager.rs::an_unfinished_container_is_neither_checked_nor_started, review

### R-HMJBJ: Destruction evidence

Beyond R-KWVGX: the evidence is the row-specific `Destroyed` proof the provider returns, and Tensorlake destruction also
removes the sandbox's snapshots, except any that a recipe on this helm uses as its base (R-ZSN74).

enforced_by: test:podman/tests.rs::status_and_deletion_preserve_stopped_paused_and_confirmed_absence,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::removal_terminates_then_sweeps_the_sandboxes_snapshots,
test:crates/farhelm-helm/src/tensorlake/hosts_key_tests.rs::a_deletion_no_saved_key_can_confirm_keeps_the_host

### R-VD530: Podman environments are ordinary environments

New rootless Podman environments follow this module's rules like any other provider's.

enforced_by:
test:crates/farhelm/tests/e2e/podman_environments.rs::real_ssh_environment_managed_checkout_and_ordinary_features

### R-0GR9Q: Named decision homes

The homes are the shared provider-kind discriminator (`ProviderKind` in `crates/farhelm-proto/src/environment.rs`),
whose exhaustive static decisions the helm and the UI consume, and the place, the binding, the recipe base and recipe
state, the host kind and the shared recipe-state projection. The module docs of
`crates/farhelm-helm/src/environment/mod.rs` map them.

enforced_by: review

### R-H9ZJQ: No provider comparisons in shared code

enforced_by: review

### R-C2J4H: One UI home for provider wording

Provider UI differences stay exhaustive decisions in that one module.

enforced_by: review

### R-A4RH6: Places and launch targets

enforced_by: test:crates/farhelm-proto/src/tensorlake/recipes_tests.rs::places_round_trip_with_their_provider

### R-QDM1V: The host kind's Podman variant

Beyond R-KKFCJ (an environment host cannot itself host containers): the variant is flat, beside Tensorlake, and the
named predicates include the environment provider and whether a host can hold environments.

enforced_by: test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::the_kind_predicates_decide_for_sandboxes

### R-F45Q3: One decode for kind, name and provider

enforced_by:
test:crates/farhelm-helm/src/store/podman.rs::unknown_environment_provider_refuses_registry_reads_and_writes

### R-CFBYM: Readers decode the whole binding

Beyond R-F45Q3 (the one decode function): every reader uses it, so each exhaustive match and named predicate decides
what a sandbox does.

Why: a reader that decoded `kind` alone would let a sandbox row be retargeted or forgotten as an ssh row.

enforced_by: test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::a_tensorlake_host_decodes_with_its_binding,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::only_an_ssh_row_can_name_a_sandbox

### R-EH3SH: The Podman row's synthetic destination

enforced_by: test:crates/farhelm-helm/src/provisioning.rs::update_refuses_unfinished_container_before_probing, review

### R-2TAVV: The credential guard serves both providers

enforced_by:
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::container_connections_resolve_shared_recipe_selections_and_delivery_records,
review

### R-F9GHF: Ownership is not membership

Ownership is recorded on the environment's binding.

enforced_by: review

### R-6A9D5: User-owned environment hosts

Beyond R-Q7DTF (Podman containers are created only for sessions, through the launcher): user-owned environment hosts are
Add host's Tensorlake hosts, as opposed to session-owned environments.

enforced_by: review

### R-T7Y68: Sandbox hosts are ordinary rows

Beyond R-PKRT6 (no separate session-only host-management surface is required): no second diagnostic projection or
management path may be created for them.

enforced_by: review

### R-623VR: What creation authorizes

The provider owns account reads and skip policy. The projection (R-Y8CT1) neither starts work nor grants permission.
Podman keeps its unbilled session path (R-EPZTY). For a billed create, apply the offered resource limits even to
conditional work the estimate omits. Check the actual source before each preparation, including after a join or
replacement. The limits cap neither elapsed time nor cost.

For billed user confirmations, Add host and the launcher share a summary of the proposed work and applicable resources
for the chosen recipe and place. Include possible charges even for conditional work, pricing, suspension while connected
and after disconnect, and who deletes the environment. On a setup rerun use the host's recorded ownership (R-F9GHF).
Keep the controls and build permissions specific to each operation (R-HW2HV, R-1FQYB).

enforced_by: test:build.rs::creation_proposals_separate_permission_from_freshness,
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::preparation_checks_the_source_under_exclusion,
test:crates/farhelm-helm/src/agent_requests.rs::environment_launches_always_ask_and_deny_creates_nothing, review

### R-74FT7: The environment create route

The route is `POST /api/environment-sessions`. The run ends completed or failed with the full reason under R-0NTQR.

enforced_by:
test:crates/farhelm-helm/src/provisioning/session_launch_failure_tests.rs::the_environment_route_answers_202_and_a_refused_launch_ends_its_run

### R-0NTQR: A failed run's message

For both sandboxes and containers, the launcher and its notice after switching away use the marker to distinguish an
uncertain outcome from a definite failure. If cleanup failed after an unanswered create, name what cleanup failed and
why without assuming the environment survives. A lost answer followed by successful cleanup keeps "Not launched." A
definite refusal stays definite even if cleanup fails.

enforced_by:
test:crates/farhelm-helm/src/provisioning/session_launch_failure_tests.rs::an_early_container_exit_reports_state_without_resume,
test:crates/farhelm-helm/src/provisioning/session_launch_failure_tests.rs::the_environment_route_answers_202_and_a_refused_launch_ends_its_run,
test:crates/farhelm-helm/src/provisioning/session_launch_failure_tests.rs::a_launch_task_that_panics_ends_its_run_without_a_result,
test:crates/farhelm-helm/src/provisioning/session_launch_failure_tests.rs::container_launch_uncertainty_requires_both_a_lost_create_and_failed_cleanup,
test:crates/farhelm-helm/src/provisioning/session_launch_failure_tests.rs::losing_the_checkout_preview_cannot_leave_an_unconfirmed_session,
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::recipe_session_task_publishes_success_and_cleans_a_connected_create_failure,
test:crates/farhelm-helm/src/agent_requests.rs::an_unconfirmed_container_launch_tells_the_agent_to_check_before_retrying,
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::a_failed_launch_names_its_own_machine_and_its_delete_button_once

### R-DW79S: A new environment that never connects

Cleanup removes the Hosts entry that would otherwise show the error. Setup, Update and Add host keep their entry, so
they do not repeat it. The message can reach an agent, the log and a saved notice, so it never uses the setup
placeholder or the app-only diagnostic (R-9AFPY, R-H3RQE).

That error can end with advice or a promise about a host that stays, such as Delete this host, Update, a start command
or that Farhelm connects later. Leave that part out. If cleanup fails, its own message says what to do in Hosts
(R-0NTQR).

enforced_by: test:crates/farhelm-helm/src/manager.rs::attach_timeout_keeps_the_unseen_sandbox_reason_without_key_advice,
test:crates/farhelm-helm/src/manager.rs::an_old_host_without_a_running_supervisor_says_so,
test:crates/farhelm-helm/src/provisioning/session_launch_failure_tests.rs::attach_timeout_keeps_only_the_public_error_after_cleanup,
test:crates/farhelm-helm/src/provisioning/session_launch_failure_tests.rs::attach_timeout_uses_the_current_container_status,
review

### R-F49YG: Finding the new session

That read answers from the helm's cache without waiting on a host. The pushed session list is the channel's filtered and
capped query, which can leave a session on a new host out and can bring it a push after the run's end. The environment
starts empty. Ordinary creates refuse a session-owned host, but an agent inside it can create another session with
permission before the client reads the list. The read alone needn't identify the new session uniquely.

enforced_by: review

### R-4WPC7: Failed runs outlive their host

When cleanup removes the host, host progress keeps the failed run and its reason under the removed host's id. The helm
keeps a bounded number of the most recent such runs. When cleanup fails, the host's own run carries the failure. For an
agent launch, R-6Y7V6 determines whether a notice is posted.

enforced_by:
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::kept_launches_evict_only_ended_runs_and_a_panic_ends_a_kept_copy,
test:crates/farhelm-helm/src/store.rs::removed_ids_are_never_recycled

### R-7K6YC: A panicked launch

The run is marked `outcome_unknown` because its environment, or even its session, may be left behind.

enforced_by:
test:crates/farhelm-helm/src/provisioning/session_launch_failure_tests.rs::a_launch_task_that_panics_ends_its_run_without_a_result,
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::a_panicked_launch_ends_only_a_run_still_running

### R-HDMPT: A run that has left the listing

enforced_by: review

### R-HGDWZ: Refusals before admission

They include a billed user create without confirmation or a currently authorized skip, a confirmed create missing any
scope fact or differing from the scope used for registration and creation, including size (R-G1BPM, R-NHF77), a body the
route cannot read, a launch that fails validation (including a retired agent selection or declaration), and a recipe or
place that is missing or cannot run the launch.

enforced_by:
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::recipe_session_consent_refuses_stale_size_before_allocating,
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::recipe_session_refuses_unbound_or_forged_consent,
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::recipe_session_rechecks_skip_before_registration,
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::recipe_session_refuses_registration_during_recipe_deletion,
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::recipe_session_refuses_oversized_snapshot_before_registration,
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::a_recipe_deleted_while_its_creation_plan_is_offered_refuses_and_registers_nothing

### R-55JHY: Recipe launches never fall through

Why: the ordinary create ignores unknown fields and defaults an absent host to local, so a recipe request that fell
through would run on the wrong machine.

enforced_by: test:crates/farhelm-proto/src/lib.rs::create_environment_has_its_own_tag_and_the_launch_wait, review

### R-428V4: Sandbox launch prerequisites

Beyond R-DHHS2 (New sandbox links to Settings for registering Farhelm's SSH key, which Farhelm cannot check): a present
local key does not prove that the Tensorlake account registered it.

enforced_by:
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::recipe_session_fresh_checkpoint_refuses_missing_or_unreadable_key_before_billing,
review

### R-HMWNP: The key-registration remedy

Beyond R-DHHS2 (New sandbox links to Settings, which holds the key-registration command): the same remedy answers a
public-key refusal during the launch itself.

enforced_by: review

### R-S8H3A: Cleanup of a failed sandbox launch

Beyond R-DS5H8 (a failed normal initial launch may destroy only its own new environment): the cleanup uses the existing
bounded Tensorlake deletion calls and resource proof.

enforced_by:
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::recipe_session_task_publishes_success_and_cleans_a_connected_create_failure,
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::recipe_session_failure_cleanup_runs_after_the_202_and_retains_failed_cleanup

### R-JT4JY: A lost create reply

Beyond R-F4YP1 (this may end an agent that started before its reply was lost): no special reconciliation is added for
it.

enforced_by: review

### R-VMK55: No launch journal

Beyond R-5TXJT (nothing continues an interrupted launch at helm startup): there is also no retained request fingerprint
and no exactly-once launch guarantee.

enforced_by: review

### R-5KNES: Suspension attribution

The helm holds the provisioning lock from the row read through publication. Under the connection hold a confirmed
transition sets `hosts.environment_suspended_at` (Unix ms) and `hosts.environment_suspend_cause` together. The cause is
`User`, `StopAndSuspend` or `Idle`. A migrated time without a cause reads as `Unknown`. A provider that only confirms an
existing suspension keeps the pair unless the actor or lifecycle check has since seen Running or the lifecycle check
found a new suspension underway. Without a current pair the cause is `Unknown` and the actor supplies the observation
time alone. The pair never authorizes dialing.

enforced_by: test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::lifecycle_does_not_claim_a_concurrent_suspension,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::lifecycle_suspend_resume_preserves_the_host_and_is_idempotent,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::stop_and_suspend_answers_at_the_reply_bound_and_suspends_after,
review

### R-43KJ4: The changing state on the wire

`HostState::EnvironmentChanging` and its UI projection carry `LifecycleDirection` (suspending or resuming),
`starting: bool` (true only for starting a stopped container) and exactly one time in Unix milliseconds. Farhelm's own
transitions set `requested_at: Option<i64>`. When the provider reports Suspending outside such a request, only
`observed_at: Option<i64>` is set, so the UI can say when Farhelm noticed it without guessing who asked (R-VX6TW). The
UI channel, diagnostics and `farhelm agent hosts` all use the phase `environment-changing`.

When Retry finds a sandbox suspending under an existing ownership refusal, the phase stays `owned-elsewhere` (R-QPEP8).
`HostState::OwnedElsewhere` and its UI projection carry the helm's first observation time in Unix milliseconds in
`suspending_observed_at: Option<i64>`, omitted from the wire when absent. This is the helm's own evidence. The
supervisor's refusal and the identity and revision checks for Take over stay unchanged.

enforced_by: test:crates/farhelm-helm/src/hosts.rs::environment_lifecycle_intent_projects_without_claiming_suspension,
test:crates/farhelm-helm/src/hosts.rs::observed_suspension_projects_with_no_request_time,
test:crates/farhelm-helm/src/hosts.rs::observed_suspension_preserves_the_ownership_refusal,
test:crates/farhelm-helm/src/agent_requests.rs::hosts_are_projected_with_the_helms_own_phase_vocabulary

### R-BN33Z: Bounded lifecycle replies

The bound applies to `POST /api/hosts/{id}/suspend` and `/resume` (R-XZHA5), `POST /api/sessions/{id}/stop-and-suspend`
and `POST /api/hosts/{id}/stop-and-suspend` (R-F4FQM). They answer in place of the accepted form. A Tensorlake Suspend
may wait 60 seconds for its sandbox and a Resume 120, and a container's change waits on its container host's commands.
The lifecycle change keeps the host's provisioning lock until it ends, and the host's state in the hosts and session
lists then shows how it ended.

Why: their outcome already lands in the pushed host state.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::lifecycle_outcomes_before_and_after_the_reply_bound_in_each_direction,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::grouped_stop_has_one_reply_bound_and_keeps_working,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::stop_and_suspend_answers_at_the_reply_bound_and_suspends_after

### R-865W8: Refusals before a lifecycle change

Not being an environment and being known to be sealed are checked before the busy refusal, so neither carries the busy
header and a waking launch does not retry on them (R-A4G88). The seal is also checked under the provisioning lock.
Resume on a suspending sandbox is refused after one status read, which can meet the reply bound if Tensorlake is slow.

enforced_by: test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::sealed_sandbox_refuses_lifecycle_before_lookup,
test:crates/farhelm-helm/src/environment/podman/tests.rs::sealed_container_refuses_lifecycle_before_inspection,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::failed_unsealed_deletion_still_allows_resume_and_suspend,
test:crates/farhelm-helm/src/manager.rs::a_scheduled_start_observes_a_later_seal,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::lifecycle_refusal_releases_the_hold_and_busy_hosts_do_not_mutate,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::resume_is_refused_at_once_while_the_sandbox_is_suspending,
review

### R-A4G88: The host-busy header

The header is `HOST_BUSY_HEADER` in `crates/farhelm-proto/src/http.rs`, helm-only.

Why: a launch waking its host can retry on that refusal and on nothing else.

enforced_by: test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::sealed_sandbox_refuses_lifecycle_before_lookup,
test:crates/farhelm-helm/src/environment/podman/tests.rs::sealed_container_refuses_lifecycle_before_inspection,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::lifecycle_refusal_releases_the_hold_and_busy_hosts_do_not_mutate,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::lifecycle_refuses_a_reserved_name_without_sandbox_ownership,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::resume_is_refused_at_once_while_the_sandbox_is_suspending

### R-H63QD: Tagged Resume outcomes

Beyond R-SQRNA (after the 20-second answer, a Suspend's or untagged Resume's reason reaches only the helm's log, while
the launcher's own Resume carries a tag and the helm reports its outcome to the launcher): a tag is a body
`{"request": "..."}`; no body and `{}` are untagged. The failure reason is the one the Resume's error reply would carry,
so the client that sent it learns a late failure of its own Resume.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::a_tagged_resume_publishes_its_late_failure_and_the_next_one_replaces_it,
test:crates/farhelm-helm/src/ui_channel_tests.rs::a_tagged_resume_outcome_reaches_the_connected_ui

### R-RPQZ1: Only the latest tagged outcome

enforced_by:
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::a_tagged_resume_publishes_its_late_failure_and_the_next_one_replaces_it,
review

### R-MQN38: One sender of Resume tags

Beyond R-SQRNA (the launcher's own Resume carries a tag and the helm reports its outcome to the launcher): the single
kept outcome per host (R-RPQZ1) relies on the launcher being the one sender.

enforced_by: review

### R-7K26T: Resumes that record nothing

A busy refusal is seen in the reply and may be retried. A Resume whose task panics leaves its sender to fall back on its
own deadline.

A late failure (after the 20-second answer) of any environment host's Suspend, or of a Resume with no body or `{}`,
reaches only the helm's log.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::only_a_tagged_resume_that_is_not_refused_as_busy_is_recorded,
review

### R-F4FQM: Stop and suspend's bound

Both routes use one helm-owned task and one 20-second reply bound, however many sessions the request names. Losing the
caller or sending the marked 504 leaves that task running (R-S6GA7). The reply says the operation may still be running.
A supervisor timeout during Stop (R-J29DE) is an unmarked 504 on the single-session route and an individual Stop error
in a timely grouped reply (R-H0WDZ).

enforced_by:
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::stop_and_suspend_returns_supervisor_timeout_without_helm_marker,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::grouped_stop_has_one_reply_bound_and_keeps_working,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::stop_and_suspend_answers_at_the_reply_bound_and_suspends_after

### R-G5ZC9: Stop before Suspend

Both routes use ordinary guarded Stop for each selected session. Only success without a cleanup notice counts as clean.
Once all Stops are clean the helm requests host Suspend once through the ordinary lifecycle path. A reply at the marked
deadline leaves the outcome unknown (R-F4FQM). R-8SEYK and R-H0WDZ distinguish the other outcomes.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::stop_and_suspend_never_suspends_before_its_stop_finishes,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::grouped_stop_suspends_once_only_after_all_stops_are_clean

### R-8SEYK: Stop and suspend failure markers

On `POST /api/sessions/{id}/stop-and-suspend` the stage reached decides the marker, independently of HTTP status and
error text. A cleanup notice skips Suspend and answers 409 with `StopAndSuspendCleanupIncomplete`. Only a clean Stop
followed by a failed Suspend gets `StopAndSuspendSuspendFailed`, preserving Suspend's status (even 504) and other
markers such as `HostBusy`. Only the helm's 20-second bound gets `StopAndSuspendReplyBound` (R-F4FQM).

enforced_by:
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::stop_and_suspend_never_suspends_before_its_stop_finishes,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::stop_and_suspend_keeps_the_busy_refusal_after_a_clean_stop,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::stop_and_suspend_keeps_the_provider_failure_after_a_clean_stop,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::stop_and_suspend_returns_supervisor_timeout_without_helm_marker,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::stop_and_suspend_answers_at_the_reply_bound_and_suspends_after

### R-H0WDZ: Grouped Stop and suspend

`POST /api/hosts/{id}/stop-and-suspend` requires a connected, session-owned host with an environment binding. Before
stopping anything, the helm requires a nonempty list of distinct full session IDs, resolves each against its own entry
and membership (R-RZCKS, R-15NM7), requires that entry to be the host in the path and checks each Stop request
(R-B2QVC). Ordinary routing refusals apply, including a 409 naming the host's non-connected state (R-85V5V). An
admission refusal stops nothing and queues nothing.

After admission the helm attempts each Stop in request order, one at a time, even after a refusal or lost reply. The
supervisor checks the session's guards when it acts (R-9BG71). A timely reply is HTTP 200 with a
`HostStopAndSuspendOutcome` (R-RTG00), including failures and cleanup notices for individual sessions. Any failed or
unresolved Stop means `SkippedStopFailed`, even if another session has a cleanup notice. Otherwise any notice means
`SkippedCleanupIncomplete`. Both withhold Suspend. Only an all-clean group reaches Suspend (R-G5ZC9), which yields
`Suspended` or `Failed { error }`.

The grouped reply reports a busy Suspend in that error. It has no automatic retry. A launch waking a host uses the
separate Resume route and its busy header (R-A4G88).

The task logs every outcome other than `Suspended`, including the reasons. Otherwise failures in a 200 body would be
lost when the helm has already answered at the bound (R-7K26T, R-SQRNA).

enforced_by:
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::grouped_stop_checks_every_target_before_stopping_any,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::grouped_stop_distinguishes_a_late_seal_from_a_sealed_host,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::grouped_stop_continues_after_failure_and_reports_each_result,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::grouped_stop_suspends_once_only_after_all_stops_are_clean,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::grouped_stop_has_one_reply_bound_and_keeps_working, review

### R-WC0FH: Plain Stop on a session-owned host

The exhaustive choices are `ReplaceWithStopAndSuspend` for Tensorlake and `AllowPlainStop` for Podman. The helm checks
ownership and provider on `POST /api/sessions/{id}/stop` before asking the supervisor. Ordinary hosts and standalone
sandboxes keep plain Stop. The shared `do_stop_session` still serves agent Stop and the first half of Stop and suspend.

enforced_by: test:crates/farhelm-helm/src/sessions_tests.rs::plain_http_stop_refuses_only_the_session_owned_sandbox,
test:crates/farhelm-helm/src/sessions_tests.rs::plain_stop_routing_refusals_precede_the_sandbox_policy,
test:crates/farhelm-helm/src/sessions_tests.rs::plain_stop_requires_a_known_provider_on_a_session_owned_host

### R-0404Z: Eligibility for idle suspension

The provider decides exhaustively, independently of placement, ownership and session count.

enforced_by: test:crates/farhelm-helm/src/environment/auto_suspend.rs::idle_eligibility_is_a_provider_decision

### R-4EN7D: Connected idle time

The helm keeps a monotonic clock per eligible host in memory. The feed wakes the timer on preference or connection
changes. Changing the timeout applies to elapsed idle time even during a check. Off discards it even when re-enabled
before the timer wakes. Each new connection starts fresh, as does the end of any inhibitor in R-AM9XZ. Ordinary
refreshes check the raw listing before the cache can carry status forward. Both that check and the live check at expiry
use session status, including for shell sessions. Both checks block on confirmed background work while Waiting and on
incomplete child observations even when the parent reads Idle (R-SCEC9). Input in an extra shell tab resets the clock. A
running command in that tab does not keep the host awake.

Each expired host has its own task, at most one at a time. Under the ordinary provisioning lock it checks the current
preference, connection and refresh health, counted input, outstanding mutations and pending approvals before and after a
live `ListSessions`. A failed, truncated, sealed or active listing cancels the attempt. Time starts again only after the
actor sees a complete, unsealed and idle listing (R-G5W07). Check again immediately before withdrawing the connection,
including activity or a completed timeout save during provider validation. A save invalidates outstanding checks before
replying, so a check concurrent with the save can still win. Use the shared Suspend operation with cause Idle. Log
failure and wait a fresh idle interval before trying again. Shutdown cancels and joins the tasks. Neither expiry nor
shutdown requests Resume. Quit never waits for a provider reply (R-WP6AH). A Suspend already sent can still take effect
without the helm recording its cause (R-GF62C).

enforced_by:
test:crates/farhelm-helm/src/environment/auto_suspend.rs::an_idle_host_suspends_while_another_check_waits_until_shutdown,
test:crates/farhelm-helm/src/environment/auto_suspend.rs::the_live_listing_decides_whether_to_freeze_the_host,
test:crates/farhelm-helm/src/environment/auto_suspend.rs::background_work_and_gaps_each_veto_idle_suspend,
test:crates/farhelm-helm/src/terminal.rs::term_ws_with_tab_and_lease_together_carries_both_on_one_attach,
test:crates/farhelm-helm/src/environment/auto_suspend.rs::late_activity_or_disabling_cancels_a_clean_listing,
test:crates/farhelm-helm/src/environment/auto_suspend.rs::activity_or_a_completed_save_still_cancels_during_validation,
test:crates/farhelm-helm/src/uploads.rs::upload_attachment_cancelled_handler_still_aborts_upstream,
test:crates/farhelm-helm/src/environment/auto_suspend.rs::duration_changes_reuse_elapsed_time_until_turned_off,
test:crates/farhelm-helm/src/environment/auto_suspend.rs::off_then_enabled_invalidates_a_queued_expiry_between_scans,
test:crates/farhelm-helm/src/environment/auto_suspend.rs::a_live_veto_waits_for_a_clean_refresh_before_counting_again,
test:crates/farhelm-helm/src/environment/auto_suspend.rs::a_provider_refusal_rearms_a_full_interval, review

### R-JXX48: One automatic start

The actor follows the provider's exhaustive policy. Podman's `AutoStartOnce` allows one attempt (R-3B3G0). An
environment the helm knows is sealed gets none, whether its deletion is pending or failed, and also after a helm restart
once the seal is saved (R-TDR5H). The lifecycle path checks the seal again under the provisioning lock, and a scheduled
start refused for it records no failure and is not retried. A failure shows the reason and offers Resume (R-27AG8).
Repeated observations do not retry a start that failed. A busy refusal (R-A4G88) started nothing, so it records no
failure and the next status check tries again. Tensorlake's `ManualResume` never starts a stopped machine automatically.

A Suspended environment never resumes automatically, whatever its provider.

enforced_by: test:crates/farhelm-helm/src/manager.rs::sealed_containers_keep_checking_status_without_starting,
test:crates/farhelm-helm/src/manager.rs::a_scheduled_start_observes_a_later_seal,
test:crates/farhelm-helm/src/manager.rs::stopped_container_starts_while_its_place_supervisor_is_disconnected,
test:crates/farhelm-helm/src/manager.rs::a_busy_host_does_not_use_up_the_automatic_start,
test:crates/farhelm-helm/src/manager.rs::stopped_sandbox_needs_manual_resume

### R-25VX6: Who reaches environment session Delete

The route is `DELETE /api/sessions/{id}?delete_environment_session=true`, a query only new clients send, so an older
client cannot reach it.

enforced_by: review

### R-8KXJG: What happens before the request is sent

In order, the helm:

- refuses without denying anything if it knows the session's agent differs from the one the request names;
- denies the session's pending approval cards (an unanswered spawn card would otherwise hold the agent fence);
- queues behind any other environment session Delete of the same host;
- takes the host's provisioning lock without waiting, so a setup, update, suspend or whole-environment removal holding
  it answers "try again";
- re-reads the row and requires it session-owned and machine-deleting;
- sends the request only while the host is connected, with a reply deadline derived from the supervisor's wait bound and
  teardown's own bounds. The request names the agent too, and the supervisor compares it before it deletes or seals
  anything.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::an_environment_delete_waiting_for_its_turn_answers_at_the_bound_then_proceeds,
review

### R-6EA17: Bounded Delete replies

The routes are the session's environment Delete, the warned whole-environment Delete (`?delete_sandbox=true`) and the
Retry of a failed destruction (`POST /api/hosts/{id}/retry-delete`). They answer in place of the accepted form. The
first can wait 60 seconds for its host's turn among environment Deletes and 240 for the environment's supervisor; the
other two make host removal's provider calls.

Why: the maintainer prefers bounded replies to the accepted form.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::an_environment_delete_answers_at_the_bound_and_its_late_answer_lands,
test:crates/farhelm-helm/src/agent_requests.rs::an_environment_delete_waiting_for_its_turn_answers_at_the_bound_then_proceeds,
test:crates/farhelm-helm/src/agent_requests.rs::a_whole_environment_delete_answers_at_the_bound_and_carries_on

### R-E0MQN: Only timely markers reach the client

Beyond R-9DAVH (the session Delete answers within 20 seconds and carries on).

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::an_environment_delete_answers_at_the_bound_and_its_late_answer_lands

### R-ZAA63: Immediate Delete refusals

Both environment Delete routes refuse ordinary agent and tab liveness flags, `force_damaged_records`, and a request
naming both routes. Only connected session Delete accepts a failed-run check. It sends that check to the supervisor for
verification before counting and sealing. Whole-environment Delete cannot verify the run and refuses that condition.

The other immediate refusals are a target outside an environment, a busy provisioning lock once the Delete has its turn
and a Retry for a host whose deletion has not failed. The "nothing decided" answer in time is chiefly the one for a host
the helm is not connected to.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::a_guarded_environment_delete_is_refused_before_anything_is_asked,
test:crates/farhelm-helm/src/agent_requests.rs::only_the_connected_environment_delete_can_check_a_failed_run, review

### R-GMSJ7: The unasked header

Beyond R-T9JPD (a Delete the helm cannot send decided nothing; a sent one that goes unanswered may still act): the helm
sends the header when the host is not connected, the request was not sent, was sent without an answer, or the deadline
passed. For a sent request with no answer, the supervisor's decision can still be pending or have committed.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::a_delete_that_cannot_be_decided_offers_nothing_but_the_warning

### R-MGMZY: Late Delete outcomes

- A late `Deleted` removes the session from the pushed list, without its count.
- A late seal shows through the seal record: the host shows `Deleting`, then is gone, or failed with Retry. A late Retry
  shows the same way. If the session Delete itself runs the destruction and it fails, the reason is also in the bell
  (R-068V0). A destruction started later from the listing (R-R77B1) shows only on the host.
- A late "nothing decided" or refusal leaves the session listed, with the reason in the notices bell (R-068V0); the next
  Delete takes the warned lane once the host shows as not connected.
- A late whole-environment Delete failure shows as R-3575J says.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::an_environment_delete_answers_at_the_bound_and_its_late_answer_lands,
test:crates/farhelm-helm/src/agent_requests.rs::a_late_environment_delete_that_does_not_succeed_says_why_in_the_bell,
review

### R-5T0NE: Late cleanup notices

A cleanup notice is, for example, a checkout left behind or an unconfirmed container stop. The receiver for the late
reply lasts until that reply arrives or the connection closes.

enforced_by: review

### R-3575J: A late whole-environment Delete failure

This covers every removal the user asks for of a host whose removal deletes its machine. The host goes back to its
ordinary state and offers no Retry (R-9JJ4R), so the user deletes it again. A newer failure replaces the older notice as
a new row, so that marking the old one read cannot hide the new one. Saving is best effort.

On a host whose seal the helm already knew when that Delete began, the seal record keeps the latest failure, shown with
Retry, since the attempt records it before releasing the host's provisioning lock.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::deleting_an_already_failed_sealed_host_shows_the_new_reason,
test:crates/farhelm-helm/src/agent_requests.rs::a_whole_environment_delete_answers_at_the_bound_and_carries_on,
test:crates/farhelm-helm/src/agent_requests.rs::timely_and_already_sealed_whole_environment_failures_skip_the_bell,
test:crates/farhelm-helm/src/agent_requests.rs::a_late_ssh_removal_failure_skips_the_bell,
test:crates/farhelm-helm/src/notices.rs::a_late_environment_failure_replaces_only_its_own_notice, review

### R-C8CWB: The seal is authoritative

Beyond R-TQ7SN (the seal survives restarts of the environment's supervisor and is never cleared): the helm keeps the
seal to finish the deletion after a restart.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::a_delete_with_other_sessions_left_keeps_the_environment,
review

### R-H82M3: The supervisor decides what remains

Beyond R-CNY1E (no Delete decides from the helm's list, a cache or helm-side storage that a session is the last one).

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::a_delete_with_other_sessions_left_keeps_the_environment,
test:crates/farhelm-helm/src/agent_requests.rs::the_last_sessions_delete_destroys_the_environment

### R-QS05Z: The seal finisher

Beyond R-3XMAB (a sealed environment reports its seal whenever it lists its sessions, so the helm can finish deletion
even after a lost Delete reply): the finisher destroys the environment through the same removal function as host
removal, whenever a connection publishes such a listing.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::a_listed_seal_is_finished_by_the_helm_and_a_failure_waits_for_retry

### R-8TEC5: Seals from other hosts

The problem shows as a failed refresh naming the seal.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::a_seal_from_an_ordinary_host_is_shown_and_never_acted_on

### R-9D4GG: The saved seal

Beyond R-TDR5H (the helm remembers the seal before its first destruction attempt and, after a restart, makes one attempt
to finish it, even for an environment it cannot reach): the attempt time is saved with it.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::startup_finishes_a_remembered_seal_on_a_suspended_sandbox,
test:crates/farhelm-helm/src/store.rs::schema_89_remembers_only_the_first_seal_attempt_until_host_removal

### R-9JJ4R: Retry of a failed destruction

enforced_by:
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::failed_session_sandbox_cleanup_stays_visible_for_explicit_retry,
review

### R-6JWHW: Whole-environment deletion needs no supervisor

Beyond R-GEPV5 (a sealed environment that went unreachable before the helm read the seal shows no sessions, and Delete
sandbox in Hosts is the way out).

enforced_by:
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::session_delete_destroys_the_whole_suspended_sandbox_with_explicit_consent

### R-QPZ8A: Names in a Delete confirmation

Beyond R-HE8FA (the whole-sandbox confirmation warns that everything in the sandbox, unlisted sessions included, will be
removed).

enforced_by: review

### R-V46F9: Bulk Delete of environment sessions

Bulk Delete needs neither a complete member set nor a designated last session.

enforced_by: review

### R-7GYHB: The warned Delete may take leftovers

Beyond R-HE8FA (its confirmation warns that everything in the sandbox, unlisted sessions included, will be removed):
leftover sessions include, for example, one left by a failed Replace.

enforced_by: review

### R-TDZ5G: When removal needs the API key

While the sandbox may still appear, the helm refuses keyless deletion without offering Forget. Passing the settle window
alone never turns a recorded create into local removal.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/hosts_key_tests.rs::delete_after_definite_refusal_removes_only_the_entry_with_or_without_a_key,
test:crates/farhelm-helm/src/tensorlake/hosts_key_tests.rs::a_pending_create_of_any_age_blocks_keyless_deletion,
test:crates/farhelm-helm/src/tensorlake/hosts_key_tests.rs::hosts_offers_to_forget_a_sandbox_and_does_it_on_consent,
test:crates/farhelm-helm/src/tensorlake/hosts_key_tests.rs::consent_forgets_only_what_is_still_unconfirmed, review

### R-91NWJ: Uninstall and agent removal of sandbox hosts

Beyond R-7S8S4 (an agent's host remove of a sandbox host is refused; only the user deletes a sandbox): the panel's
uninstall is refused too, with its remedy.

enforced_by: review

### R-M6SGN: Recipe bases decide their providers

Beyond R-S9FHB (each recipe base states which providers it supports): the decision is exhaustive over bases.

enforced_by:
test:crates/farhelm-proto/src/tensorlake/recipes_tests.rs::shared_bases_preserve_stored_tags_and_provider_compatibility

### R-P15Y8: Recipe size and host allocation

The recipe size applies to future sandboxes. An existing sandbox keeps its own allocation even after the recipe switches
to a container image (R-W34RE, R-Q9K79).

enforced_by: test:crates/farhelm-helm/src/environment/recipes_tests.rs::recipe_edits_preserve_dormant_size, review

### R-MAV0X: Artifacts per recipe and place

Beyond R-6ECXQ (built software and prepared images are kept per recipe and container host, and the first launch there
builds what is missing): Tensorlake keeps its built and prepared snapshots, and Podman its built and prepared images.
The provider and place decide which artifact a build produces.

enforced_by:
test:crates/farhelm-helm/src/environment/recipes_tests.rs::podman_places_round_trip_independently_of_tensorlake_state

### R-R00XY: When preparation is stale

Beyond R-CNX5B (preparation becomes stale after 24 hours, a Farhelm version change or a rebuilt source): the age limit
is strictly more than 86,400 seconds.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::freshness_has_exactly_three_reasons_and_a_strict_age_boundary

### R-1FPMZ: Recipe create and update routes

Beyond R-M101V (creating a recipe under an existing name is refused, and names never change): recipes do not use launch
templates' last-write-wins "PUT creates or replaces".

Why: separate writers protect the records of billed resources (R-ZQ3JT).

enforced_by:
test:crates/farhelm-helm/src/environment/recipes_tests.rs::create_refuses_an_existing_name_and_invalid_input,
test:crates/farhelm-helm/src/environment/recipes_tests.rs::routes_create_update_and_delete_with_distinct_refusals

### R-MGEX3: Labels are display only

Beyond R-3PHWN (only the name identifies a recipe): leaving the label out of a `PUT` is how a client clears it. An
omitted size is different: a container-only recipe keeps the saved one (R-P15Y8). Rows saved before labels existed have
none.

enforced_by: test:crates/farhelm-helm/src/environment/recipes_tests.rs::labels_change_nothing_but_themselves, review

### R-5ZPB9: A used recipe cannot be deleted

Beyond R-M101V (deleting a recipe a host uses is refused): a host uses the recipe when its row's `tensorlake_recipe`
names it, whatever state the host is in and whoever owns it. The route's early check (R-469ZQ) asks the same question.

enforced_by: test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::a_recipe_in_use_cannot_be_deleted

### R-S8BCN: The in-use refusal

The body is `RecipeInUse` in `farhelm-proto`: each host's id and display name, in registry order. It is never cut short,
since the user has to delete every one. The marker (`HelmMarker::RecipeInUse`) tells it apart from the route's other
409s: a capture to confirm, a Tensorlake deletion that no saved key can confirm, cleanup that failed, a Delete already
running, a configuration import that holds recipe admission closed or that committed while the Delete was being admitted
(R-DRTZS). The early check refuses before anything is cancelled or cleaned up (R-469ZQ). A refusal at the final check
can follow finished cleanup.

enforced_by: test:crates/farhelm-helm/src/environment/recipes_tests.rs::refusals_map_to_statuses,
test:crates/farhelm-helm/src/environment/recipes_tests.rs::recipe_delete_waits_for_registration_before_checking_for_users,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::a_recipe_in_use_cannot_be_deleted,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_host_that_appears_during_cleanup_refuses_the_delete_with_the_list,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::an_in_use_refusal_after_the_reply_bound_keeps_the_recipe_and_logs_why,
test:crates/farhelm-helm/src/http_contract_tests.rs::the_recipe_in_use_refusal_serializes_to_the_shared_fixture

### R-469ZQ: The recipe Delete route

Delete takes the host registration lock before checking for hosts that use the recipe and holds it until the registry
marks the recipe as deleting. The final transaction's check (R-5ZPB9) alone would find a newly registered host only
after cleanup could have removed its snapshots. Cleanup runs on a task of its own, outside the registration lock.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_delete_local_state_refuses_answers_at_once_and_cancels_nothing,
test:crates/farhelm-helm/src/environment/recipes_tests.rs::recipe_delete_waits_for_registration_before_checking_for_users,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_delete_waiting_for_a_create_answers_at_the_reply_bound_and_finishes_after

### R-ST7V9: Deleting a recipe without a key

Tensorlake's cleanup checks only Tensorlake state before it requires its key.

enforced_by: review

### R-GR406: Unfinished recipe cleanup

The current base can exclude a provider that still owns resources from an earlier build. Use the cleanup failures and,
at the final store check, the ownership records to identify the providers (R-KHSX4, R-CXHEN).

Containers go by Podman's name for them (falling back to the container ID if empty). A host that uses the recipe is
refused before cleanup starts (R-S8BCN), so these are normally containers with no host entry here. Host display names
are looked up only to explain a failure; if they cannot be read, cleanup goes on and its own reason is kept under "a
container host".

enforced_by: test:podman/failure_tests.rs::recipe_delete_names_each_failed_provider,
test:podman/failure_tests.rs::recipe_delete_names_blocking_containers_once,
test:podman/failure_tests.rs::recipe_delete_reports_a_removed_container_host,
test:podman/failure_tests.rs::recipe_cleanup_survives_an_unreadable_host_list,
test:podman/tests.rs::recipe_delete_rejects_a_short_blocking_container_id,
test:recipes_tests.rs::final_recipe_delete_names_remaining_providers,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_delete_that_fails_after_its_reply_keeps_the_recipe_and_logs_why

### R-Y8CT1: The recipe-place projection

When duplicate Farhelm IDs prevent use of a place, `RecipePlaceView` and its affected `CreationProposal` entries carry
`duplicate_identity` alongside the refusal. Omit the field otherwise. The raw Farhelm ID and a confirmed holder's
display name let the GUI distinguish host text from its own words. Neither machine ID nor UID travels in this field.

Keeping the refusal separate lets an unavailable row still explain both its build failure and its artifact freshness. On
a container host with no job and no recorded failure, unfinished work is a status of its own: a recorded image that was
never prepared is reported as incomplete preparation, a recorded build or preparation start without a recorded image as
an interrupted build, and a Rebuild cut short over a prepared image as an interrupted rebuild, which leaves readiness
unchanged. A base that can no longer run there does not hide it (R-M56KF). None of them promises that a launch or
Rebuild will finish the work, because a retry can be refused for a while after an interruption. Accepted: once the
prepared image is stale, a Rebuild cut short while preparing cannot be told apart from an ordinary renewal, so the stale
reason and the pending cleanup show instead. A container host's build time and agent versions describe its recorded
software image, which the next preparation starts from. After a failed or interrupted preparation, the prepared image
can still come from an older one.

The catalog can report the account's snapshot state even when the place list omits the account. The two reads share the
projection (R-WVPRC) but can observe different moments in a running job.

enforced_by: test:podman/tests.rs::a_place_reports_the_software_images_build_time_and_agent_versions,
test:crates/farhelm-helm/src/ui_channel_tests.rs::recipe_places_keep_usable_history_and_single_provider_places,
test:podman/tests.rs::a_place_reports_unfinished_work_without_losing_the_previous_image,
test:podman/failure_tests.rs::rebuild_keeps_a_helper_record_until_it_publishes_both_images,
test:crates/farhelm-helm/src/ui_channel_tests.rs::account_place_and_catalog_share_snapshot_and_job_state, review

### R-XG86S: Rebuild refuses over a preparation

Why: joining a preparation-only job could otherwise claim a Rebuild that never ran.

enforced_by: review

### R-88QNM: Where a failed place check is kept

The build registry keeps it until the next job at that place, the recipe's Delete, or a configuration import.

enforced_by: test:podman/tests.rs::a_first_rebuild_refused_at_admission_shows_its_reason_without_a_recipe_entry,
test:crates/farhelm-helm/src/ui_channel_tests.rs::recipe_places_show_a_failure_kept_only_in_the_build_registry,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_configuration_import_closes_recipe_admission_until_it_ends

### R-8N111: Place jobs and the fleet feed

The pushed recipe places are what never show a finished job still building.

enforced_by:
test:crates/farhelm-helm/src/ui_channel_tests.rs::a_place_jobs_admission_step_and_end_reach_the_connected_ui

### R-4NBG4: Resolved secrets are transient

Both types live in `crates/farhelm-helm/src/environment/recipes.rs`; credential delivery
(`crates/farhelm-helm/src/credentials`) is what resolves them.

enforced_by: review

### R-EKE6Y: Background Podman checks

Beyond R-CNTV1 (opening the launcher refreshes the container checks in the background): unusable hosts are kept with
their reasons, and the route answers at once.

enforced_by:
test:crates/farhelm-helm/src/environment/podman_probe.rs::refresh_is_background_deduplicated_and_route_bound

### R-PD32Z: The container check on the hosts list

`container_check` carries the cached check's readiness: the time it was checked, whether a check is running, whether the
host is usable, the reason, and, when a usable host's account is confirmed not to linger, the command an administrator
can run to turn that on and an opaque `lingering_target` for that machine and account, with `lingering_unverified` set
when the latest check could not read the setting. It never carries the machine id or uid (R-8A4M7, R-Q0BDK). The fleet
feed bumps bring a check's start and end to a connected GUI through the hosts collection. The last completed check's
`check_id` distinguishes checks that finish in the same second.

For a duplicate Farhelm ID refusal, `container_check` also carries `duplicate_identity` with the raw Farhelm ID and the
current holder's display name if confirmed from the same host list. Omit the field otherwise. This
`DuplicateIdentityRefusal` contains neither machine ID nor UID.

enforced_by:
test:crates/farhelm-helm/src/ui_channel_tests.rs::a_container_check_reaches_the_connected_ui_when_it_starts_and_when_it_ends,
test:crates/farhelm-helm/src/hosts.rs::container_checks_follow_the_current_farhelm_id_holder,
test:crates/farhelm-helm/src/environment/podman_probe.rs::a_moved_claim_is_announced_before_publication_unlocks

### R-1PB86: Keep sessions running applies to the account shown

The request body is strict. The helm derives the target from the host entry, machine and account with a random key held
for its lifetime, so a target from before a restart is refused. When the command's own guard refuses, the helm finishes
a new check before replying. If that check finds no different identity, the guard's own refusal stands. Both that
refusal and a confirmed mismatch answer 409 so the GUI keeps the answer until a later check (R-8A4M7).

The confirmed warning lives in memory with the cached check. It survives a failed check and one that could not read the
machine and account, though an unusable host shows only its reason (R-CWJ7Q). Accepted gap: a restart, a retarget or an
Adopt forgets it (R-25TBR), and an unreadable check after that shows no warning.

enforced_by: test:podman_probe/lingering_tests.rs::the_button_uses_only_an_opaque_target_for_this_entry_and_helm,
test:podman_probe/lingering_tests.rs::a_press_changes_nothing_on_another_machine,
test:podman_probe/lingering_tests.rs::a_lingering_read_from_another_login_cannot_authorize_a_warning,
test:podman_probe/lingering_tests.rs::a_failed_recheck_keeps_the_lingering_guards_own_refusal,
test:podman_probe/lingering_tests.rs::a_lingering_press_reports_a_replacement_even_when_admission_fails,
test:podman_probe/lingering_tests.rs::an_unreadable_setting_on_a_replacement_retires_the_old_warning,
test:podman_probe/lingering_tests.rs::an_unreadable_check_after_a_timeout_keeps_the_last_confirmed_warning

### R-25TBR: Adoption and the old claim

Beyond R-H69T6.

enforced_by:
test:crates/farhelm-helm/src/environment/podman_probe.rs::adoption_clears_the_previous_podman_check_and_unused_claim

### R-A7P8K: Bounded container replies

Beyond R-0Z07M (deleting a container's own host answers within the 20-second bound, and a failure after the reply shows
according to whether the container was known sealed):

- The leftover listing asks the container hosts concurrently, so the bound applies to the slowest of them, and drops its
  read at the bound.
- A leftover's Delete replies that its cleanup carries on, and the list's next read shows whether the container is gone.
- Removing a host whose removal deletes its machine replies the same way: the host leaves the hosts list once its
  removal finishes, or stays listed if it fails. The reason is then in the notices bell, or in the seal record with
  **Retry** for a sandbox or container whose seal the helm already knew when that Delete began (R-3575J).
- Turning lingering on for a container host replies the same way. A late success shows when the follow-up check confirms
  lingering is on and clears the warning. If that check cannot read the setting, the warning stays and is marked
  unverified (R-8A4M7). A late refusal is only in the helm's log. The warning stays unless a fresh check found a
  different machine or account, in which case the new check replaces it.
- Forgetting a container host (R-S6JK2) replies the same way: the host and its containers leave the hosts list once it
  finishes, or stay listed on late failure, with the reason on the row if the attempt is still current (R-Q0EWA). The
  separate offer check changes nothing. If it times out, choose Remove again to repeat it.

Why: every host-waiting route the GUI sends is bounded.

enforced_by:
test:crates/farhelm-helm/src/environment/forget_host/tests.rs::a_slow_forget_publishes_progress_then_the_result,
test:crates/farhelm-helm/src/environment/forget_host/tests.rs::a_late_refusal_before_the_provisioning_lock_reaches_the_row,
test:podman/tests.rs::a_leftover_listing_answers_at_the_reply_bound_when_its_host_stalls,
test:podman/tests.rs::a_leftover_delete_answers_at_the_reply_bound_and_its_removal_finishes_after,
test:podman/tests.rs::the_listing_asks_its_container_hosts_concurrently,
test:crates/farhelm-helm/src/environment/podman_probe/lingering_tests.rs::a_silent_host_is_answered_at_the_bound_and_a_late_success_clears_the_warning,
test:podman_probe/lingering_tests.rs::an_unreadable_check_after_a_timeout_keeps_the_last_confirmed_warning,
test:crates/farhelm-helm/src/provisioning/session_launch_failure_tests.rs::a_container_host_removal_answers_at_the_reply_bound_and_finishes_after

### R-9W3V3: Row-backed leftovers use host Delete

enforced_by:
test:crates/gui/farhelm-gui/src/settings/containers_tests.rs::a_leftover_with_a_host_row_is_deleted_through_host_removal,
review

### R-FXS85: Forgetting an absent capture

Recipe Delete can ask for consent to forget that tag even if the absence report came after a previous Delete's reply
timed out. If the image exists at the confirmed Delete, the usual ownership and usage checks apply.

enforced_by: test:podman/failure_tests.rs::recipe_delete_needs_explicit_consent_to_forget_an_absent_capture,
test:podman/failure_tests.rs::lost_or_invalid_commit_reply_retains_tag_ownership_until_confirmed_cleanup,
test:podman/tests.rs::unresolved_commit_absence_retains_ownership_until_positive_identity

### R-TXBF3: No startup cleanup

Beyond R-S1AE1 (nothing automatically continues an interrupted launch at helm startup): no startup worker cleans Podman
leftovers either.

enforced_by: review
