# Many module manifests under-declare `depends` and `implements`, so spec routing skips rules their code carries

Reviewed commit: 0707b8918569d7e6cbfe7be26310413179fc1784

## TLDR

No behavior is wrong today. The spec tree routes a change to the rules a module declares it `depends` on and
`implements`. Reviewers of every module group found manifests that leave out modules their code calls and product parts
whose promises their code decides, so a change to that code is not shown the rules it can break. Some of the missed
parts guard sensitive promises: credential delivery to terminals (m12/f11), never baking credentials into snapshots
(m07/f3), session identity for confirmations (p05/f3), agent approvals (p01/f3) and compared-identity spoofing (m01/f2).
`spec-for check` prints many of these as warnings.

## Details

Bucket: `other`. From the trailing review of `b2d540a8..0707b891` (run bfc60e63-3574-41fe-ad2f-3f5afa0bed46). The 29
sections below are the reviewers' records, copied from their findings logs; line numbers are against the reviewed commit
each names (the tip above unless a section says otherwise).

### The module that delivers credentials to agent and tab terminals is not routed to the credential rules.

Reviewer record `m12/f11` (finding); location: crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md:3.

Reviewer's TLDR: An agent changing how a terminal host is started, which is where Farhelm reads the managed GitHub token
and the agent-credentials file and puts them into the agent's or shell tab's environment, is not shown the credential
rules. Those rules say the token is read afresh at every spawn and Restart, is never stored in a session launch or on a
command line, and reaches only the terminal's child. A change to this spawn path could break one of them, for example by
caching the token or writing it into the launch record, and nothing in the routed reading would name the rule broken.

Code at the tip: crates/farhelm-supervisor/src/service/core/host_launch.rs:464-470 reads
`crate::recipe_credentials::RecipeCredentials::read(host_file(state_dir))` once per agent spawn ('Only the terminal
child receives these values'). :519-533 calls
`crate::github_token::inject(&mut env, &github_token::host_file(state_dir))` and `credentials.inject(&mut env)` into the
child's environment. crates/farhelm-supervisor/src/service/core/host_tabs.rs:623-632 does the same for a tab spawn.
host_restart.rs, which this module also owns, drives Restart's spawn through the same path. Both modules are
farhelm-common's (crates/farhelm-supervisor/src/lib.rs:94-97 re-exports
`farhelm_common::{github_token, recipe_credentials}`). The governing rules: CONTRACT/environments-credentials.md:55-57
R-865TB ('the supervisor reads it afresh at every agent spawn, tab spawn and Restart and injects `GH_TOKEN`') and
R-YR3Z7 ('never persisted in a session launch or passed on a command line'); crates/SHARED/agent-credentials.md
(participants at :2: farhelm-common, helm credentials, supervisor launch, checkouts, proto; 'the supervisor's launch
reads them at spawn'); and launch CONTRACT R-SQYV8 and R-FXQYA. host_launch's manifest
(crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md:2-4) has implements = [terminal-core, terminal-tabs,
session-creation, sessions-lifecycle, sessions-restart, process-cleanup], with no environments-credentials. Its depends
list lacks crates/farhelm-common, and the module is not a participant of SHARED/agent-credentials.md. It does depend on
the launch module, so launch's CONTRACT (R-SQYV8, R-FXQYA) is routed. The product part's R-865TB and R-YR3Z7, the shared
contract, and launch INTERNALS (where the token-freshness tests are cited, :194-196) are not.
`.agents/spec-compliance-review.md`, 'Manifest honesty', says implements means the module 'can change whether the part's
promises hold', and that 'an under-declared `implements` is invisible to every other check'. This code can change
R-865TB and R-YR3Z7 directly. Related: the same manifest also omits crates/farhelm-supervisor/src/agent_kind, which
host_launch.rs:52 and host_restart.rs:109 and :232 use (IntegrationSnapshot, LaunchPhase). Fix: add
environments-credentials to host_launch's implements, add crates/farhelm-common and
crates/farhelm-supervisor/src/agent_kind to its depends, and add the module to SHARED/agent-credentials.md's
participants (or move the reads into the launch module that already participates).

Reviewer's suggested bucket: other, with a case for highest. The code today honors the rules: host_launch.rs:519-521
comments that the host receives the token only in its child's stdin spec, and c8 records that the host process starts
with an empty environment. The defect is routing, which hides the credential rules from future changes to the exact code
that handles the secrets. If the commissioner treats a routing gap on a credential path as able to lead a reader into a
security mistake, it is highest; I lean other because no current text misstates anything.

Confidence: confirmed (code, manifests and the shared contract's participant list read at the tip).

proposed_drop: none

possible_cover: none

### Environment and Tensorlake manifests do not implement environments-credentials, whose promises their preparation and tunnel code decide

Reviewer record `m07/f3` (finding); location: crates/farhelm-helm/src/environment/CONTRACT.md:4.

Reviewer's TLDR: Nothing is wrong for users today. But a future change to how prepared snapshots or container images are
made, or to recipe tunnels or endpoint resolution, would not send its reviewer to the product promise that Farhelm never
bakes its credentials, GitHub token or tunnels into a prepared snapshot. A regression that leaked a saved credential
into a shared prepared image could pass spec review unrouted.

CONTRACT/environments-credentials.md R-JABXZ (summary line 89-90, detail 358-365): "Farhelm delivers none of its own
endpoint credentials, GitHub tokens, gh Git configuration or tunnels to the preparer sandbox: preparation invokes no
credential delivery or gh setup and creates no tunnels." The code that decides this is owned by these two modules:
Tensorlake preparation (crates/farhelm-helm/src/tensorlake/prepared.rs, build.rs preparer create around :2650), Podman
preparation (crates/farhelm-helm/src/environment/podman.rs, environment/podman/build.rs), and recipe tunnels
(crates/farhelm-helm/src/tensorlake/tunnels.rs, claimed by environment). R-CZ971 ("setup, connection and replacement
delivery resolve the current saved values") is implemented in part by `resolve_endpoint` in
crates/farhelm-helm/src/tensorlake/recipes.rs:326-345, also claimed by environment. Yet `implements` in
crates/farhelm-helm/src/environment/CONTRACT.md:4 and crates/farhelm-helm/src/tensorlake/CONTRACT.md:4 omits
environments-credentials (implementers today: gui_api, settings GUI, supervisor launch, common, provisioning, store,
credentials). `.agents/spec-compliance-review.md`, "Checks beyond the verdicts" (Manifest honesty): `implements` means
the module can change whether the part's promises hold, and "An under-declared `implements` ... quietly lightens the
module's obligations, so report it even when the change itself complies." Verify:
`grep -rln environments-credentials crates --include=CONTRACT.md`. Fix: add "environments-credentials" to both modules'
`implements`.

Reviewer's suggested bucket: other (routing completeness; no shipped behavior is wrong). It guards a credential promise,
so if the commissioner weighs routing gaps on security promises higher, `high`.

Confidence: confirmed.

proposed_drop: none

possible_cover: none

### Modules that hold session-identity promises do not declare that they implement the part.

Reviewer record `p05/f3` (finding); location: CONTRACT/session-identity.md;
crates/gui/farhelm-gui/src/approvals/CONTRACT.md:5; crates/farhelm-helm/src/store/CONTRACT.md.

Reviewer's TLDR: The session-identity part is the promise that a confirmation or approval acts on exactly the session it
showed, on exactly one host entry. Several pieces of code that keep that promise are not linked to the part, so a change
that let an approval card, a Delete or Replace confirmation, the session cache or the remembered selection follow a bare
ID to another host entry would not be routed to the part for review.

grep '"session-identity"' over crates/**/CONTRACT.md lists only proto, proto gui_api, farhelm agent, helm session_list,
manager, agent_requests, approvals, ui_channel and sessions. Not declared, though they decide whether the part's rules
hold: (1) crates/gui/farhelm-gui/src/approvals (implements at CONTRACT.md:5) holds the waiting card's session reference;
R-6P0SX is enforced by
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::session_references_stay_raw_copyable_identities, and
model.rs:718 documents the card's full reference. (2) crates/gui/farhelm-gui/src/session_list owns the Delete and
Replace confirmations R-6P0SX also covers. (3) crates/farhelm-helm/src/store owns store.rs, whose tests enforce R-H2AN6
(store.rs:16790 cache_admission_and_reads_require_representable_session_references) and R-KNJ10 (store.rs:17542
host_entry_uuids_follow_the_entry_lifetime). (4) crates/farhelm-helm/src/preferences R-ZRV3J/R-093R3/R-FVEH4 make the
remembered selection and visit history full entry-bound references (the isolation R-CD77R promises). CONTRACT/index.md
has no special routing for this part, so the manifest is the only edge. .agents/spec-compliance-review.md, "Manifest
honesty": an under-declared implements is invisible to every other check. Fix: add "session-identity" to those four
manifests.

Reviewer's suggested bucket: other (routing/manifest defect, no runtime effect; the underlying promise concerns
wrong-target actions, but no code defect is shown).

Confidence: confirmed (manifests and cited tests read).

proposed_drop: none

possible_cover: f1/f2 are the same class of defect for harness parts; the GUI and helm-store groups may report these
manifests too.

### Three modules enforce agent-cli-approvals / agent-cli-core rules but do not declare those parts in `implements`

Reviewer record `p01/f3` (finding, narrowed); location: crates/farhelm-helm/src/manager/CONTRACT.md:5.

Title: Three modules enforce agent-cli-approvals / agent-cli-core rules but do not declare those parts in `implements`

Reviewed commit: 0707b8918569d7e6cbfe7be26310413179fc1784

TLDR: The spec tree routes reviews by each module's `implements` list. Several modules whose code decides whether
agent-approval promises hold omit the relevant agent CLI parts. A change to the permission switches or the Stop and
Delete cards could weaken an approval guarantee without routing the reviewer to the rules it breaks.

Details (each checked with `python3 -B scripts/spec-for <file>`, which omits the part missing from each manifest):

- crates/farhelm-helm/src/manager/CONTRACT.md implements agent-cli-launch but not agent-cli-approvals, while
  crates/farhelm-helm/src/hosts.rs (owned by manager) holds the independent own-host and fleet-wide permission routes
  that R-532BN pins (its enforced_by test is
  crates/farhelm-helm/src/hosts.rs::own_session_permission_route_is_independent_and_requires_an_explicit_value).
- crates/gui/farhelm-gui/src/hosts/CONTRACT.md implements agent-cli-launch but not agent-cli-approvals, while
  crates/gui/farhelm-gui/src/hosts/settings.rs draws the "Manage sessions on this host without asking" and "Run farhelm
  commands without asking" switches that R-4WE27 and R-532BN specify.
- crates/gui/farhelm-gui/src/approvals/CONTRACT.md implements agent-cli-approvals, -environments and -launch but not
  agent-cli-core, while its model draws the Stop and Delete cards that R-1K60C, R-C5WEG and R-WEFWM (agent-cli-core)
  specify; their enforced_by tests are
  crates/gui/farhelm-gui/src/approvals/model_tests.rs::stop_and_delete_cards_describe_the_target_program.
- .agents/spec-compliance-review.md, "Manifest honesty": "An under-declared `implements` is invisible to every other
  check and quietly lightens the module's obligations, so report it even when the change itself complies."
- Fix: add agent-cli-approvals to the manager and GUI hosts modules and agent-cli-core to the GUI approvals module, then
  rerun `python3 -B scripts/spec-for check`.

Suggested bucket: other (routing/manifest defect; the code complies today, but the missing edge removes review coverage
of approval guarantees).

Confidence: confirmed (manifests and spec-for output read at the tip; whether a maintainer intended those modules to be
reached only through agent_requests' depends edge is not recorded)

proposed_drop: none

possible_cover: none

### The hosts module under-declares `implements`. It owns the adopt prompt that the security part's R-ZTSHZ names, but it does not list `security`.

Reviewer record `m01/f2` (finding); location: crates/gui/farhelm-gui/src/hosts/CONTRACT.md:5.

Reviewer's TLDR: The security promise that compared identities (the installation id in a host's 'Accept identity'
prompt) never look alike is realized by the hosts module's code, which chooses the identity spelling there. The hosts
manifest does not say it implements the security part. So planning work on that promise (`spec-for --part security`)
never points at the hosts module, and a hosts change is not routed to CONTRACT/security.md.

CONTRACT/security.md:109-110 (R-ZTSHZ) says identity labels the user compares, 'such as installation ids in the adopt
prompt', show spaces visibly. The adopt prompt is crates/gui/farhelm-gui/src/hosts/menu.rs:371-373 ('Accept identity ' +
`HostText::identity(reported)`), and the identity detail lines are hosts/identity/phase.rs:261-267 (`install_id` ->
`HostText::identity`, citing R-ZTSHZ). Switching either call to `HostText::from_host` would break R-ZTSHZ without
touching components, so hosts 'can change whether the part's promises hold' (.agents/spec-compliance-review.md 'Manifest
honesty'). hosts/CONTRACT.md:5 `implements` lists hosts-ui, hosts-connection, hosts-provisioning, tensorlake-hosts,
keyboard-focus, desktop-chrome-and-ui, environments-recipes and agent-cli-launch, but not security.
`spec-for --part security` lists crates/gui/farhelm-gui and components as the GUI implementers, not hosts.
`spec-for check` warns about this (phase.rs, phase/tests.rs and hosts/tests.rs cite rules of part security, which hosts
does not implement). The same holds less sharply for approvals: approvals/card.rs and host_add.rs use
`HostText::identity` for compared IDs under R-B9RH8, and approvals/CONTRACT.md:5 also omits security. Mitigation: hosts
depends on components, whose summary carries R-9KBGZ (the identity spelling), so a hosts reviewer still meets the
mechanism, but not the product promise or its adopt-prompt example. Fix: add `security` to hosts' implements, and
consider adding it to approvals'.

Reviewer's suggested bucket: other. This is a routing and under-declaration defect around an anti-spoofing promise; no
behavior is wrong today. It would be high only if the triager weighs a missed security-part routing more heavily.

Confidence: confirmed (manifest, code call sites and the --part security output read).

proposed_drop: none.

possible_cover: the spec-for check warnings already print this; nothing else known.

### Four m01 module manifests still under-declare `depends`

Reviewer record `m01/f3` (finding); location: crates/gui/farhelm-gui/src/hosts/CONTRACT.md:3.

Title: Four m01 module manifests still under-declare `depends`. This is the same defect class as known finding m03/f1,
but in different modules (m01's), so it is not a restatement. Reviewed commit: 0707b8918569d7e6cbfe7be26310413179fc1784
(resulting manifests; the lists were set in 90ee3215ad). TLDR: The spec routing tool gives a module's reviewer the
summaries of the modules it declares it depends on. Several GUI modules call into modules they do not declare. A
reviewer of a change there is never shown the contract their code relies on. The most consequential case: the hosts
module's environment Suspend and Resume reuse the session list's suspend and resume commands and its activity read,
'whose contract this keeps', but a hosts change is not routed to the session list's contract. Details (production
imports at the tip, owners as reported by `spec-for --json <path>`):

- hosts (hosts/CONTRACT.md:3, depends lacks session_list, launcher and desktop): hosts/lifecycle.rs:61
  `use crate::session_list::environment::{self, CARRIES_ON}` (module docs :19 and :29 say it uses
  `session_list::environment::read_activity`, `suspend_command` and `resume_command`, 'whose contract this keeps');
  hosts/lifecycle.rs:56 `use crate::launcher::launch::host_lifecycle_refusal`; hosts/menu.rs:488
  `crate::desktop::updates::check_now(cx)`; hosts/progress/card.rs:337 `crate::desktop::linux_title_bar::content_area`.
- focus (focus/CONTRACT.md:3, depends = components and layers only): focus.rs:1738 `crate::prompt::when_shown` (prompt
  module); actions.rs:501 `crate::settings::SEARCH_CONTEXT` (actions.rs is owned by focus; settings module).
- desktop (desktop/CONTRACT.md:3, lacks session_list): help_menu.rs:64
  `use crate::session_list::host_rail::expansion::Expansion`.
- approvals (approvals/CONTRACT.md:3, lacks settings): approvals/model.rs:30
  `use crate::environment_ui::{AgentLaunchPlace, ProviderUi}` (environment_ui.rs is owned by the settings module). These
  are code references, not doc links; the doc-only links I found are excluded (host_text.rs:329 to prompt,
  text_input.rs:405 to drafts). Method: a read-only script listed `crate::X` references in each module's non-test files,
  outside `#[cfg(test)] mod` blocks, and mapped each X to its owner with spec-for; each hit was then read by hand.
  Harness has none. Fix: add the missing modules to each `depends` list; for hosts, session_list is the one that
  matters, since hosts keeps a session_list contract. Suggested bucket: other. This is routing and manifest honesty; no
  runtime behavior is wrong. Confidence: confirmed (each import line read). proposed_drop: none. possible_cover: m03/f1
  is the same defect class for the settings, templates, terminal and store manifests. It does not name these modules, so
  a combined fix might cover both.

### The grid model under-declares `implements`. Its `tunnel_port` is where R-RN9SB's address list lives, but it does not list open-url-and-tunnels. Its `depends` also omits farhelm-proto's crate-level text module.

Reviewer record `m01/f4` (finding); location: crates/gui/farhelm-grid-model/CONTRACT.md:3-4.

Reviewer's TLDR: The product promise about which terminal links get the Mac app's 'Cmd-click to tunnel' offer (localhost
and its subdomains, 127.0.0.0/8, ::1, the unspecified addresses, never LAN addresses) is decided in the grid model
crate. That crate's manifest does not say it implements the tunnels part. So planning work on that part
(`spec-for --part open-url-and-tunnels`) is never pointed at the code that decides the offer, and a grid-model change is
not routed to the part's rules.

CONTRACT/open-url-and-tunnels.md:56 (R-RN9SB summary) and :240-244 (detail). R-RN9SB's own enforced_by names
`crates/gui/farhelm-grid-model/tests/links.rs::tunnel_ports_are_offered_only_for_normalized_loopback_and_wildcard_hosts`.
The code is crates/gui/farhelm-grid-model/src/links.rs:108-133 `tunnel_port`, which carries the host classification
(localhost or *.localhost, IPv4/IPv6 loopback or unspecified, port 0 refused, the 4096-byte cap). Changing it changes
whether R-RN9SB holds, which is the 'Manifest honesty' test for `implements` in .agents/spec-compliance-review.md.
crates/gui/farhelm-grid-model/CONTRACT.md:4 lists only terminal-core, terminal-links and file-links.
`spec-for --part open-url-and-tunnels` lists implementers (approvals, settings, terminal, the helm and others) but not
farhelm-grid-model. `spec-for check` prints the matching warning. Mitigation: the helm reclassifies the link when the
tunnel is requested and is the authority (links.rs:118), so a wrong offer cannot open a tunnel the helm refuses.
Separately, CONTRACT.md:3 `depends` lists only crates/farhelm-proto/src/grid, while the crate's production code also
uses `farhelm_proto::text::escaped`, which spec-for attributes to the crates/farhelm-proto crate-level module. This
revises c2: c2's grid-model -> open-url-and-tunnels item, set aside there without an individual audit, is raised here.
Fix: add open-url-and-tunnels to `implements` and crates/farhelm-proto to `depends`.

Reviewer's suggested bucket: other. This is routing; the helm remains the authority on tunnels, and behavior matches the
rule.

Confidence: confirmed (manifest, code and --part output read).

proposed_drop: none.

possible_cover: the spec-for check warning prints it; nothing else known.

### Settings, templates, terminal and store CONTRACT manifests under-declare `depends`

Reviewer record `m03/f1` (finding, narrowed); location: crates/gui/farhelm-gui/src/templates/CONTRACT.md:3.

Reviewer's TLDR: No user-visible effect. A spec reader or the routing tool would believe these GUI areas do not rely on
the session list, the desktop/title-band module, the hosts module, the session pane, the focus coordinator or each
other, so a change to those modules' contracts (for example the session list's Delete-busy check or the focus
coordinator's moved-on test) is not routed to the reviewers of the areas that call them.

`.agents/spec-compliance-review.md`, "Checks beyond the verdicts" (Manifest honesty), asks each manifest to declare "the
dependencies it uses"; `scripts/spec-for` routes a module's reviewers to the CONTRACT of each module it `depends` on
(scripts/spec-for:93), so an omission removes that routing. Production (non-test) calls at the tip into modules with
their own CONTRACT that are missing from the caller's `depends`:

- templates: `crate::desktop::title_band` (templates/armed.rs:61), `crate::session_pane::details`
  (templates/armed.rs:64).
- terminal: `crate::session_list::menu::skips_questions` and `crate::session_list::delete::busy`
  (terminal/set.rs:668,1658,2301), `crate::desktop::linux_title_bar::content_area` (terminal/disclosure.rs:158,180;
  terminal/drag_notice.rs:203), `crate::desktop::title_band` (terminal/text_size.rs:43), `crate::hosts::identity::tint`
  (terminal/attached.rs:2610).
- settings: `crate::desktop::updates` (settings/app.rs:26; settings.rs:660,941,1344), `crate::update_readout` and
  `crate::whats_new` (desktop-claimed; settings/app.rs:27, settings/choices.rs:499),
  `crate::terminal::tunnels::ask_consent` (settings.rs:1464), `crate::session_list::age` (settings/recipes.rs:103,
  settings/tensorlake_sandboxes.rs:73).
- store (depends: helm-client, gui_api, components, layers): `crate::focus` (operations.rs:76,1101: the moved-on test
  R-51X61 in store/CONTRACT.md relies on), `crate::actions` (focus-claimed; session.rs:55,218
  `actions::reset_key_capture`), `crate::terminal::attached::OpenStream` (session.rs:61). Verify: grep `crate::<module>`
  over each module's directory and owned files, excluding tests, and compare with the `depends` arrays. Fix: add the
  missing modules to each `depends` (spec-for permits sibling dependencies and has no cycle check), or move the shared
  helpers into an already-declared foundation.

Reviewer's suggested bucket: other (routing and documentation accuracy; no runtime consequence).

Confidence: confirmed (source greps at the tip).

proposed_drop: none

possible_cover: none known; a general depends-audit item could cover it.

### launches' depends list is incomplete against its owned code.

Reviewer record `m06/f3` (finding, narrowed); location: crates/farhelm-helm/src/launches/CONTRACT.md:3.

Reviewer's TLDR: launches omits manager from `depends`. checkout_config.rs:1075, :1098 call hosts::registry_row.
crates/farhelm-helm/src/manager/CONTRACT.md:13 owns hosts.rs.

Revision reason: the turn-1 premise is now settled. feed.rs is owned by the crate-root module
(crates/farhelm-helm/CONTRACT.md:14), which spec-for already routes as an ancestor, so the feed use is not a gap and is
dropped from this finding. scripts/spec-for routes a module's work to the CONTRACT of each module it `depends` on
(spec-for:93, step 4) and its check validates only visibility, not completeness (spec-for:196), so nothing catches this.
A reviewer of a checkout-config change misses the manager CONTRACT.

Reviewer's suggested bucket: other. Manifest honesty and routing; no security or data-loss route.

Confidence: confirmed (manifests and call sites read).

proposed_drop: no.

possible_cover: none known.

### credentials' depends list is incomplete against its owned code.

Reviewer record `m06/f4` (finding); location: crates/farhelm-helm/src/credentials/CONTRACT.md:3.

Reviewer's TLDR: credentials declares depends = [farhelm-common, helm client, environment, provisioning, store,
farhelm-proto/src/gui_api]. Its owned files also use the tensorlake module (credential_delivery.rs:12 imports
tensorlake::recipes::{ResolvedEndpoint, StoredEndpoint, StoredRecipe}; credentials.rs:110 and :164 use
tensorlake::recipes::now_secs) and the sessions module (credentials.rs:302 and credential_delivery.rs:38 use
sessions::HOST_REPLY_BOUND).

Ownership: credential_delivery.rs and credentials.rs are claimed by credentials/CONTRACT.md:13, :28. access.rs, also
used, belongs to the declared client module (client/CONTRACT.md:8), so it is not a gap. The tensorlake gap matters most:
delivery resolves each recipe's stored endpoint and token-credential selection through tensorlake's recipe types, and
credentials.rs users() queries tensorlake_recipes JSON paths ($.claude.token_credential and so on) to protect deletion
(R-K187S). The shape of those recipe fields is tensorlake's contract, and a recipe-schema change there is not routed
back to credentials, nor is a credentials change routed to the tensorlake CONTRACT. R-VGMBW's 'the helm's host reply
bound' is sessions' HOST_REPLY_BOUND. spec-for routes only declared depends (spec-for:93) and checks only visibility
(spec-for:196). Sibling finding f3 is the same defect in launches.

Reviewer's suggested bucket: other. Manifest honesty and routing. The deletion guard's dependence on tensorlake's recipe
JSON shape is credential-adjacent, but no route to credential loss or exposure is established.

Confidence: confirmed (manifest and call sites read).

proposed_drop: no.

possible_cover: none known.

### Environment and Tensorlake manifests omit modules their code depends on

Reviewer record `m07/f1` (finding); location: crates/farhelm-helm/src/environment/CONTRACT.md:3.

Reviewer's TLDR: Nothing changes for a user today. A future change to the approvals, credentials, sessions or
recipe-vocabulary code that these modules rely on would not route a reviewer to the environment or Tensorlake rules it
can break (for example the environment Delete's card denial, or the builder sandbox name that embeds the recipe name),
so such a regression is more likely to pass spec review.

`.agents/spec-compliance-review.md`, "Checks beyond the verdicts" (Manifest honesty), requires each module to declare
the dependencies it uses.

- crates/farhelm-helm/src/environment/CONTRACT.md:3 `depends` lists client, manager, provisioning, store, tensorlake,
  farhelm-proto and gui_api. Code the module owns also uses: crates/farhelm-helm/src/credentials
  (crates/farhelm-helm/src/tensorlake/recipes.rs:78,90,334 call `crate::credentials::has_kind` and
  `crate::credentials::secret`; the module's own R-4NBG4 names credential delivery as what resolves its secret types);
  crates/farhelm-helm/src/approvals (crates/farhelm-helm/src/sessions/sandbox.rs:186
  `state.approvals.deny_session(key)`, the first step R-8KXJG promises); crates/farhelm-helm/src/sessions (sandbox.rs:15
  `use super::*;`, the session routes it extends); crates/farhelm-helm/src/session_list
  (crates/farhelm-helm/src/environment/podman_probe.rs:11 `crate::aggregate::host_display_name`).
- crates/farhelm-helm/src/tensorlake/CONTRACT.md:3 `depends` lists client, environment, manager, provisioning, sessions,
  store and gui_api, but not the root crates/farhelm-proto, which owns `farhelm_proto::recipes` and
  `farhelm_proto::tensorlake::recipes` (spec-for resolves crates/farhelm-proto/src/recipes.rs and
  src/tensorlake/recipes.rs to crates/farhelm-proto). crates/farhelm-helm/src/tensorlake/build.rs:85 and :619-748 use
  them, and proto's R-8STPK (the recipe name grammar exists because the name is embedded verbatim in the builder's
  sandbox name) is a contract with this module's R-B0VDK and R-ZK4YA. The Tensorlake-claimed
  crates/farhelm-helm/src/provisioning/tensorlake_add.rs:400 also uses `crate::aggregate` (session_list). Verify: grep
  `crate::credentials`, `state.approvals`, `crate::aggregate` and `farhelm_proto::recipes` in the files above;
  `python3 -B scripts/spec-for --json <file>` names the owning modules. Fix: add the missing entries to each `depends`
  (or move the code, such as the secret resolver in tensorlake/recipes.rs, to the module that should own it).

Reviewer's suggested bucket: other (routing completeness; no user-visible behavior).

Confidence: confirmed.

proposed_drop: none

possible_cover: none

### The launch module's manifest omits part terminal-tabs, which its tab-startup code can break

Reviewer record `m09/f1` (finding); location: crates/farhelm-supervisor/src/launch/CONTRACT.md:4.

Reviewer's TLDR: A future change to how terminal tabs start (which processes sit inside a tab's cleanup scope, which
variables are stripped before the tab's shell runs) would not be routed to the terminal-tabs product promises, so a
reviewer of that change would not be told to check promises like "closing a tab kills its shell and its processes" or
"services the tab's startup files start die with the tab".

crates/farhelm-supervisor/src/launch/CONTRACT.md front matter (`implements`, line 4 at tip) lists session-creation,
launcher-flow, sessions-lifecycle, checkouts, ..., terminal-core, session-status-row, but not terminal-tabs. Yet the
module owns crates/farhelm-supervisor/src/launch.rs, whose `tab_window_command` (around launch.rs:725-760 at tip)
decides that the scope prefix wraps the tab helper and the shell so the shell is inside the cgroup (its doc comment
cites R-1TMAS, "kills that shell and its processes"), and `exec_tab_shell` strips the agent marker and TMUX/TMUX_PANE
before the user's startup files run. Those are exactly what part terminal-tabs promises in R-1TMAS (closing a tab kills
its shell and its processes), R-1S92G (a tab's containment starts before its startup files run) and R-YSYHS (a session's
terminal never sets TMUX). The launch CONTRACT itself carries tab rules (R-KEMQY, R-VAG3E, R-KG8T1).
`.agents/spec-compliance-review.md`, "Checks beyond the verdicts" (Manifest honesty): `implements` means the module can
change whether the part's promises hold, and an under-declared implements must be reported even when the change
complies. `python3 -B scripts/spec-for check --warnings crates/farhelm-supervisor/src/launch` warns:
"crates/farhelm-supervisor/src/launch.rs (owned by crates/farhelm-supervisor/src/launch) cites rules of part
terminal-tabs, which crates/farhelm-supervisor/src/launch does not implement". The same check warns that launch.rs cites
checkouts-trash (R-W0T59), but there the comment explains the identity check is deliberately not R-W0T59's; that one
looks like a citation, not an implementation, and is weaker. Fix: add "terminal-tabs" to launch's implements, or record
why not.

Reviewer's suggested bucket: other (manifest/routing honesty; no direct user impact).

Confidence: confirmed (manifest text and spec-for warning observed; code read).

proposed_drop: none

possible_cover: none

### hosts CONTRACT `depends` omits crates/farhelm-common although hosts code re-exports two of its constants

Reviewer record `m10/f2` (finding); location: crates/farhelm-supervisor/src/hosts/CONTRACT.md:3;
crates/farhelm-supervisor/src/hosts/dir.rs:19; crates/farhelm-supervisor/src/hosts/stop.rs:91.

Reviewer's TLDR: A developer changing how terminal hosts find their socket directory or how long stop-terminal-hosts
waits is routed by scripts/spec-for to the hosts spec and its declared dependencies, but not to farhelm-common's
contract, which is where those two values now live and where the helm reads them too. The helm-side uninstall/stop path
and the supervisor could then drift apart without the routing ever showing the shared owner.

crates/farhelm-supervisor/src/hosts/CONTRACT.md:3 depends = [farhelm-proto, proto/grid, supervisor/grid,
supervisor/procs, farhelm-terminal-emulator, terminal-host]. At the tip, crates/farhelm-supervisor/src/hosts/dir.rs:19
is `pub use farhelm_common::terminal_hosts::HOSTS_DIR_NAME;` and crates/farhelm-supervisor/src/hosts/stop.rs:91 is
`pub use farhelm_common::terminal_hosts::STOP_COMMAND_BUDGET as COMMAND_BUDGET;`. At db2a15b04 dir.rs defined
HOSTS_DIR_NAME locally (`pub const HOSTS_DIR_NAME: &str = "hosts";`), so the manifest was honest when written; f89868bc7
introduced the dependency. farhelm-common's CONTRACT summary lists 'terminal-host names' among what it owns.
.agents/spec-compliance-review.md, 'Manifest honesty', requires a module to declare 'the dependencies it uses';
scripts/spec-for routes the CONTRACT of each `depends` entry (listing step 4), so the omission removes farhelm-common's
contract from a hosts change's must-read set. The sibling store and launch manifests do list crates/farhelm-common.
Verify: grep farhelm_common crates/farhelm-supervisor/src/hosts. Fix: add "crates/farhelm-common" to the hosts depends
list. Not checked: whether the hosts code also uses farhelm-proto directly (no farhelm_proto path appears under hosts/
by grep, so that entry may be over-declared, which is harmless for routing).

Reviewer's suggested bucket: other (routing gap; the shared constants are simple and the hosts CONTRACT itself still
states the 0700 dir and budget rules).

Confidence: confirmed.

proposed_drop: none

possible_cover: none known; group m11 or p03 may see the same omission if they review f89868bc7's manifests

### hosts under-declares `implements`: it can break the session view's scrollback promise (R-KXZG3) without being routed to it

Reviewer record `m10/f3` (finding); location: crates/farhelm-supervisor/src/hosts/CONTRACT.md:4;
crates/farhelm-supervisor/src/hosts/terminal.rs:328-338; CONTRACT/session-view.md:86-87,370-374.

Reviewer's TLDR: The product promises that a session's terminal keeps, and a reconnecting viewer's replay covers, at
least the screen plus 10,000 lines of scrollback. The number that keeps that promise is a terminal-host setting in the
supervisor's hosts module. Someone lowering that setting, or changing what replay covers, is not shown the promise by
the spec routing, so the change can pass review while silently breaking it.

CONTRACT/session-view.md:86-87 (R-KXZG3): 'The host-side terminal retains, and replay covers, at least the current
screen plus 10,000 lines of scrollback.' crates/farhelm-supervisor/src/hosts/terminal.rs:328-338 defines
`DEFAULT_SCROLLBACK_LINES = 12_000` and its doc says 'R-KXZG3 promises that a terminal keeps, and a viewer's replay
covers, at least the screen plus 10,000 lines of scrollback; this keeps a margin above that floor'. Replay (snapshot
restore, delivered_end, journal cap) is also hosts' (its manifest summary).
crates/farhelm-supervisor/src/hosts/CONTRACT.md:4 implements = [terminal-core, terminal-tabs, session-status-row,
durability-and-upgrades, install-local, session-creation, process-cleanup, host-operation-waits]; no session-view. No
supervisor module implements session-view (grep '"session-view"' over crates/farhelm-supervisor finds none), and neither
hosts spec file cites R-KXZG3. `python3 -B scripts/spec-for check --warnings crates/farhelm-supervisor/src/hosts`
reports: 'crates/farhelm-supervisor/src/hosts/terminal.rs (owned by crates/farhelm-supervisor/src/hosts) cites rules of
part session-view, which crates/farhelm-supervisor/src/hosts does not implement' (a warning, so check passes).
.agents/spec-compliance-review.md, 'Manifest honesty': 'implements means the module can change whether the part's
promises hold' and 'An under-declared implements is invisible to every other check ... so report it even when the change
itself complies.' Fix: add "session-view" to the hosts implements list (or restate the floor as a hosts rule citing
R-KXZG3). Verify with the spec-for command above.

Reviewer's suggested bucket: other (routing gap on a user-visible but non-security promise; the code currently keeps a
margin above the floor).

Confidence: confirmed.

proposed_drop: none

possible_cover: none known; the warning is one of 381 that spec-for check prints, and may be in a known backlog outside
m10's scope

### store under-declares `implements`: its host-identity rules carry R-VDHBP but the part is not routed to store changes

Reviewer record `m10/f4` (finding); location: crates/farhelm-supervisor/src/store/CONTRACT.md:4,50,178-190;
crates/farhelm-supervisor/src/store.rs:2034,6341-6361; CONTRACT/hosts-connection.md:77-78.

Reviewer's TLDR: The product promises that a host's identity is made once by its supervisor and survives address
changes, and that only a wipe and reinstall makes a new one; the helm relies on this to recognize a host and warn when a
destination presents a different identity. The code that mints and stores that identity is the supervisor's store, and
the store's own spec has the durable-first-write rule for it. But the routing never shows the product promise to someone
changing the store, so a change to how or when the identity is minted or kept (for example, regenerating it on a schema
reset) can pass review without anyone checking R-VDHBP.

CONTRACT/hosts-connection.md:77-78 (R-VDHBP): 'A host's identity is generated by its supervisor at install time and
survives address changes; wiping and reinstalling makes a new identity without the old sessions.'
crates/farhelm-supervisor/src/store/CONTRACT.md:50 (R-EA7E2 summary: 'The host identity is generated once, at first run,
and committed with a temporary FULL sync') and :178-190 (detail, Why: 'losing that source identity after a helm recorded
it would leave an installation refusing to start'). store.rs:2034, 6341 and 6361 cite R-VDHBP for the mint and its
reinstall semantics. store/CONTRACT.md:4 implements lists eleven parts but not hosts-connection; within the supervisor
only service/CONTRACT.md declares it. `python3 -B scripts/spec-for check --warnings crates/farhelm-supervisor/src/store`
reports 'crates/farhelm-supervisor/src/store.rs (owned by crates/farhelm-supervisor/src/store) cites rules of part
hosts-connection, which crates/farhelm-supervisor/src/store does not implement'. Under
.agents/spec-compliance-review.md, 'Manifest honesty', a module that can change whether a part's promise holds must
implement it. Fix: add "hosts-connection" to the store implements list. Verify with the spec-for command above.

Reviewer's suggested bucket: other (routing gap; the store's own R-EA7E2 still guards the identity's durability, so the
most damaging change is already covered by a store rule).

Confidence: confirmed.

proposed_drop: none

possible_cover: none known; a group reviewing hosts-connection (p03 or p06) may see the same warning

### Capture's hook-injection rules sit in a module that owns none of the code they govern, so routing never shows them to a reviewer of that code.

Reviewer record `m11/f2` (finding); location: crates/farhelm-supervisor/src/service/capture/INTERNALS.md:130.

Reviewer's TLDR: The rules that keep Farhelm from silently dropping a user's own `--settings` for Claude, from
clobbering a user's Codex or Muse hook configuration, and from turning injected flags into prompt text after a bare `--`
(R-KRQ5X), plus the exact flag shapes and 60-second hook timeouts (R-YD5T9), the placeholder rule (R-T37C2) and the hook
switch grammar (R-QGPGP), are written only in the conversation-capture module's internals. The code they describe lives
in the lifecycle module (core.rs) and in the per-harness integrations (agent_kind). Someone changing that code, and the
spec-compliance review run on that change, is never pointed at these rules, so a regression such as dropping the user's
own Claude settings can land without any reviewer being asked to check it.

capture/INTERNALS.md lines 130-141 (summaries) and 607-680 (details) state R-ACMZQ, R-YD5T9, R-T37C2, R-KRQ5X and
R-QGPGP. The code: legacy_hook_injection at crates/farhelm-supervisor/src/service/core.rs:3245 (owned by the core
manifest, crates/farhelm-supervisor/src/service/core/CONTRACT.md front matter) delegates the per-kind decisions to
AgentIntegration::inject_hooks in agent_kind/<kind>.rs (owned by agent_kind), as its own doc comment says (the
--settings refusal is agent_kind/claude.rs:26-35; the timeouts are agent_kind/mod.rs:1503-1608 and muse.rs:56-57;
parse_agent_hooks is in agent_kind/mod.rs); {farhelm_args} expansion is in core.rs; most enforced_by tests of these
rules are in core.rs. The capture manifest owns only capture.rs, hook_report.rs, report_files.rs and report_watch.rs.
spec-for does not route by enforced_by. Observed by running the tool at the tip:
`python3 -B scripts/spec-for crates/farhelm-supervisor/src/service/core.rs` and
`... crates/farhelm-supervisor/src/agent_kind/claude.rs crates/farhelm-supervisor/src/agent_kind/codex.rs` list
capture/CONTRACT.md (as a dependency, summary only) and capture's HISTORY, never capture/INTERNALS.md; agent_kind's
INTERNALS/CONTRACT do not restate the --settings, Codex hook-table or bare `--` refusals or the 60-second timeouts
(grep). The five-step admission (R-BT97N) is similar: its steps run in core.rs report_conversation_for_kind and
store.rs, though core INTERNALS does carry the per-harness admission rules. Per `.agents/spec-compliance-review.md`,
"Checks beyond the verdicts" (Manifest honesty): a file must land in the module whose rules govern it. Fix: move these
injection rules to agent_kind's or core's INTERNALS (whichever owns the code), or have capture claim the injection code,
so routing reaches them.

Reviewer's suggested bucket: other (a routing and placement defect in the spec tree; no wrong behavior today). Could
argue high since R-KRQ5X protects user configuration from silent loss, but nothing is currently broken.

Confidence: confirmed (routing output observed by running spec-for; ownership from the manifests and source).

proposed_drop: none

possible_cover: none known

### The capture module under-declares `implements`: its report-file slots and drain order decide whether Codex's and Grok's reports survive a supervisor outage, but it declares neither harness part.

Reviewer record `m11/f3` (finding); location: crates/farhelm-supervisor/src/service/capture/CONTRACT.md:4.

Reviewer's TLDR: Farhelm promises that when the supervisor was down, Codex's start and stop reports are both applied on
its return, start first (harness-codex R-WVNE3), and Grok's tests pin that a Grok selection survives enrichments made
while no supervisor runs. Whether those hold is decided by the conversation-capture module's report slots and drain
order, but that module does not declare that it implements the Codex or Grok parts. A change to the drain is therefore
never routed to those promises, and a reordering that loses a Codex or Grok conversation record after an outage would
not be put in front of the reviewer.

crates/farhelm-supervisor/src/service/capture/CONTRACT.md:4 implements = [sessions-restart, agent-integration,
session-status-row, durability-and-upgrades, notifications-notices, harness-claude, session-creation]. Capture's own
R-NMAB1 (capture/CONTRACT.md:61 and detail at :125-136) names Codex and Grok: selection.json and enrichment.json,
"drained selection first", "Enrichment is refused without its selection", enforced by
report_files.rs::a_pass_applies_selection_before_enrichment_for_both_integrations. The capture manifest owns
crates/farhelm-supervisor/src/service/report_files.rs (move claim), whose Slot::TAKE_ORDER / DRAIN_ORDER
(report_files.rs:427-515) implement that order, and hook_report.rs (the slot layout). Dependent part rules:
CONTRACT/harness-codex.md:83 R-WVNE3 ("Codex selection and confirmation reports both survive a supervisor outage and are
applied in that order", enforced_by review only, so routing is its sole protection); CONTRACT/harness-grok.md:117-127
R-AZTQ6, whose enforced_by includes e2e
hook_identity.rs::grok_selection_survives_enrichments_made_while_no_supervisor_runs, which holds only if the drain
applies the selection before the enrichments (R-AZTQ6's own restart-survival sentence rests on the stored RFC3339
timestamp, which is store/agent_kind code, so the Grok dependency is narrower than Codex's). Per
`.agents/spec-compliance-review.md`, "Checks beyond the verdicts" (Manifest honesty), `implements` means the module can
change whether a part's promises hold, and an under-declared implements is reported even when the change complies. Core
declares harness-codex and harness-grok, but core does not own report_files.rs or hook_report.rs. Fix: add harness-codex
and harness-grok to capture's implements. The single-slot harnesses (Muse, Antigravity) declare no outage-ordering
promise in their parts (grep of CONTRACT/harness-muse.md, harness-omp.md, harness-antigravity.md, harness-goose.md for
outage/restart/report-file wording found none), so no addition is evidenced for them.

Reviewer's suggested bucket: other (manifest and routing honesty; no behavior is wrong at the tip).

Confidence: confirmed (manifest text, code and part rules read at the tip; routing behavior of implements per the review
file).

proposed_drop: none

possible_cover: none known

### The sweep module's manifest names service/teardown/ as the move destination of two files it owns.

Reviewer record `m12/f1` (finding); location: crates/farhelm-supervisor/src/service/sweep/CONTRACT.md:16.

Reviewer's TLDR: A reader (or the agent doing the planned file moves) is told to move Delete's host teardown code into a
`service/teardown/` directory, but the module that owns and specifies that code is `service/sweep`. Following the
manifest would put the files in a directory no spec module claims, so their rules would stop routing to whoever changes
them.

crates/farhelm-supervisor/src/service/sweep/CONTRACT.md:16-29 at the tip has two `tag = "move"` claims:
`crates/farhelm-supervisor/src/service/session_hosts.rs` with reason "(from teardown) a session's hosts as Delete sees
them; to service/teardown/" and `crates/farhelm-supervisor/src/service/teardown.rs` with reason "(from teardown)
whole-session teardown; to service/teardown/mod.rs". The claiming module is
`crates/farhelm-supervisor/src/service/sweep` (the CONTRACT itself lives there); there is no
`crates/farhelm-supervisor/src/service/teardown` directory or spec module (`ls` at the tip: no such directory;
`spec-lore/crates/farhelm-supervisor/src/service/` has capture, core, status, sweep only).
`.agents/spec-compliance-review.md`, "Checks beyond the verdicts" (Manifest honesty), says a file a change moves into
its claiming module's directory retires that move claim, i.e. a move claim's destination is the claiming module's
directory. The "(from teardown)" prefix reads like a leftover of a planned separate teardown module that was merged into
sweep (the allowance reasons also say "splitting teardown from the sweep is a module redesign"). Fix: change both
reasons to name `service/sweep/` (e.g. `to service/sweep/session_hosts.rs`, `to service/sweep/teardown.rs`), or drop the
destination.

Reviewer's suggested bucket: other (manifest/documentation accuracy; no security or data consequence).

Confidence: confirmed (text and directory layout read at the tip).

proposed_drop: none

possible_cover: none

### The status module under-declares its dependencies, so changes to how a session's status is read do not route the launch and sweep contracts they rely on.

Reviewer record `m12/f9` (finding); location: crates/farhelm-supervisor/src/service/status/CONTRACT.md:3.

Reviewer's TLDR: An agent changing how Farhelm decides that a session's launch failed, what failure excerpt it shows, or
whether interrupted checkout preparation is reported, is not told to read the launch module's contract, which defines
the files and states that code reads. A change can then misread a launch sentinel or preparation record without any
routed rule pointing at the mismatch. The same holds for the sweep module's retired-container rules, which the ticker
consults.

crates/farhelm-supervisor/src/service/status/CONTRACT.md:3 declares depends = [agent_kind, hosts, service/capture,
store]. Production code in the module's files uses more. (1) The launch module, whose CONTRACT claims
crates/farhelm-supervisor/src/launch.rs and crates/farhelm-supervisor/src/service/launch_artifacts.rs
(crates/farhelm-supervisor/src/launch/CONTRACT.md:6-14). crates/farhelm-supervisor/src/service/status.rs:64-67 imports
append_launch_excerpt, read_launch_sentinel, sentinel_could_still_apply, stopped_before_start and wrapper_failure_detail
from launch_artifacts. status.rs:523-525 (interrupted_preparation_detail) reads crate::launch::preparation_state_path,
read_preparation_state and PreparationState. crates/farhelm-supervisor/src/service/ticker.rs:152 imports
launch_artifacts::cleanup_error_once and :1195 builds launch_artifacts::LaunchError. These are the code behind status
rules R-J2H06, R-NB4RF and R-HD3P3 (the never-started excerpt). (2) The sweep module, which claims
crates/farhelm-supervisor/src/container.rs (sweep CONTRACT.md front matter): ticker.rs:1838 calls
crate::container::is_retired in production. All other crate::launch uses in ticker.rs are inside its tests module (from
:1866). `.agents/spec-compliance-review.md`, 'Manifest honesty', requires the manifest to declare 'the dependencies it
uses'. Fix: add "crates/farhelm-supervisor/src/launch" and "crates/farhelm-supervisor/src/service/sweep" to the status
manifest's depends (or move the retired check behind a module the manifest already names).

Reviewer's suggested bucket: other (routing completeness; no direct user-visible effect).

Confidence: confirmed (imports and claims read at the tip).

proposed_drop: none

possible_cover: none

### The host-handover module under-declares its dependencies, so changes to restart, reclaim and old-terminal handling do not route the contracts that code relies on.

Reviewer record `m12/f10` (finding); location: crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md:3.

Reviewer's TLDR: An agent changing how a restarted supervisor takes its terminals back, how the startup reclaim decides
which hosts are orphans, or how the old tmux terminals are ended, is not told to read the contracts of the code that
work calls. That code reads and removes launch records and launch files, sweeps leftover processes and records the
user's 'old terminal ended' notice. A change can then break, for example, the launch-record format or the sweep's
consent rules without the routed reading showing the rule it breaks. The reclaim and the old-terminal ending both end
processes, so the missing routing is to rules about process loss.

crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md:3 declares depends = [hosts, procs, store]. The
module owns host_handover.rs, host_reclaim.rs and old_terminals.rs (:7-17). Their production imports at the tip are as
follows. (1) The launch module: crates/farhelm-supervisor/src/service/core/host_handover.rs:249 uses
crate::launch::LaunchArtifacts, and crates/farhelm-supervisor/src/service/core/host_reclaim.rs:169 uses
crate::launch::LaunchFileOf. (2) The host_launch module, which owns host_launch.rs and host_tabs.rs (host_launch
CONTRACT.md:7-17): host_handover.rs:242 imports read_launch_record and remove_ended_socket_file, and
host_reclaim.rs:163-164 imports AtRecordedSocket, LaunchHostRecord, read_launch_record and host_tabs_of. Those are the
launch-record rules the reclaim (R-ZS4XF, R-3PDFZ) and the reload (R-NCAFY) depend on. (3) The sweep module:
crates/farhelm-supervisor/src/service/core/old_terminals.rs:86 imports sweep::reap_process_tree_with_podman_deadline,
the sweep behind R-VCHS6 and R-78MJ0's startup Podman deadline. (4) The status module, which claims notifications.rs:
old_terminals.rs:85 imports NotificationKind and OLD_TERMINAL_ENDED_TEXT. The routing tool allows these dependencies:
scripts/spec-for visibility_error (:3070-3089) permits siblings and modules whose parent is an ancestor, and it has no
rule against cycles (host_launch already depends on host_handover). `.agents/spec-compliance-review.md`, 'Manifest
honesty', requires 'the dependencies it uses'. Fix: add crates/farhelm-supervisor/src/launch,
crates/farhelm-supervisor/src/service/core/host_launch, crates/farhelm-supervisor/src/service/sweep and
crates/farhelm-supervisor/src/service/status to host_handover's depends.

Reviewer's suggested bucket: other (routing completeness). It is not highest, because the behavior is correct today; the
risk is to future changes, and a manifest gap is not itself a mistake a reader makes about behavior.

Confidence: confirmed (imports and claims read at the tip).

proposed_drop: none

possible_cover: none

### The sweep module under-declares the modules its Delete teardown calls into.

Reviewer record `m12/f12` (finding); location: crates/farhelm-supervisor/src/service/sweep/CONTRACT.md:3.

Reviewer's TLDR: An agent changing Delete's teardown is not routed to the conversation-capture contract, although Delete
removes the session's waiting conversation reports. They are also not routed to the supervisor core contract whose
launch-record and tab-cell code Delete reads. A change could remove reports another rule still expects, or misread
launch records, without the routed reading showing the rule.

crates/farhelm-supervisor/src/service/sweep/CONTRACT.md:3 declares depends = [checkouts, hosts, launch, procs, store].
Production uses at the tip, all before each file's tests module (teardown.rs tests at :1303, session_hosts.rs at :859,
sweep.rs at :2221): (1) service/core, a sibling module: crates/farhelm-supervisor/src/service/session_hosts.rs:127
imports AtRecordedSocket, HostTab, Supervisor and read_launch_record.
crates/farhelm-supervisor/src/service/teardown.rs:61 and :119 use SessionEntry, Supervisor and DeleteInProgress, and
:360 uses host_tabs_of. crates/farhelm-supervisor/src/service/sweep.rs:20 and :2168 use SessionEntry, Supervisor and
require_active_launch. (2) service/capture, which claims crates/farhelm-supervisor/src/hook_report.rs (spec-for routing
at the tip): teardown.rs:1031-1039 removes the session's hook-report directory during Delete ('Reports its hooks dropped
and no pass applied yet go too'). Capture's rules govern whether those reports survive (see m11/f3, a related capture
finding by another group; this record does not restate it). Visibility: service/core and service/capture are siblings of
service/sweep, so scripts/spec-for visibility_error (:3070-3089) allows both. service/core/host_launch, where
read_launch_record and host_tabs_of are defined, is not reachable, because service/core exports nothing
(crates/farhelm-supervisor/src/service/core/CONTRACT.md has no `exports`). Depending on service/core is therefore the
most the manifest can say unless core exports host_launch. The attachments code teardown.rs uses (:671, :894, :1006,
crate::attachments) belongs to the service module, an ancestor whose CONTRACT and INTERNALS are routed anyway, so it is
not an omission. Fix: add crates/farhelm-supervisor/src/service/core and crates/farhelm-supervisor/src/service/capture
to sweep's depends, and consider having service/core export host_launch so that the launch-record rules Delete relies on
can be routed.

Reviewer's suggested bucket: other (routing completeness).

Confidence: confirmed (imports, claims and the visibility rule read at the tip).

proposed_drop: none

possible_cover: none

### The helm client's CONTRACT does not declare its dependency on `crates/farhelm-proto/src/launch`

Reviewer record `m13/f2` (finding); location: crates/farhelm-helm-client/CONTRACT.md:3.

Reviewer's TLDR: No user-visible effect today. A future change to how launch templates or custom agents are described
would not route to the reviewers of the desktop app's helm connection, even though that connection decodes those
descriptions from the helm's pushed state; a strict-decoding change there could break the desktop app's view of
templates without the routing flagging it.

- crates/farhelm-helm-client/CONTRACT.md front matter:
  `depends = ["crates/farhelm-proto","crates/farhelm-proto/src/grid","crates/farhelm-proto/src/gui_api"]`. No
  `crates/farhelm-proto/src/launch`.
- crates/farhelm-helm-client/src/collections.rs:30-31 import `farhelm_proto::custom_agents::CustomAgent` and
  `farhelm_proto::launcher::LaunchTemplate`, both files claimed by `crates/farhelm-proto/src/launch` ([[owns]] in
  crates/farhelm-proto/src/launch/CONTRACT.md). Both types decode strictly (`deny_unknown_fields`:
  crates/farhelm-proto/src/custom_agents.rs:14, crates/farhelm-proto/src/launcher.rs:262/304/542), so the helm client's
  pushed-state decode is directly exposed to launch-vocabulary changes.
- Routing effect: `spec-for` lists "depends on changed" modules from declared `depends`; when the launch CONTRACT
  changes, helm-client is not listed (the routing for this group listed only crates/gui/farhelm-gui/src/harness as a
  dependent of the launch module, while a dozen other modules declare that dependency explicitly). Collections.rs also
  uses `farhelm_proto::recipes` (crates/farhelm-proto CONTRACT, already declared).
- Fix: add `crates/farhelm-proto/src/launch` to helm-client's `depends`.
- Verify: grep `farhelm_proto::` in crates/farhelm-helm-client/src and compare with the manifest.

Reviewer's suggested bucket: other (manifest honesty; routing only).

Confidence: confirmed.

proposed_drop: none

possible_cover: none known

### Under-declared `implements` for the container and sandbox session parts

Reviewer record `p04/f3` (finding, narrowed); location: crates/farhelm-helm/src/manager/CONTRACT.md:5;
crates/gui/farhelm-gui/src/hosts/CONTRACT.md:5; crates/farhelm-supervisor/src/service/CONTRACT.md:6;
crates/farhelm-helm/src/store/CONTRACT.md; crates/farhelm-helm/src/provisioning/CONTRACT.md:5.

Title: Under-declared `implements` for the container and sandbox session parts

Reviewed commit: 0707b8918569d7e6cbfe7be26310413179fc1784 (the parts were added in
544980ebaa79180e4a6c77bb353d90b0b5d26cae and 2980a141ec6ecc256702cce7f427c4ba4360a675 with these enforced_by citations;
the module manifests were not extended to match)

TLDR: The spec tree's routing decides which product promises a reviewer or agent must read before changing a file. For
several modules that actually carry out container and sandbox-session behavior, the routing does not list those product
parts, so a change to, say, the automatic restart of a stopped container, the Delete container question, or the
sealed-sandbox refusals would not bring up the promises it can break.

Details (module -> part rules its own code/tests enforce, per the parts' enforced_by lines at tip, all checked to
resolve to that module with `scripts/spec-for <path>`):

- crates/farhelm-helm/src/manager (implements lacks environments-containers): R-3B3G0's one automatic start of a Stopped
  container is driven from manager.rs (~line 4748, spawning environment::lifecycle::change_with_manager once per
  `stopped.attempted`), pinned by
  manager.rs::stopped_autostart_is_owned_once_and_retains_failure_across_unanswered_reads and
  stopped_container_waits_for_its_place_connection_before_starting.
- crates/gui/farhelm-gui/src/hosts (lacks environments-containers, environments-sandbox-sessions): R-0RC7R and R-G5AX6
  and R-HH78C (hosts/environment_tests.rs), R-9953G and R-0AT2H (hosts/environment_tests.rs, hosts/menu/tests.rs).
- crates/farhelm-supervisor/src/service (lacks environments-sandbox-sessions): R-NE49M, R-GF2WF, R-TQ7SN, R-NZZMZ,
  R-3XMAB, R-DVKFK are pinned by service/handlers.rs tests; handlers.rs (~line 605) carries the seal in listings.
- crates/farhelm-helm/src/store (lacks environments-sandbox-sessions): R-QNERE, R-708AY, R-TDR5H (store.rs tests, schema
  89 seal memory).
- crates/farhelm-helm/src/provisioning (lacks environments-containers): R-778KG, R-RQ73C, R-0Z07M
  (provisioning/session_launch_failure_tests.rs).

`.agents/spec-compliance-review.md`, "Checks beyond the verdicts" (Manifest honesty), says `implements` means the module
can change whether the part's promises hold and asks reviewers to report under-declaration because it is invisible to
other checks. How to verify: compare each module's `implements` with
`grep -n 'enforced_by' -A4 CONTRACT/environments-*.md` and `scripts/spec-for <test path>`. Fix: add the missing part
names to those manifests (or move the misplaced tests and record why the module cannot affect the promise). Checked
against code for manager.rs and handlers.rs. The GUI row is inferred from test files named in enforced_by.

Suggested bucket: other (routing and documentation; no direct user-visible consequence).

Confidence: confirmed for manager and supervisor service. Likely for the GUI hosts module (premise: the cited GUI tests
exercise that module's own rendering, which their paths and names indicate).

proposed_drop: none

possible_cover: none

### The supervisor's status module may not declare the OpenCode and shells harness parts.

Reviewer record `p05/f1` (finding, narrowed); location: crates/farhelm-supervisor/src/service/status/CONTRACT.md.

What remains of this record after agent_kind's manifest gained `harness-opencode`: the reviewer also asked whether
crates/farhelm-supervisor/src/service/status, which implements harness-omp for its status logic, should also name
harness-opencode and harness-shells. OpenCode's part (CONTRACT/harness-opencode.md R-ZMSBZ) promises "generic activity
status with no hooks, conversation capture or resume, or waiting-state recognition"; whether the status module can
change whether that holds was not checked. Fix: add those parts to service/status's implements, or record why not.

Reviewer's suggested bucket: other (manifest/routing defect, no runtime consequence).

Confidence: unverified for the remainder (the reviewer raised it as a question, not a confirmed gap).

proposed_drop: none

possible_cover: none

### Several supervisor modules under-declare the harness parts they implement.

Reviewer record `p05/f2` (finding); location: crates/farhelm-supervisor/src/procs/CONTRACT.md:4.

Reviewer's TLDR: Changes to how Farhelm decides which process may report a custom agent's or Antigravity's conversation,
which Codex, Grok, OMP or Muse captures may be resumed, or how the Claude trust entry Farhelm added is recorded and
removed at archive, would not be routed to those agents' product parts for review. A regression such as leaving Claude
trust behind after archive, or failing a Delete because trust removal failed (CONTRACT/harness-claude.md R-TG45F,
R-MMSDP), could pass spec review without anyone reading the rule.

(1) crates/farhelm-supervisor/src/procs/CONTRACT.md:4 implements process-cleanup, sessions-restart, harness-claude,
-muse, -grok, -omp, -codex. But procs/positional.rs:8-28 carries a PositionalReporter::Custom corridor with its own
invocation and trampoline shapes (is_custom_trampoline, positional.rs:35, tied by comment to the public custom-agent
contract changelog), which CONTRACT/harness-custom.md R-8FZZA relies on; harness-custom is not declared. Antigravity
reports through the same BuiltIn positional corridor as Claude and Muse (crates/farhelm/src/hook/CONTRACT.md R-2XD34),
yet harness-antigravity is not declared. (2) crates/farhelm-supervisor/src/service/capture/CONTRACT.md:4 implements only
harness-claude among harness parts, while its own summary states per-harness offer-gate rules: R-X4A5H (Codex, Grok and
OMP need ownership version 1; Claude, Muse, Antigravity and custom agents need positional pin checks), R-ZFRHN, R-NMAB1,
R-MJPB2. These decide whether CONTRACT/harness-omp.md R-C75GB/R-NE68J/R-EYYXD, harness-codex.md R-E5EFM/R-WVNE3 and
harness-grok.md R-BJG3D hold. (3) crates/farhelm-supervisor/src/launch/CONTRACT.md implements harness-goose, -pi, -omp
but not harness-claude, although crates/farhelm-supervisor/src/launch.rs holds the Claude trust record
(ClaudeTrustRecord at launch.rs:1608, recorded at :2040-2047, remove_preparation_trust_sync) and the tests
harness-claude.md cites for R-83Q6H, R-H5FQP, R-B1YP7, R-AMEWY, R-MMSDP and R-GBBY9 (launch.rs:4665
claude_trust_launch_is_opt_in_and_best_effort_after_ready, etc.), and its own R-ZVWEX injects Claude recipe credentials.
(4) crates/farhelm-supervisor/src/service/sweep/CONTRACT.md (which claims service/teardown.rs) implements no harness
part, yet teardown.rs:641-986 decides when Claude trust is removed at archive or missing-retirement and that a refused
archive keeps it (R-TG45F's tests are teardown.rs::claude_trust_survives_a_refused_archive and
claude_trust_cleanup_is_off_reply_path_and_fences_reuse). .agents/spec-compliance-review.md, "Manifest honesty":
implements means the module can change whether the part's promises hold, and an under-declared implements is invisible
to every other check. Fix: add harness-custom and harness-antigravity to procs; harness-codex, -grok, -omp, -muse,
-antigravity and -custom to capture; harness-claude to supervisor launch and to sweep.

Reviewer's suggested bucket: other (routing/manifest defect; no runtime effect).

Confidence: confirmed for the manifest text and the code/summary references.

proposed_drop: none

possible_cover: the m-sup group may record the same manifest gaps; f1's remainder is the same kind of defect for
service/status.

### The helm provisioning module's manifest does not claim host-operation-waits, though its code and tests carry two of that part's rules.

Reviewer record `p06/f4` (finding); location: crates/farhelm-helm/src/provisioning/CONTRACT.md:5.

Reviewer's TLDR: spec-for routes a change by the parts a module implements. So a change to provisioning's run admission,
host locks or removal path does not bring in host-operation-waits as must-read, although that part constrains exactly
those paths. The cross-host wait in f3 is the kind of regression that routing would miss.

crates/farhelm-helm/src/provisioning/CONTRACT.md:5 implements hosts-provisioning, hosts-supported-setup,
hosts-connection, durability-and-upgrades, environments-*, destructive-consent, security, tensorlake-hosts, hosts-ui and
environments-credentials, but not host-operation-waits. Every enforced_by test of R-AHFM9
(CONTRACT/host-operation-waits.md:106-110) is provisioning's:
provisioning/tests/automatic_sign_in.rs::waiting_for_setup_sign_in_does_not_stall_other_hosts_and_ready_runs_update. Two
of R-09A25's three (lines 112-116) are too: provisioning.rs::removal_refuses_during_a_run_and_purges_after_it and
provisioning/session_launch_failure_tests.rs::a_container_host_removal_answers_at_the_reply_bound_and_finishes_after.
The behaviour lives in provisioning as well: the per-host provision lock, run_slots and plan_slots in
provisioning/service.rs, and removal's refuse-while-running. Eleven other module CONTRACTs list host-operation-waits,
including helm tensorlake, manager, sessions and session_list. How to verify: compare the manifest with the enforced_by
lines above. Fix: add host-operation-waits to provisioning's implements, then run spec-for check.

Reviewer's suggested bucket: other.

Confidence: confirmed (manifest text against enforced_by paths). Whether spec-for check flags this omission was not run;
the brief allows only read-only work.

proposed_drop: none.

possible_cover: none known.

### Under-declared implements: changes to the keymap or the pill slot do not route the templates-quick-launch part.

Reviewer record `p07/f2` (finding); location: crates/gui/farhelm-gui/src/focus/CONTRACT.md:4;
crates/gui/farhelm-gui/src/layers/CONTRACT.md:5.

Reviewer's TLDR: The spec routing tool decides which product promises a reviewer must check from each module's declared
'implements' list. The module that owns the app's keyboard shortcuts, and the module that draws the quick-launch
sequence pill, do not list the quick-launch part, so a change that rebinds Cmd+P, Cmd+J, Cmd+X or the number keys, or
changes how the pill takes input, would not prompt anyone to re-check the quick-launch promises.

crates/gui/farhelm-gui/src/focus/CONTRACT.md:4 implements =
["keyboard-focus","desktop-chrome-and-ui","terminal-core","terminal-tabs","attachments"]. The focus module owns
crates/gui/farhelm-gui/src/actions.rs and actions_tests.rs ([[owns]] claims at lines 6-14). actions.rs defines
QUICK_LAUNCH_MAC = "cmd-p" / QUICK_LAUNCH_LINUX = "ctrl-shift-p" (lines 292-293), TEMPLATE_LIST_MAC/LINUX (244-245),
SEQUENCE_PREFIX_MAC/LINUX (280-281), the key bindings (520, 528) and the repeat-ignoring action list (807, 815); these
decide R-QAPWR, R-SNQ66, R-Q0EMW, R-DBRVK, R-1SFYJ, R-NJ651, R-22S0V, R-2F5EB and R-4TAWW in
CONTRACT/templates-quick-launch.md, whose enforced_by cites five tests in crates/gui/farhelm-gui/src/actions_tests.rs
(the_launch_chords_run_once_per_press_from_a_terminal, a_held_number_key_acts_once_and_held_terminal_chords_repeat,
every_physical_shortcut_runs_from_a_focused_terminal_and_never_reaches_it,
the_position_decides_whatever_the_layout_prints, keypad_digits_and_extra_modifiers_do_not_match).
crates/gui/farhelm-gui/src/layers/CONTRACT.md:5 lists launcher-flow (for the launch pill) but not
templates-quick-launch, while its R-00MG6, R-FQ0R9, R-TP5EW, R-JF74J and R-8WQ97 decide where the sequence pill sits and
that it 'takes no focus or pointer input' (R-CST41). Observed by running the routing tool:
`python3 -B scripts/spec-for crates/gui/farhelm-gui/src/actions.rs` routes only to crates/gui/farhelm-gui/src/focus and
lists no templates or launcher part. .agents/spec-compliance-review.md 'Manifest honesty': implements means the module
can change whether the part's promises hold, and an under-declared implements 'is invisible to every other check and
quietly lightens the module's obligations'. Fix: add "templates-quick-launch" to both modules' implements.

Reviewer's suggested bucket: other (routing/manifest; no direct user impact).

Confidence: confirmed.

proposed_drop: none

possible_cover: none

### The helm's UI-channel module delivers the session view's 'deleted elsewhere' inference but does not declare that it implements the session-view part.

Reviewer record `p08/f4` (finding); location: crates/farhelm-helm/src/ui_channel/CONTRACT.md:4.

Reviewer's TLDR: For spec readers and the routing tool, not users: a change to how the helm's UI channel carries the
open session outside a filter (or marks it cut) would not route the session-view part's rules, so a reviewer of such a
change is never shown the promise that a filtered list does not make the open session vanish, nor the 'deleted
elsewhere' inference that depends on it.

CONTRACT/session-view.md R-269TH (detail: 'The client's list query names it, and once the helm has answered that query
it keeps the open session in every reply while the session exists and its host's list reaches it, and marks the reply
when that host's list was cut before reaching it'), R-G9MQX, R-ZA9CQ (the 500-session cap gap) and R-K4AJW ('The helm
pushes preferences together with the session changes that prompt a pick') are all delivered by the helm's UI channel:
crates/farhelm-helm/src/ui_channel/CONTRACT.md R-4J40Y (selected_outside_query), R-GR6H6, R-CTQCG (selected_cut,
500-session cap), R-6XCCZ and R-TBQ1Z. R-269TH's and R-G9MQX's enforced_by tests live in
crates/farhelm-helm/src/ui_channel_tests.rs, which the ui_channel manifest owns ([[owns]] path =
crates/farhelm-helm/src/ui_channel_tests.rs). Yet the manifest's implements is
["helm-connection","session-list","session-identity","terminal-core"], without session-view;
`scripts/spec-for CONTRACT/session-view.md` accordingly does not list the ui_channel module among session-view's
implementers (verified: the routing output for the four parts lists ui_channel only as 'implements changed part
session-list'). .agents/spec-compliance-review.md, 'Manifest honesty': 'implements means the module can change whether
the part's promises hold ... An under-declared implements is invisible to every other check'. Fix: add "session-view" to
the ui_channel manifest's implements.

Reviewer's suggested bucket: other (routing/manifest defect; the behaviour it guards only affects which session the pane
selects, no security or data consequence).

Confidence: confirmed (manifest and rule text).

proposed_drop: none.

possible_cover: none.

### The module that owns the status sounds does not declare that it implements the session-status-row part, whose mute and blocked-mark rules govern those sounds.

Reviewer record `p08/f5` (finding); location: crates/gui/farhelm-gui/src/layers/CONTRACT.md:5.

Reviewer's TLDR: For spec readers and the routing tool, not users: a change to the status sounds (what mute silences,
whether a blocked session rings the waiting sound) is not routed to the session-status-row part, so its reviewer is
never shown R-A6A1B ('Mute suppresses the turn-finished sound only; waiting and approval sounds and the waiting ntfy
alert follow their ordinary rules') or R-ZXCRA's 'the waiting sound under Sounds -> Waiting and the open-session quiet
rule'. A change could make mute silence the waiting sound for a blocked agent without the review seeing the promise it
breaks.

R-A6A1B's only enforcement is
test:crates/gui/farhelm-gui/src/sounds/rules.rs::mute_consumes_the_turn_finished_sound_only and R-ZXCRA cites
test:crates/gui/farhelm-gui/src/sounds/owner/tests.rs::a_session_becoming_blocked_rings_the_waiting_sound. Those files
(sounds.rs, sounds/owner.rs, sounds/owner/tests.rs, sounds/rules.rs, sounds/synth.rs) are claimed by
crates/gui/farhelm-gui/src/layers/CONTRACT.md ([[owns]] entries at lines ~42-62). That manifest's implements (line 5) is
["keyboard-focus","desktop-chrome-and-ui","agent-cli-approvals","terminal-links","notifications-alerts","notifications-notices","hosts-ui","helm-connection","launcher-flow"],
without session-status-row, and the routing output for CONTRACT/session-status-row.md does not list the layers module.
(crates/gui/farhelm-gui/src/session_list/CONTRACT.md does implement session-status-row and mentions the status it hands
the sounds' owner, but the rules that decide what plays are in the layers-owned files.)
.agents/spec-compliance-review.md 'Manifest honesty' asks that implements cover every part a module can change. Fix: add
"session-status-row" to the layers manifest's implements (or move R-A6A1B to notifications-alerts and cite it from the
row part).

Reviewer's suggested bucket: other (routing/manifest defect; the sounds are not a security or data surface).

Confidence: confirmed (manifest and rule text).

proposed_drop: none.

possible_cover: none.

### Triage notes

m12/f11's reviewer saw a case for highest (credential routing); m07/f3's likewise noted the credential promise. Recorded
as other because the consequence is a future regression that routing might miss, not a shown route. p05/f3's reviewer
first suggested high and then other; the independent drop check agreed it is outside highest and that other is
justified.

## Additions from the trailing review through c077ca07

Reviewed commit for this section: c077ca07355ee7dc386d6da49e49b9c09bb02aa8

In the trailing review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), six modules introduced or updated for directly integrated agents still omit
`direct-agents` from `implements`.

- Supervisor: `crates/farhelm-supervisor/src/launch/CONTRACT.md`,
  `crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`, and
  `crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md` omit `direct-agents` from `implements`
  (`g15/f8`; the summary-vs-detail part of `g15/f8` is tracked separately in
  `trailing-direct-agent-spec-summary-mismatches.md`).
- Desktop GUI: `crates/gui/farhelm-gui/src/focus/CONTRACT.md`, `crates/gui/farhelm-gui/src/desktop/CONTRACT.md`, and
  `crates/gui/farhelm-gui/src/store/CONTRACT.md` omit `direct-agents` from `implements` (`g22/l2`, `g23/f5`).

Two additional findings from the same run (`g05/f3` on `SHARED/agent-credentials.md` omitting `host_launch`, and
`g19/f3` on `farhelm-grid-model/CONTRACT.md` omitting `open-url-and-tunnels`) were already fully covered by `m12/f11`
and `m01/f4` above and were dropped after independent drop check `DR-09` and `DR-10` agreed.

### Spec-edit soundness and manifest honesty: direct-agents omitted from implements in three module manifests, and R-HQJ57/R-E956A summaries disagree with edited details

Reviewer record `g15/f8` (finding); location:
crates/farhelm-supervisor/src/launch/CONTRACT.md:4,crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md:4,crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md:4,crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md:46-48,77-78,242-243,353-355
(commit e527fe255).

**Reviewed commit**: e527fe25521065371268a7bc79ed0d141f73fc15 **Suggested bucket**: other **Confidence**: confirmed
**TLDR**: Three supervisor module manifests do not declare `direct-agents` in `implements` even though this commit gives
them direct-agent obligations, and two edited rules in `host_launch/INTERNALS.md` add direct-agent reversals in their
detail sections without updating their summary lines. **Details**: Per `.agents/spec-compliance-review.md`, "Checks
beyond the verdicts" (Manifest honesty and Spec edits):

1. **Under-declared `implements`**:
   - `crates/farhelm-supervisor/src/launch/CONTRACT.md:4` adds `R-HRGEV` (the direct-agent protocol pre-step parking
     stdout/stdin on FDs 40/41) and edits `R-ZBF29`, `R-74159`, `R-SQYV8` for directly integrated agents, directly
     affecting whether `CONTRACT/direct-agents.md` promises (`R-GB343`, `R-RRTQ6`) hold, yet `implements` does not list
     `"direct-agents"`.
   - `crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md:4` adds
     `crates/farhelm-supervisor/src/direct_agent` to `depends` and edits `R-M8Q1Y`, `R-SCDAF`, `R-C1KZ2`, `R-RDTSP`,
     `R-HHQBD`, `R-VYRDE`, `R-817Q5`, `R-KTME5`, `R-J75PP` for directly integrated agents, yet `implements` does not
     list `"direct-agents"`.
   - `crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md:4` adds
     `crates/farhelm-supervisor/src/direct_agent` to `depends` and edits `R-ZS4XF`, `R-3PDFZ`, `R-QGMNC`, `R-S9BVK` for
     agent hosts, yet `implements` does not list `"direct-agents"`. (By contrast, `hosts/CONTRACT.md:4` and
     `service/core/CONTRACT.md:4` properly added `"direct-agents"`.)
2. **Summary-vs-detail reversals in `crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md`**:
   - `R-HQJ57`: Summary (lines 77-78) states "The next start converges from both generations' launch records; only when
     the row's own generation has nothing does it take the newest earlier recorded host, passing over only hosts found
     gone (rules in detail)." The edited detail (lines 353-355) completely reverses this for `agent_host` rows: "An
     `agent_host` row gets no such convergence: a launching row with no address starts no runtime..." (see also `f3` for
     the substantive bug).
   - `R-E956A`: Summary (lines 46-48) states "After the stop and before the generation claim, Restart reads the old
     host's history once its runtime caught up and processed the exit...", whereas the edited detail (lines 242-243)
     reverses the timing for direct agents: "A directly integrated agent's Restart instead copies its runtime's
     transcript before the stop and waits for nothing (R-KTME5)."

Fix: Add `"direct-agents"` to `implements` in those three manifests, and update `R-HQJ57` (if kept, though see `f3`) and
`R-E956A` summary lines to name the direct-agent exception. **possible_cover**: none **proposed_drop**: none

### Manifest honesty: focus/CONTRACT.md (and desktop/CONTRACT.md) omit direct-agents from implements

Reviewer record `g22/l2` (finding); location: crates/gui/farhelm-gui/src/focus/CONTRACT.md:4 (commit 25e286d63).

**Reviewed commit**: 25e286d63a03e492e3a73b84ca6c84f641a47c22 **Suggested bucket**: other **Confidence**: confirmed
**TLDR**: Future edits to `focus.rs`, `actions.rs`, or `desktop/*` will not route `CONTRACT/direct-agents.md` via
`scripts/spec-for`, quietly omitting direct-agent product promises from spec-compliance review. **Details**:

- Per `.agents/spec-compliance-review.md`, "Checks beyond the verdicts" (Manifest honesty): "Check that every module
  whose code the change touches declares the product parts it can affect (`implements` means the module can change
  whether the part's promises hold, not merely that it touches related data)... An under-declared `implements` is
  invisible to every other check and quietly lightens the module's obligations, so report it even when the change itself
  complies."
- `crates/gui/farhelm-gui/src/focus/CONTRACT.md:4` declares
  `implements = ["keyboard-focus","desktop-chrome-and-ui","terminal-core","terminal-tabs","attachments"]`, omitting
  `"direct-agents"`. Yet commit `25e286d63` adds `DIRECT_AGENT_CONTEXT` and `direct_agent_bindings` to `actions.rs`
  (`actions.rs:116, 574, 1092-1102`) and updates `focus/CONTRACT.md` (`R-C6Q1P`, `R-AMSNJ` citing `R-N40W8`, `R-VDCN9`,
  `R-TWPXK`) for directly integrated agents. `actions.rs` and `focus.rs` can directly break `CONTRACT/direct-agents.md`
  promises (`R-N40W8` single-key answers vs keymap bindings, `R-ATSYP` Escape / `Dismiss` routing, `R-Q52B9`
  physical-key text-size shortcuts). Notice `focus/CONTRACT.md` already declares `terminal-core`, `terminal-tabs`, and
  `attachments` for the same reason, and `farhelm-gui/CONTRACT.md`, `components/CONTRACT.md`, and `terminal/CONTRACT.md`
  all added `"direct-agents"` in this commit.
- Similarly, `crates/gui/farhelm-gui/src/desktop/CONTRACT.md:5` (which owns `desktop/menu.rs`, `shortcuts.rs`, and
  `welcome.rs`) omits `"direct-agents"`, even though `desktop/menu.rs` and `shortcuts.rs` were updated for direct-agent
  surfaces and `welcome.rs` (reviewed in g23) implements `R-X7A0R` ("The empty-fleet Welcome pane leaves experimental
  agents out").
- **Verification**: Ran `python3 -B scripts/spec-for --part direct-agents` and inspected
  `crates/gui/farhelm-gui/src/focus/CONTRACT.md:1-5` and `crates/gui/farhelm-gui/src/desktop/CONTRACT.md:1-6`. Neither
  appears in the implementers list for `direct-agents`.
- **Fix**: Add `"direct-agents"` to `implements` in `crates/gui/farhelm-gui/src/focus/CONTRACT.md` (and
  `crates/gui/farhelm-gui/src/desktop/CONTRACT.md`), then run `python3 -B scripts/spec-for check`. **possible_cover**:
  none **proposed_drop**: none

### desktop/CONTRACT.md (and store/CONTRACT.md) omit direct-agents from implements despite owning Welcome and direct-agent session stream code

Reviewer record `g23/f5` (finding); location: crates/gui/farhelm-gui/src/desktop/CONTRACT.md:5 (commit 25e286d63).

- **Reviewed commit**: 25e286d63a03e492e3a73b84ca6c84f641a47c22
- **Suggested bucket**: other
- **Confidence**: confirmed
- **TLDR**: Editing the Welcome pane (`welcome/content.rs`) or the UI session's direct-agent stream opener
  (`session.rs`) does not route `CONTRACT/direct-agents.md` via `scripts/spec-for`, leaving direct-agent product
  promises unrouted when those files change.
- **Details**: Under `.agents/spec-compliance-review.md`, "Checks beyond the verdicts" (Manifest honesty), every module
  whose code can affect a product part's promises must declare that part in `implements`:
  1. `crates/gui/farhelm-gui/src/welcome/content.rs` (owned by `crates/gui/farhelm-gui/src/desktop/CONTRACT.md`, lines
     78-80; there is no `welcome/CONTRACT.md`) was updated in commit 25e286d63 (`welcome/content.rs:195`) to exclude
     experimental agents (`!agent.is_experimental()`), enforcing `CONTRACT/direct-agents.md` `R-X7A0R` detail
     (`"The empty-fleet Welcome pane leaves experimental agents out (R-TSY1J)."`). Yet
     `crates/gui/farhelm-gui/src/desktop/CONTRACT.md:5` omits `"direct-agents"` from `implements` (verified via
     `python3 -B scripts/spec-for crates/gui/farhelm-gui/src/welcome/content.rs`, which omits
     `CONTRACT/direct-agents.md`). This directly corroborates `g22 l2` for `desktop/CONTRACT.md`.
  2. `crates/gui/farhelm-gui/src/store/CONTRACT.md:5` (which owns `session.rs` and `drafts.rs`) declares
     `"terminal-core"` in `implements` and `crates/gui/farhelm-gui/src/direct_agent` in `depends`, and commit 25e286d63
     added `DirectAgentSource` / `UiSession::direct_agent_opener` (`session.rs:122,637`) and `PromptDrafts`
     (`drafts.rs:394`), yet omits `"direct-agents"` from `implements` (verified via
     `python3 -B scripts/spec-for crates/gui/farhelm-gui/src/session.rs`, which omits `CONTRACT/direct-agents.md`,
     though it routes `direct_agent/CONTRACT.md`).
  3. All other `g23` manifests were verified clean: `launcher/CONTRACT.md:5`, `session_pane/CONTRACT.md:5`, and
     `settings/CONTRACT.md:5` already declare `"direct-agents"`; `harness/CONTRACT.md`, `session_list/CONTRACT.md`, and
     `templates/CONTRACT.md` implement `harness-antigravity` / `session-status-row` / `destructive-consent` /
     `templates` (all already declared) rather than `CONTRACT/direct-agents.md`.
  - **How to verify**: Run `python3 -B scripts/spec-for crates/gui/farhelm-gui/src/welcome/content.rs` and
    `python3 -B scripts/spec-for crates/gui/farhelm-gui/src/session.rs` and observe that `CONTRACT/direct-agents.md` is
    absent from both.
  - **Fix**: Add `"direct-agents"` to `implements` in `crates/gui/farhelm-gui/src/desktop/CONTRACT.md` (coordinating
    with `g22 l2`) and `crates/gui/farhelm-gui/src/store/CONTRACT.md`.
- **possible_cover**: coordinates with `g22 l2`
- **proposed_drop**: none

### Provenance (c077ca07 addition)

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g15/f8` (finding, verified), group `g15-direct-agent-supervisor-core-and-hosts`, findings log line 13
- `g22/l2` (finding, verified), group `g22-gui-terminal-chrome-and-files`, findings log line 10
- `g23/f5` (finding, duplicate), group `g23-gui-launcher-sessions-settings`, findings log line 10

## Follow-up through f677bd92

Routing also misses rules for launch comparisons, retired agents, Restart, slash menus and tunnels.

From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex `gpt-6.3-astra`, high
effort). Source and contract analysis only.

### The Mac-only tunnel offer depends on an undeclared platform type

Reviewer `link/l19`, log line 49, reviewed `dc85cbfa94dfcf70f84d07ac64f0e30f84d6358f`.

Location — `crates/gui/farhelm-gui/src/approvals/CONTRACT.md:3`

TLDR: Changing the desktop platform definitions can miss review of which users see the tunnel option on approval cards.

Details: crates/gui/farhelm-gui/src/approvals/tunnel.rs:31,44-49 takes farhelm_input_mapping::Platform directly to
enforce the Mac-only offer under R-34JY5. crates/gui/farhelm-input-mapping/src/keys.rs:60 declares that type. The
approvals manifest at line 3 omits crates/gui/farhelm-input-mapping. Add it to depends and check the reverse routing.

Bucket other, confirmed by source. Caveat and possible_cover: pre-existing dependency in the touched module, not a
platform behavior regression. .agents/spec-compliance-review.md:196-202 requires checking “the dependencies it uses”.
proposed_drop: false.

### The layer manager’s tunnel warning is absent from tunnel routing

Reviewer `link/l21`, log line 48, reviewed `dc85cbfa94dfcf70f84d07ac64f0e30f84d6358f`.

Location — `crates/gui/farhelm-gui/src/layers/CONTRACT.md:5,619-626`

TLDR: A change to the tunnel warning can miss the code that keeps it visible above other requests.

Details: R-4PRNS (crates/gui/farhelm-gui/src/layers/CONTRACT.md:619-626) expressly covers this patch's ACP clicks.

R-JTDP4 at 630-632 assigns the actual press to the warning in an overlap. This is how the warning remains prominent as
R-NM54E (CONTRACT/open-url-and-tunnels.md:66-68,277-283) requires it to be. The manifest line 5 lists terminal-links but
omits open-url-and-tunnels. Add that part and check routing from the product promise alone.

Bucket other. Confirmed by source, a spec routing omission only. Caveat and possible_cover: approvals asks for the
raised layer, but layers determines actual visibility and hit ownership, meeting
.agents/spec-compliance-review.md:196-202 “can change whether the part's promises hold”. proposed_drop: false.

### Security routing misses the tunnel approval card’s destination display

Reviewer `link/l22`, log line 52, reviewed `dc85cbfa94dfcf70f84d07ac64f0e30f84d6358f`.

Location — `crates/gui/farhelm-gui/src/approvals/CONTRACT.md:5`

TLDR: Review of changes to how remote text is shown can miss the card on which a user approves opening a remote address.

Details: crates/gui/farhelm-gui/src/approvals/model.rs:393-403 decides the URL and site facts for OpenUrl and 1217-1225
its tunnel option. The same module's region.rs:377 and tunnel.rs:151 route that approval.

R-07RYQ (CONTRACT/security.md:107-108,380-388) applies “wherever the text appears and however it reached the helm”. The
approvals manifest at line 5 does not declare security, though it decides how to present those agent-supplied facts. Add
security to implements and check product-only routing as required by .agents/spec-compliance-review.md:196-202.

Bucket other. Confirmed source only, no current escaping violation claimed. Caveat and possible_cover: pre-existing
omission in a touched module, distinct from actual rendering. proposed_drop: false.

### Approval rules omit the helm compiler that decides whether copied commands match

Reviewer `agents/l5`, log line 34, reviewed `3edd3e9d732bf9fe29ac151b62ec94785bf8a7c8`.

Location — `crates/farhelm-helm/src/launches/CONTRACT.md:5`

TLDR: Future reviews of launch changes can miss that a flag change stops agents from copying previously permitted
sessions on hosts that ask before YOLO.

Details: launches/INTERNALS.md:247-254 R-XAPXM now expressly relies on R-6HYAQ.
CONTRACT/agent-cli-approvals.md:171-172,731-737 requires 'exactly what this version composes'.
crates/farhelm-helm/src/yolo_guard.rs:123-127 compares the entire launch to launches::compile(selection.clone()), whose
launches.rs:611-620,639-652 choose the guarded words, placement and resume copy. The new test yolo_guard.rs:406-463
proves changing either argv alone changes admission. This directly determines approval semantics per
.agents/spec-compliance-review.md:197-201. The patch adds agent-cli-approvals to proto/src/launch/CONTRACT.md but not
the helm compiler. scripts/spec-for:1849-1859,1898-1903 does not inherit implements through depends and won't include
this module among implementers when the approvals part changes. Still absent at
f677bd92fbe8e8a2e05117c293808c31e9ce5f61. Add agent-cli-approvals to helm launches implements, check both routing
directions.

Bucket other, confidence confirmed routing omission. No runtime vulnerability claimed.

possible_cover unknown, proposed_drop false. Synthesis checked both directions with scripts/spec-for
crates/farhelm-helm/src/launches.rs (no approvals product part) and scripts/spec-for CONTRACT/agent-cli-approvals.md (no
helm launches module) at f677bd92fbe8e8a2e05117c293808c31e9ce5f61. launches/CONTRACT.md:22-25 owns the compiler.
approvals/CONTRACT.md:3-4,16-19 owns the guard and depends on launches but that does not supply reverse routing. The
manifest gap predates the patch.

R-XAPXM :248-252 and crates/SHARED/agent-relay.md:552-558 R-N7W3Q retain saved arguments other than trust, and
yolo_guard.rs:123-131,146-149 still requires current composition on checking hosts.

R-6HYAQ :733-734 explicitly anticipates an older composition. Refusal of a copied old command is intentional, not a
runtime regression. This is independent of Cursor persistence and relay size wording. Related retire r8 reconciliation
at tip: the exact inherited command comes from supervisor service/handlers.rs:3653-3701. The independent pre-relay
checks at :3893-3916 include spawn/host exclusion, conversation validation and a parent-length charge in addition to
edits JSON. r8 concerns that narrower account of the checks in R-MT5QX (crates/SHARED/agent-relay.md:96-99,484-488). It
does not change R-N7W3Q's substitution or the helm's eligibility check in agent_requests.rs:2720-2758. The compiler
manifest finding remains distinct.

### Helm store manifest omits the Cursor persistence contract

Reviewer `retire/r5`, log line 26, reviewed `b6913e8adcae70703f332af438f55d705cdc6c78`.

Location — `crates/farhelm-helm/src/store/CONTRACT.md:6-14`

TLDR: Future reviews of storage changes can miss the requirement to keep saved Cursor setups, bindings and sessions
readable after an upgrade.

Details: store.rs is claimed here. Its launch_templates at 6286-6309 decides whether a stored template can still load,
launch_history at 10631-38 can skip entries, and cached_rows at 10927-29 reads the persisted sessions.
CONTRACT/harness-cursor.md:14-17 R-WQSFF requires “Existing Cursor sessions and saved choices remain readable without
conversion” and names the module's new regression test at line 32. The store uses the protocol launch module’s
TemplateFields and LaunchSelection directly at store.rs:6284-88,10116, yet neither harness-cursor nor
crates/farhelm-proto/src/launch appears in the corresponding implements/dependency list. Add these edges, then check
routing specifically for store.rs and harness-cursor.

Bucket other, confidence confirmed by source. No observed data loss.

possible_cover: indirect routing via launches, but .agents/spec-compliance-review.md:196-202 requires direct
declarations. proposed_drop: no. Environment admission examined separately. Synthesis at
f677bd92fbe8e8a2e05117c293808c31e9ce5f61 preserves both edges. crates/farhelm-proto/src/launch/CONTRACT.md:20-28 claims
launch.rs and launcher.rs. Helm store.rs:6321-6338 encodes TemplateFields directly and :6293-6308 decodes it.
scripts/spec-for:1849-1857,1898-1910 lists direct contracts and implementers, so the intervening helm
launches/CONTRACT.md:3-5 does not supply these edges. Distinct from agents/l5 (compiler and agent approvals) and
drift/d2 (supervisor fixture). Picker/p5 loses words before this storage boundary. No data loss in storage established.

### Environment admission rule omits the module it relies on

Reviewer `retire/r6`, log line 25, reviewed `b6913e8adcae70703f332af438f55d705cdc6c78`.

Location — `crates/farhelm-helm/src/environment/CONTRACT.md:3-9,454-459`

TLDR: A review of the environment admission rule can miss the code responsible for refusing retired launches before a
new environment is registered.

Details: R-HGDWZ newly specifies validation of retired agents before registration. The environment-owned
sessions/sandbox.rs:40,82-92 passes the sessions module’s CreateReq to the Tensorlake-owned
provisioning/tensorlake_add.rs:346-359 (owner crates/farhelm-helm/src/tensorlake/CONTRACT.md:12-15), where
prepare_sandbox_launch must precede register_session at 411-419. The launch check is in
sessions.rs:1260-1278,2702-2729,2764-2773. The environment manifest depends on tensorlake but lacks a direct sessions
dependency despite using its CreateReq and importing the parent module at sandbox.rs:15. It also omits harness-cursor
even though R-HGDWZ explicitly commits that route to retirement before admission. Add the sessions dependency and map
the responsible admission boundary to harness-cursor. Verify routing a change in the environment route alone.

Bucket other.

Confidence confirmed direct dependency missing, caveat which module should implement harness-cursor depends on whether
the shared task is split out, actual ordering is correct and no billed resource leak shown.

possible_cover: indirect route via Tensorlake and sessions. proposed_drop: no. Basis
.agents/spec-compliance-review.md:196-202, manifest honesty. Synthesis at f677bd92fbe8e8a2e05117c293808c31e9ce5f61
preserves the direct dependency finding. sessions/CONTRACT.md:3-4 names environment and harness-cursor,
tensorlake/CONTRACT.md:3-4,12-15 names sessions and owns the shared orchestration. Neither gives environment the forward
sessions dependency or automatically maps the admission contract to harness-cursor. scripts/spec-for:1849-1857,1898-1910
checks each owner directly. The precise code distinction matters: sessions.rs:1263-1266 compiles a user request but
receives an already approved agent launch.

R-HGDWZ concerns an environment create before registration. Picker/p3 instead concerns replacement in an existing
reconnected environment (sessions.rs:4843-4846,4877-4891,5067-5074), where this admission step provides no veto. No new
product failure alleged.

### Direct-agent restart checks are missing from destructive-consent routing

Reviewer `restore/r10`, log line 52, reviewed `5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f`.

Location — `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:4,16-19`

TLDR A future change to the safety check for stopping work on Restart can miss the product rule requiring consent. In
crates/farhelm-supervisor/src/, direct_agent/CONTRACT.md:4,16-19 owns service/core/direct_agents.rs but omits
destructive-consent from implements. At that commit service/core/direct_agents.rs:1731-1732,1754-1767 decides when to
check permission and whether to stop the agent. CONTRACT/destructive-consent.md:85-96 R-9BG71 requires refusal “at the
moment it acts” for an unconfirmed restart while working. Add destructive-consent to this owning module and verify
routing from either end.

Bucket other, confidence confirmed by source. Caveat existing omission, service/CONTRACT.md:6 lists the part and broader
changes may still route it.

possible_cover none. proposed_drop false. Basis .agents/spec-compliance-review.md:196-203 “report it even when the
change itself complies”. Synthesis at f677bd92fbe8e8a2e05117c293808c31e9ce5f61: direct_agent/CONTRACT.md:4,16-19 still
owns the stop decision in service/core/direct_agents.rs:1733-1734 without declaring destructive-consent. Separate from
ready/r9 about the protocol module and restart separators. Keep other, manifest-only. proposed_drop false.

### Restart rule is missing from stream routing

Reviewer `ready/r9`, log line 16, reviewed `9b2ddc5f806ac2aa203bef3df570abd5d210a0cf`.

Location — `crates/farhelm-proto/src/direct_agent/CONTRACT.md:4,66-70`

TLDR A future stream change can break where Restart marks the new run without the spec router bringing the Restart
requirements into that review.

Details: R-TK73X in CONTRACT/sessions-restart.md:251-254 requires “a subtle separator line marks where the new run
begins”. crates/farhelm-proto/src/direct_agent/CONTRACT.md R-MG4R6:66-70 makes its shared constant the identity of that
separator in new and retained transcripts, used by service/core/direct_agents.rs:82-87 and GUI
direct_agent/transcript.rs:496-510. This module now determines whether the line is recognizable, but implements at :4
omits sessions-restart. Add it and check routing of the stream module.

Bucket other, confirmed source, no present behavior failure.

possible_cover the two consumers' manifests include sessions-restart but .agents/spec-compliance-review.md “Manifest
honesty” requires each responsible module. proposed_drop false.

### Layer routing omits the direct-agent menu contract

Reviewer `slash/l8`, log line 21, reviewed `4c88ac40108fc0fb2f92619a778024de93db3377`.

Location — `crates/gui/farhelm-gui/src/layers/CONTRACT.md:5`

TLDR: A change to popover placement can hide a permission request or move the command menu without the review being
routed to the affected product rules.

Details: The edited manifest declares keyboard-focus and launcher-flow but omits direct-agents, even at tip.

R-JARBF and R-X9JFN in layers/CONTRACT.md:311-327,353-357 implement the placement and visibility decision for
direct_agent/slash.rs:590-627. layers.rs:2872-2908 alone decides to hide and size the layer in that frame.

R-QHC43 CONTRACT/direct-agents.md:41-44 at reviewed commit expressly requires the menu “above the editor (and above any
pending ask bar)”. direct_agent/INTERNALS.md R-51AQN delegates the same-frame decision to R-JARBF. Per
.agents/spec-compliance-review.md:196-203 “implements means the module can change whether the part's promises hold”. Add
direct-agents and check routing for a layer-only change. No present rendering failure claimed.

Bucket: other.

Confidence: confirmed. Source analysis only, no execution.

possible_cover: none. proposed_drop: false. Basis: cited source and contract above.

### The helm’s tunnel consent boundary is missing from security routing

Reviewer `link/l7`, log line 17, reviewed `dc85cbfa94dfcf70f84d07ac64f0e30f84d6358f`.

Location — `crates/farhelm-helm/src/sessions/CONTRACT.md:4,28-30`

TLDR: A review scoped to security can miss the helm code that decides whether a remote tunnel can open.

Details: crates/farhelm-helm/src/sessions/CONTRACT.md:4,28-30 claims crates/farhelm-helm/src/tunnels.rs and declares
open-url-and-tunnels but omits security. The rule being expanded (R-VZT7S, native user selection exempt from
agent-origin checks) describes this boundary. tunnels.rs:334-386,400-432,315-325 decides shared consent, remote
eligibility, routing and relay target. These can determine CONTRACT/security.md:60-61 R-ZRGPV (“a separate, consented
raw-TCP relay inside Farhelm's protocol, from the Mac to the session host's loopback only”). Add security to the helm
sessions manifest and check routing for the security part. Confirmed source, other bucket, no runtime defect alleged.
Caveat: pre-existing omission in a changed contract, reported per .agents/spec-compliance-review.md, “Manifest honesty”.

possible_cover: open-url-and-tunnels is declared but does not supply the missing implements edge. proposed_drop: false.

### Tunnel changes alone do not route all pages describing the warning and switch

Reviewer `link/l11`, log line 68, reviewed `dc85cbfa94dfcf70f84d07ac64f0e30f84d6358f`.

Location — `website/CONTRACT.md:104-105,148-149`

TLDR: A tunnel-only change can leave the security and settings pages out of the documentation review.

Details: website/src/content/docs/docs/how-it-works/security-model.md:53-55 names the warning and its browser risks
(R-NM54E), and website/src/content/docs/docs/using/settings.md:43-44 describes the Mac-only control (R-6D9A7). The
respective website/CONTRACT.md entries omit open-url-and-tunnels. They were routed here through direct-agents, but a
change confined to CONTRACT/open-url-and-tunnels.md such as the subsequent 15dfec7d3947ce15fb3031627d42efb60defb2b5
lacks that route. Add the part to those docs entries. Other, confirmed routing omission, pre-existing in an affected
consumer, no assertion of current incorrect wording on those two pages.

possible_cover: direct-agents routing in the first commit only. proposed_drop: false per
.agents/spec-compliance-review.md:196-204.

At f677bd92fbe8e8a2e05117c293808c31e9ce5f61 the focused routing command scripts/spec-for
CONTRACT/open-url-and-tunnels.md listed custom-commands.md, approve-agent-requests.md and work-in-a-session.mdx only.
website/CONTRACT.md:104-105,148-149 remain unchanged on this point. This check observed routing only.
