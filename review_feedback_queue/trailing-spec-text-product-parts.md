# Spec text errors in the root and product parts

Reviewed commit: 0707b8918569d7e6cbfe7be26310413179fc1784

## TLDR

Spec text only; the code is right or the behavior is decided elsewhere, unless an item says otherwise. These root and
product-part rules say something false: a summary that drops a condition its detail or the code has, a known gap that no
longer exists, an exception list that misses a real case, or a cross-reference to text that is not there. Each misleads
a reader of that rule; the items with the most practical weight are R-R4XDT (automatic updates are not one host at a
time), R-H5QV0 (an agent's new-sandbox launch skips the creation question), R-NBT3T (plain HTTP is allowed for any ntfy
server, not only private ones) and R-5Q8F9 (the app has no loading state after a quick-switcher template pick).

## Details

Bucket: `other`. From the trailing review of `b2d540a8..0707b891` (run bfc60e63-3574-41fe-ad2f-3f5afa0bed46). The 21
sections below are the reviewers' records, copied from their findings logs; line numbers are against the reviewed commit
each names (the tip above unless a section says otherwise).

NOTE: Bare mentions of the old root specs in the copied records are spelled here as their frozen copies' paths
(`spec-lore/frozen/SPEC.md`, `spec-lore/frozen/SPEC_impl.md`), which the repository's spec checker requires; nothing
else in them was changed.

### R-R4XDT's summary and heading say automatic updates run one host at a time. The old rule and the code serialize only planning and starting; the runs themselves overlap, up to the fleet-wide run cap.

Reviewer record `p06/f5` (finding); location: CONTRACT/hosts-provisioning.md:93.

Reviewer's TLDR: A reader of the hosts-provisioning part learns that background automatic updates go one host at a time.
In fact, when a new release arrives, the helm starts an update on every eligible remote host one after another without
waiting for each to finish, so with automatic updates on (the default, R-TJ142) as many as four hosts update at once.
Someone relying on the rule would expect at most one background update to compete with the user's own work. They would
not expect background updates to fill every run slot, which makes the user's own Update or a new sandbox or container
session wait (f3).

CONTRACT/hosts-provisioning.md:93-94 (summary): 'R-R4XDT: The helm may run background automatic updates one host at a
time with bounded waits, as long as the other hosts keep their interactive service.' Its heading
(hosts-provisioning.md:374) is 'Automatic updates one host at a time', and the detail has only enforced_by. Old source
(spec-for --old R-R4XDT gives P0602.1, frozen spec-lore/frozen/SPEC.md 5735-5736): 'The helm may plan and start
background automatic updates one host at a time with bounded waits, provided interactive service to the other hosts
keeps running.' Code: crates/farhelm-helm/src/provisioning/automatic.rs scan (:183-282) loops over all hosts, plans each
(plan_update_guarded) and calls admit (:355), which calls start_automatic_update (service.rs:2057-2114). That returns as
soon as launch_claimed_run has spawned the run task (service.rs:2744-2754); the loop does not wait for the run to
finish. The admission lock automatic_update_admission (service.rs:2079) is dropped before launch (:2103). Concurrency is
bounded only by run_slots (MAX_CONCURRENT_RUNS = 4, service.rs:74), which manual Setup, Update and Uninstall and
environment session launches share (f3). Migration narrowed 'plan and start' to 'run', changing a statement about
admission into one about execution that the code does not match. Fix: restore 'plan and start' in the summary and
heading, and say that the runs overlap within the fleet-wide run limit (or serialize the runs if that is what is
wanted). Relation to f3: this shows the cross-host wait in f3 does not need four user-started runs. A release reaching a
helm with four or more remote hosts and automatic updates on (the default) fills all four slots by itself. Verified by
reading the code and the frozen text; not reproduced.

Reviewer's suggested bucket: other (the spec misdescribes behaviour with no security or data-loss consequence; the
user-visible effect is f3's).

Confidence: confirmed.

proposed_drop: none.

possible_cover: none known.

### R-H5QV0's "only one setting skips the question" omits the agent new-environment card, which replaces the sandbox question

Reviewer record `p04/f2` (finding); location: CONTRACT/environments-sandbox-sessions.md:44 (R-H5QV0 summary) and its
detail section.

Reviewer's TLDR: The sandbox-sessions spec tells a reader that every new sandbox for a session is created only after the
"Create a sandbox for this session?" question (with CPU, memory, disk, pricing and the irreversible-deletion warning),
unless the user turned on "Create Tensorlake sandboxes without asking". In fact, when an agent asks for a new sandbox
session (`farhelm agent create --recipe`, a recipe template, or a clone of a sandbox session), the user sees only the
agent approval card, which names the recipe and says the sandbox bills but shows no size or pricing; that card's Allow
is the creation confirmation. A reader relying on this part would believe the size and pricing are always confirmed.

R-H5QV0 summary: "Only \"Create Tensorlake sandboxes without asking\" skips the sandbox question; templates, quick
launches and Clone use the same path." Detail: "Recipe templates, their quick launches and Clone use the same launch and
confirmation path." Neither names agent-initiated launches or points to them. CONTRACT/agent-cli-environments.md
R-VC2HW: "The card's Allow is the creation confirmation, with no separate Tensorlake billing question even when
automatic creation is off", and R-GHTWC: the card names the recipe and place and says a Tensorlake sandbox bills (no
size, no pricing link, no idle-timeout or deletion warning, unlike R-1FQYB). R-4DZPF lists a clone of a sandbox session
among the agent requests that get this card, so even "Clone" in R-H5QV0 is only true of the GUI's Clone. The frozen
spec-lore/frozen/SPEC.md (lines 1714-1719, unit P0151) had the same sentence inside the launcher paragraph and the agent
exception at line 5334, so the migration is faithful; the defect is that in the split tree the sandbox-sessions part
states an unqualified "only" with no pointer, against R-STXSN-style reading of parts on their own. Also R-NHF77 (stale
size refused) has no counterpart for the agent path, since the card carries no size. Fix: qualify the summary to user
launches from the launcher ("Of the launcher's paths, only ...") and add "an agent's new-environment launch asks through
its approval card instead (R-VC2HW)". Checked: spec text only (both parts); the agent path's behavior is pinned by
agent_requests.rs::environment_launches_always_ask_and_deny_creates_nothing per R-VC2HW.

Reviewer's suggested bucket: other (spec wording; the consequence is a billing-consent misunderstanding, not security or
data loss). If triage judges the missing size on the agent card itself to be a consent defect, that is a separate
agent-cli-environments question.

Confidence: confirmed (text-level contradiction between two parts).

proposed_drop: none

possible_cover: none

### R-NBT3T's 'private server' qualifier suggests a restriction the ntfy settings do not enforce.

Reviewer record `p02/f3` (finding); location: CONTRACT/security.md:89-90,342-344; crates/farhelm-helm/src/ntfy.rs:59-71.

Reviewer's TLDR: The security part says Settings allow plain HTTP 'for a private ntfy server' and lists, as a known gap,
what that server then receives without TLS. A reader takes it that HTTP is limited to private servers, or at least that
the gap is confined to one. Farhelm accepts an http:// URL for any host, public internet ones included, with no warning.
Alert text (session titles, host names, agent-written blocked reasons) and the access token can then cross the internet
in clear.

Config::saved (crates/farhelm-helm/src/ntfy.rs:59-71) accepts scheme http or https with any host and rejects only
credentials, query and fragment in the URL; nothing checks for a private, loopback or LAN address. The GUI's ntfy
settings (crates/gui/farhelm-gui/src/settings/ntfy.rs:308) likewise accept any http host, and grep finds no HTTP or TLS
warning there. The post carries the token (security.md:334, R-TJ3KT). R-NBT3T's detail section (security.md:342-344) is
empty apart from enforced_by: review, so nothing narrows or explains 'private'. Either the rule means 'so that a
self-hosted server works', in which case it should say HTTP is allowed for any server and state the exposure for a
public one, or it means a restriction, in which case the code is wrong. I believe the text is wrong: neither old nor new
spec, nor the code, has ever enforced privacy. Verify: read ntfy.rs:59-71 and grep the settings UI for a warning. Fix:
reword the summary as 'Settings accept an http:// ntfy server (meant for private servers) ...', and consider whether a
public http URL deserves a warning (R-1X954).

Reviewer's suggested bucket: other. The exposure is the user's own choice of URL, and the text already admits that the
token travels without TLS; the qualifier only understates where. Not highest, since no reader decision becomes unsafe
because of the qualifier. If triage reads 'private' as a promised restriction, high (a spec promise the code does not
keep about a credential).

Confidence: confirmed for the code behaviour; the misreading is the premise (the qualifier is ambiguous between purpose
and restriction).

proposed_drop: none.

possible_cover: none known.

### R-5Q8F9 promises a cancellable loading state that blocks edits after a switcher template pick; the app has none and the contract records no gap

Reviewer record `r09/l2` (finding); location: CONTRACT/desktop-chrome-and-ui.md:129.

Title: R-5Q8F9 promises a cancellable loading state that blocks edits after a switcher template pick; the app has none
and the contract records no gap

Reviewed commit: 0707b8918569d7e6cbfe7be26310413179fc1784

TLDR: The product spec says that picking a template in the quick switcher opens New behind a cancellable loading state
and lets the user edit only once the template is ready. The app instead opens New on its plain prefill at once and lets
the user type; the template then lands over whatever they typed, and pressing Launch in that moment starts the plain
prefill without the template. A reader of the contract would believe neither can happen.

Details (synthesis revision: tip line numbers refreshed and re-verified; no later commit in the range changed this
behavior or the rule):

- CONTRACT/desktop-chrome-and-ui.md:129-130 (R-5Q8F9 summary): the pick opens New 'behind a cancellable loading state
  until inputs are ready'; detail :568-570: 'New allows draft edits only once the template inputs are ready'. No
  exception or known gap is recorded.
- crates/gui/farhelm-gui/src/templates/dispatch.rs:290-306 (doc of pick_from_switcher, fn at :307, citing R-5Q8F9):
  opens New on its prefill and applies the template 'as a press in the open launcher is ([Launcher::apply_batch]), so it
  waits for New's catalog read; until then New shows its prefill'.
- crates/gui/farhelm-gui/src/launcher/view.rs:1098-1110 (apply_batch): while the catalog read is out the batch is pushed
  to waiting_batches (field doc :709-714) and nothing disables the draft; a launch clears waiting_batches (:1636,
  :3253). No loading text is shown (no 'Loading session setup' string in the launcher).
- crates/gui/farhelm-gui/src/templates/INTERNALS.md:68 (R-NBMCM, detail :347-351) states this behavior, and
  docs/gpui/parity/templates-and-quick-launch.md:876-880 records it as the deviation 'A switcher template pick shows no
  loading state' ('In that frame or two New takes edits, which the template then applies over, and a press of Launch
  starts New's plain prefill and drops the pick'). So the product contract and the module internals contradict each
  other (R-STXSN says the product part governs and a conflict is surfaced), and the contract's enforced_by test
  (quick_switcher/tests.rs::enter_on_a_template_opens_new_with_it_applied_and_closing_returns_focus) cannot pin a
  loading state that does not exist. The window is a helm-local catalog read, usually a frame or two, so the practical
  effect is small. Fix: record the deviation in R-5Q8F9 as an accepted gap with its why, or drop the loading-state
  promise; alternatively make the launcher refuse edits while a switcher pick waits.

Suggested bucket: other (spec text false about a brief window; lost input is a moment's typing, which the priority rules
do not count as user-owned work).

Confidence: confirmed (source and spec text; not observed at runtime).

proposed_drop: none

possible_cover: the parity doc's recorded deviation (docs/gpui/parity/templates-and-quick-launch.md:876) and R-NBMCM
document the behavior but do not amend the contract; a spec-group reviewer may report the same contract/internals
conflict.

### Bulk environment Delete departs from R-V1F7P, and the rule's text was never revised to the decision.

Reviewer record `r06/f4` (finding); location: crates/gui/farhelm-gui/src/session_list/bulk.rs:116.

Reviewer's TLDR: The product spec says that when one session in a bulk Delete of sandbox or container sessions gets no
answer, its row keeps a reason. The app deliberately does something else: when the helm answers that the Delete is still
running (its 504 at the 20-second bound), that row settles with no line at all, and the rows still queued for that
environment are not sent and get a 'carries on' line instead. A reader of the spec would expect a reason on the row that
timed out and would not learn that later rows are held back; the code comment says the rule is 'to be revised', but the
rule still reads the old way.

crates/gui/farhelm-gui/src/session_list/bulk.rs:116-121 at the tip: "A 504 stops the environment's queue. The helm's 504
at its bound settles that row quietly, its Delete still running, and every row still queued for that host is not sent
but left [`AFTER_CARRIES_ON`]'s line ... (decided by the GPUI migration's orchestrator on 2026-11-16 ...). This departs
from R-V1F7P (\"A refusal or missing answer partway through a bulk Delete leaves that row with its reason\"): the row
that met the 504 shows no reason, and R-V1F7P does not yet say that the rest are not sent. Its wording is to be revised
to match the decision." R-V1F7P at the tip (CONTRACT/environments-sandbox-sessions.md:163 summary, :722 detail 'A bulk
Delete never escalates by itself') still says "A refusal or missing answer partway through a bulk Delete leaves that row
with its reason and never becomes a whole-sandbox Delete without the warned confirmation", with no detail text, and its
enforced_by names
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::a_504_settles_its_row_quietly_and_stops_its_environments_queue,
a test of the departing behavior. So the spec's text and its own enforcement disagree, and AGENTS.md's rule (do not
change specified behavior without surfacing the conflict; the module spec tree is authoritative) was met only by a code
comment, never by a spec change. Verify: read bulk.rs:116-121, R-V1F7P at environments-sandbox-sessions.md:163/:722 and
the named test (bulk_tests.rs:1835). Fix: the maintainer decides; either revise R-V1F7P (summary and a detail section)
to say a 504 settles its row quietly and holds back the environment's remaining queued rows with the carries-on line, or
restore a reason on that row. A similar, weaker case: crates/gui/farhelm-gui/src/session_list/attention.rs:80-84 says
R-4S0RT "is to be revised" because the sidebar row offers no Retry (it leads to Hosts, which has it); R-4S0RT
(environments-sandbox-sessions.md) still reads "Hosts and the sidebar show the reason and wait for **Retry**", which can
be read either way, so that one is ambiguity rather than contradiction.

Reviewer's suggested bucket: other (a deliberate, documented UI-messaging difference; no data loss, and the warned
whole-sandbox escalation the rule protects is unaffected).

Confidence: confirmed (from source and spec text; behavior not observed).

proposed_drop: none

possible_cover: the code NOTE itself records the pending spec revision; the maintainer's queue or TODO may already hold
a 'revise R-V1F7P/R-4S0RT wording' item (not checked: those files are off-limits to this review).

### R-K4WGF says build_is_newer always decides which build is newer, but the installer and the upgrade floor compare versions with their own functions.

Reviewer record `s01/f2` (finding); location: crates/INTERNALS.md:42.

Reviewer's TLDR: The crate-wide rule says every decision about which build is newer goes through the helm's one
comparison. The Mac installer's 'is the installed version newer than the one I am installing' check, and the
upgrade-floor check, use separate comparisons in other crates (the supervisor's installation code and the protocol
crate), which by R-8F135 cannot link the helm. A reader trusting R-K4WGF would assume changing build_is_newer changes
every version decision and would not look at the other copies; a reviewer applying the rule literally would flag code
the layering rules force to exist.

crates/INTERNALS.md summary (R-K4WGF): 'Which build is newer is always decided by the helm's SemVer precedence,
`farhelm_helm::build_is_newer`.' The old source, spec-lore/frozen/SPEC_impl.md:8586-8587 (I0760.1, under 'The desktop
app's updater'), scoped it to the updater: 'Version order uses the helm's SemVer precedence
(farhelm_helm::build_is_newer), the same comparison the host list uses for a host's build'. The migration moved it to
the workspace-level crates/INTERNALS.md and made it 'always'. Counterexamples at the tip: (1)
crates/farhelm-supervisor/src/installation/install.rs:1475-1480 `pub fn newer_than(a, b)` (plain semver cmp_precedence,
unparsable -> false), used at install.rs:557 for the update-only refusal of a newer Installed version (R-HBK4S in
SHARED/mac-bundle-layout.md); it lacks build_is_newer's development-build rule (crates/farhelm-helm/src/hosts.rs:229).
(2) crates/farhelm-proto/src/version.rs:21 `below_upgrade_floor`, specified separately by R-DV5XJ in
crates/farhelm-proto/CONTRACT.md ('The floor comparison uses SemVer precedence without build metadata and never treats a
development build or unparseable version as below the floor'). Neither the supervisor nor the proto crate may depend on
the helm (R-8F135, R-7HJGB; crates/farhelm-supervisor/Cargo.toml has no farhelm-helm dependency). Verify: grep for
newer_than, below_upgrade_floor and build_is_newer. Fix: scope R-K4WGF back to the updater and the host list (as I0760.1
was), or name the other comparisons as deliberately separate rules, or move one shared comparison into
farhelm-proto/farhelm-common so all callers use it.

Reviewer's suggested bucket: other (spec scope error; no established user-visible harm from the comparisons diverging
today).

Confidence: confirmed for the text and the separate comparisons; practical divergence (a development-build argument) is
likely but not shown to reach a user.

proposed_drop: none

possible_cover: none known

### R-NZY6Z and R-FE9CH carry their acceptance only in the summary line

Reviewer record `p01/f1` (finding); location: CONTRACT/agent-cli-launch.md:74.

Reviewed commit: 544980ebaa79180e4a6c77bb353d90b0b5d26cae

Reviewer's TLDR: Two rules about keyed agent retries and clone say "(accepted)" in their one-line summaries, but their
detail sections never say the behavior is an accepted gap. A reader, and any reviewer whose procedure treats a summary's
"(accepted ...)" label without a matching detail statement as no acceptance, cannot tell whether a keyed
`farhelm agent create` retry that lands a second session on a renamed/reassigned host, or a clone whose copied command
does not exist on the destination, is an accepted outcome or a defect to fix. For R-NZY6Z the migration also dropped the
old text's explicit "known, accepted gap" wording.

- CONTRACT/agent-cli-launch.md:74-75 (summary R-NZY6Z): "If a host name comes to mean another machine between attempt
  and retry, the keyed retry creates a second session there (accepted)." Detail at CONTRACT/agent-cli-launch.md (###
  R-NZY6Z, lines 334-339): "Hosts may be renamed or reassigned. The retry is then a new create on that machine, with
  every check a fresh create gets." No "Accepted gap:" line.
- Old unit (scripts/spec-for --old R-NZY6Z -> spec-lore/frozen/SPEC.md P0499.25, spec-lore/frozen/SPEC.md:5146-5148): "A
  host name that comes to mean another machine between the two (hosts renamed or reassigned) is a known, accepted gap:
  the retry is then a new create on that machine and starts a second session, with every check a fresh create gets." The
  migrated detail kept the mechanism but dropped "known, accepted gap" and "starts a second session".
- CONTRACT/agent-cli-launch.md:81-82 (summary R-FE9CH): "... (accepted)." Detail (### R-FE9CH, lines 350-355): only "A
  command written for one machine may name a binary that is absent ...". Old unit P0499.27
  (spec-lore/frozen/SPEC.md:5153-5155) states the design ("Clone carries no translation between hosts") without calling
  it accepted, so here the summary adds an acceptance label the detail never states.
- Neither rule has a spec-lore/HISTORY.md entry recording the change (grep for the IDs finds only the ledger).
- The review procedure for this tree treats an "(accepted)" summary label whose detail does not say so as not
  acceptance; the spec tree's own convention is an "Accepted gap:" line in the detail section
  (.agents/spec-compliance-review.md, "Spec edits", lists accepted gaps among what rule text states). (Revision: an
  earlier version attributed the label rule to the spec tree's global reading rule; no such rule exists in INTERNALS.md
  or CONTRACT/global.md, it is the review procedure's.) Other rules in the same files (R-18NTD, R-HSP22, R-EAHTC) do
  carry an "Accepted gap:" line.
- Fix: add "Accepted gap: ..." lines to both detail sections (restoring the old "known, accepted gap" and "starts a
  second session" wording for R-NZY6Z), or drop the summary label for R-FE9CH if it is design rather than a gap.
- Verified by: scripts/accepted.py-style scan of the six parts (only these two security-neutral rules among the
  agent-cli parts have the pattern; R-8BYNK and R-NX2GG in helm-connection have the same shape but are covered by
  maintainer decisions recorded in spec-lore/HISTORY.md, lines 92/113/366/396).

Reviewer's suggested bucket: other (spec soundness; a second session on another machine still goes through a fresh
approval card and every check, so no security or data-loss route).

Confidence: confirmed

proposed_drop: none

possible_cover: none

Revision reason (synthesis turn): corrected tip line numbers (summary lines 74 and 81, details 334 and 350) and the
attribution of the label rule; substance unchanged, rechecked at the tip.

### R-RS4TZ's verb and exception lists are incomplete

Reviewer record `p01/f2` (finding); location: CONTRACT/agent-cli-approvals.md:17.

Reviewed commit: 544980ebaa79180e4a6c77bb353d90b0b5d26cae

Reviewer's TLDR: The headline approval rule says every acting agent command waits for the user's Allow except the cases
its detail lists. Its detail list leaves out one real card-less case (a keyed retry of an approved GitHub-checkout
create returns or finishes that attempt with no new card), and its list of acting verbs leaves out
`farhelm agent host add|edit|remove` and `farhelm agent create --recipe`. A reader who takes R-RS4TZ as the complete
statement (the tree's convention for a summary that points to its detail) gets both lists wrong; the missing pieces are
only in other rules (R-6QGPK/R-EQS6E/R-CZKAR/R-HNG9K, R-P0GA9, R-4DZPF).

- CONTRACT/agent-cli-approvals.md:17-18 (summary): "Every acting verb of `farhelm spawn` and `farhelm agent` (list in
  detail) is carried out only after the user approves it in the GUI ... (exceptions in detail)."
- Detail (### R-RS4TZ, CONTRACT/agent-cli-approvals.md around line 194): verbs listed are spawn, create, clone, rename,
  stop, restart, delete, prompt, open-url and the template writes. Exceptions listed: the fleet-wide command setting,
  the same-host permission, link permissions, prompt turned off.
- Missing exception: crates/farhelm-helm/src/agent_requests.rs:2429-2445 returns a settled managed-checkout attempt
  without any card (R-HNG9K), and the recovery branch at 2445-2500 finishes the interrupted attempt with a card only
  when an agent wrapper needs one (R-CZKAR). R-6QGPK's detail does list this exception ("an approved managed-checkout
  create's keyed retry completes without asking again (R-EQS6E)"), so the two sibling rules disagree on the exception
  set.
- Missing verbs: crates/farhelm-proto/src/lib.rs:2379-2416 (`AgentVerb::is_mutating`) and the R-P0GA9 detail ("All three
  are acting verbs") make HostAdd/HostEdit/HostRemove acting verbs; CreateEnvironment (`create --recipe`, R-4DZPF) is
  too. None is in R-RS4TZ's list. The old text (spec-lore/frozen/SPEC.md:4912-4914, P0479) had the same verb list, with
  the host verbs and the environment launch stated in separate paragraphs (spec-lore/frozen/SPEC.md:5217, 5320, 6083);
  the migration kept the lists apart rather than reconciling them. (Revision: corrected this sentence, which earlier
  said the verbs were added later.)
- Impact: the omitted exception makes R-RS4TZ stricter than the code, and the omitted verbs always ask (stricter still),
  so no reader is led into a security mistake; the defect is summary/detail incompleteness and a contradiction with
  R-6QGPK's exception list.
- Fix: add the R-EQS6E/R-CZKAR/R-HNG9K replay exception to R-RS4TZ's exception list, and add the host verbs and
  `create --recipe` to its verb list (pointing to R-P0GA9 and R-4DZPF for their always-ask cards).

Reviewer's suggested bucket: other (spec completeness; no security or data-loss route, since every omission is in the
stricter direction or is already allowed by R-6QGPK).

Confidence: confirmed

proposed_drop: none

possible_cover: none

### R-QQQV3's mixed-version notification gap is stale: a current helm never connects to a supervisor that predates notification resolution.

Reviewer record `p02/f1` (finding); location: CONTRACT/durability-and-upgrades.md:80-81,401-403.

Reviewer's TLDR: The durability part says a newer helm connected to an older supervisor gets no notification resolutions
but otherwise works. A reader takes from it that Farhelm runs a current helm against a supervisor from before
notification resolution, with only this cosmetic loss. No such pairing can exist: the connection is refused as version
skew and the host shows Needs update.

Notification resolution was added as an additive wire flag without a protocol bump in 40be86777 (#1690, 2026-10-05),
when PROTOCOL_VERSION was 43 (crates/farhelm-proto/src/lib.rs:1368-1372, test
notification_resolution_is_an_additive_wire_flag at lib.rs:5002-5006). At the tip PROTOCOL_VERSION is 95, and the hello
refuses every mismatch: crates/farhelm-proto/src/io.rs:528 accepts only protocol_version == PROTOCOL_VERSION, and
otherwise returns Err(VersionSkew) at io.rs:561-568; the helm turns it into HostState::VersionSkew
(crates/farhelm-helm/src/manager.rs:5491-5501, 4601-4619). crates/farhelm-proto/CONTRACT.md R-AF6SM states it: 'mixed
protocol versions are refused before any ...'. So every supervisor old enough to lack resolution speaks protocol 43 or
lower and is refused; R-QQQV3's 'newer helm connected to an older supervisor' and 'the rest of notification behavior
works' never apply. The rule was true when written (same-protocol older builds connected, R-A3JGM) and went stale with
later bumps; migration copied it faithfully. The 'older helm' half of R-CVE73 is stale the same way for helm/supervisor
pairs; its 'older UI' half was not checked (UI to helm versioning is outside this part). Fix: delete R-QQQV3 (and narrow
R-CVE73 to the case that can still occur, if any), or reword both as history in spec-lore. Verify: compare the
PROTOCOL_VERSION at 40be86777 (git show 40be86777:crates/farhelm-proto/src/lib.rs) with the tip's, and read
io.rs:528-568.

Reviewer's suggested bucket: other. A stale known gap about cosmetic notification state; no security or data-loss
decision follows from believing it.

Confidence: confirmed (source: protocol constants at both commits, the hello's equality check, R-AF6SM).

proposed_drop: none.

possible_cover: none known.

### R-W0T59's summary line forbids the device-number comparisons the trash's mount guard depends on

Reviewer record `p03/l1` (finding); location: CONTRACT/checkouts-trash.md (R-W0T59 summary);
crates/farhelm-supervisor/src/checkout_trash.rs:184,196,1039,377.

Reviewer's TLDR: The product spec's summary for how Farhelm recognizes its own directories ends with "no check compares
device numbers otherwise". That is not true: permanent deletion from the trash refuses to cross into a mounted
filesystem by comparing each child's device number with its parent's, and on macOS that comparison is the only thing
keeping a trash delete from recursing into a mounted volume. A reader who follows the summary line (the spec-compliance
review treats summaries as the conservative, self-sufficient form of a rule) would treat those comparisons as violations
of R-W0T59.

CONTRACT/checkouts-trash.md, R-W0T59 summary: "Farhelm identifies directories it created by inode plus creation time,
using the device number only where no creation time was recorded (R-WW17C, R-FE45V); no check compares device numbers
otherwise." Its detail is narrower: "Every check of such a directory against an identity recorded earlier follows this
rule rather than comparing device numbers." The code at the tip compares device numbers in places that are not identity
checks against a recorded row: crates/farhelm-supervisor/src/checkout_trash.rs:184 (Linux fallback when openat2 is
unavailable, listing only) and :196 (non-Linux open_child_dir, the confined open used by permanent deletion) refuse a
child whose st_dev differs from its parent's; :1039 (non-Linux entry_metadata, used by size accounting and spare-take
preflight) does the same; :377 rechecks a directory's (st_dev, st_ino) captured earlier in the same deletion run before
rmdir. R-RXSFZ ("Trash delete never follows symlinks or crosses mounts") and
crates/farhelm-supervisor/src/checkouts/trash/CONTRACT.md R-SSM0S rely on these comparisons on macOS. The code is right;
the summary line is too broad. Fix: narrow the summary to match the detail, e.g. "...using the device number only where
no creation time was recorded (R-WW17C, R-FE45V); no check against a recorded identity compares device numbers otherwise
(mount-boundary checks are R-RXSFZ's)." Verify: grep st_dev in checkout_trash.rs; read R-W0T59's summary and detail side
by side.

Reviewer's suggested bucket: other (rule defect: summary broader than detail and false against the code). What would
move it to highest: an established route where an agent or reviewer removes or flags the macOS st_dev mount guard on the
strength of this summary, which would let a trash delete recurse into a mounted volume. No such change is known, and
R-RXSFZ states the opposite obligation, so the route is not established.

Confidence: confirmed (source read at the tip).

proposed_drop: none

possible_cover: none known

### R-EH4TX's summary names only cancel and disconnect as ways an unacknowledged attachment can land; its detail adds a disk-stage timeout.

Reviewer record `p03/f3` (finding); location: CONTRACT/attachments.md:58.

Reviewer's TLDR: A reader of the attachments part's summary learns that an upload can publish a file the client never
hears about only when the user cancels or the connection drops (Quit included). The detail section adds a third case, a
disk-stage timeout, where the supervisor stops waiting but publication goes on. Someone reasoning from the summary alone
(for example when judging a report of a duplicate attachment after a slow disk, or when designing a retry) would rule
out the timeout path.

CONTRACT/attachments.md:58-59 (summary): 'Cancelling or disconnecting during final publication (Quit included) may leave
a complete attachment with no acknowledged path; stopping the wait does not roll back (known gap).'
CONTRACT/attachments.md:228-230 (detail): 'Cancellation, disconnection (desktop Quit included) or a disk-stage timeout
may stop waiting for the final publication without stopping it ...'. The spec-tree rule is that a summary line is true
and conservative on its own and the detail adds nuance, not a wider gap. Migration source: the old product text
(spec-lore/frozen/SPEC.md:4069-4074, P0370.1) named only cancel/disconnect; the old internals
(spec-lore/frozen/SPEC_impl.md:5226-5237, I0459.5) named the disk-stage timeout too. The migration merged both into one
rule but kept the product wording for the summary, so the summary now understates the rule's own gap. Fix: add the
timeout to the summary line (e.g. 'Cancelling, disconnecting (Quit included) or a disk-stage timeout during final
publication may leave ...').

Reviewer's suggested bucket: other. The consequence of the omitted case is an extra retained copy of the user's own file
until session deletion (R-Z73JE), not loss, and R-632BV still requires the failure reply to say the outcome is unknown.

Confidence: confirmed (text comparison).

proposed_drop: none

possible_cover: none

### R-QQNRA's summary says reboots and remounts on btrfs, NFS and overlayfs remain supported for managed checkouts, but checkouts without a recorded creation time (R-FE45V legacy rows, R-WW17C unconfirmed rows) are refused once a remount changes the device number.

Reviewer record `p03/f4` (finding); location: CONTRACT/checkouts.md:248.

Reviewer's TLDR: The checkouts part tells a reader that an ordinary reboot or remount never breaks a managed checkout on
supported filesystems. That holds only for checkouts Farhelm recorded with a creation time. A checkout created by an
older Farhelm (before creation times were kept), or one on a filesystem that reports no creation time, is still matched
by inode plus device number; if a reboot or remount changes the device number (the btrfs/NFS/overlayfs case the rule
names), Farhelm treats the folder as no longer its own and refuses the operation on it. The code's own comment says this
made such a session 'unrestartable for good'.

CONTRACT/checkouts.md:248-249 summary: 'Ordinary reboots and remounts on supported filesystems such as btrfs, NFS and
overlayfs remain supported for managed checkouts.' Detail at :991-993 only says 'R-W0T59 is the identity rule that makes
this hold.' R-W0T59 (CONTRACT/checkouts-trash.md:17-18) and R-FE45V (:21-22) say the device number is used where no
creation time was recorded. Code: crates/farhelm-supervisor/src/working_copies.rs:606-613 same_directory compares
observed.dev == dev when the recorded birth is None; :596-605 doc: 'requiring the old number made the session that
created such a checkout unrestartable for good ... Without a birth time there is nothing to confirm a changed device
number with, so that case stays a mismatch'; :765-772 device_change_unconfirmed names the refusal. So for those rows a
device-number change is a permanent refusal, the exact failure R-W0T59's Why says comparing device numbers causes.
Migration: the old text (spec-lore/frozen/SPEC.md:6462-6463, P0703.6) qualified the promise inline, 'remain supported,
as the managed-checkout identity rule above specifies'; the new summary drops that qualifier, leaving it only as a
pointer in the detail. The old identity text (spec-lore/frozen/SPEC.md:2083-2096, P0193.5) already carried the
legacy-row exception, so the behavior is decided; only the R-QQNRA summary overstates it. Rules R-QQNRA and
R-FE45V/R-WW17C read together contradict each other on these rows. Fix: qualify the summary, e.g. '... remain supported
for managed checkouts recorded with a creation time (R-W0T59); older or creation-time-less checkouts are refused after a
device-number change (R-FE45V, R-WW17C).' Verify by reading the cited lines; no execution needed.

Reviewer's suggested bucket: other. The failure is fail-closed (refusal, no deletion or archive of the wrong folder), so
it is not data loss; it can strand a legacy session, which is a usability, not safety, consequence. Not highest.

Confidence: confirmed for the text contradiction and the code path. Whether a given btrfs or NFS deployment actually
changes st_dev across a reboot is environment-dependent and not checked; the rule itself asserts it can.

proposed_drop: none

possible_cover: none

### R-M56KF's settled wording denies container bases the per-place Rebuild that R-7Y32C gives them

Reviewer record `p04/l1` (finding); location: CONTRACT/environments-recipes.md:22 (R-88WM4 summary), :103 (R-M56KF
summary), :505 (R-M56KF detail).

Reviewer's TLDR: A reader of the recipes spec is told that a recipe built on a container image offers none of Build,
Rebuild or Retry. In fact the recipe list offers Rebuild for such a recipe on each container host (the per-place line);
only the Tensorlake snapshot actions are absent. Someone changing the recipe list from the spec could remove the
container Rebuild, or judge it a bug.

#5199 settled the open question between R-88WM4 and R-M56KF. R-M56KF's summary (line 103) now reads "Build, Rebuild and
Retry are available only for the bases Tensorlake can run (managed Ubuntu and the Tensorlake image and snapshot bases),
and a container base's row says why it offers none." Its detail (line 505 onwards) says "A container base offers none of
them: its row warns that the base cannot run on Tensorlake, and the helm refuses a build for it before any Tensorlake
work." Neither limits "Rebuild" to the Tensorlake snapshot's **Rebuild snapshot**. The same part's R-7Y32C gives "a
Rebuild action per place", R-JGP9G says "Container-only bases also show unavailable registered container hosts", and
R-S3PE0 disables a container host's Rebuild only when the place is unavailable or the base cannot run there. Source
agrees with R-7Y32C: crates/gui/farhelm-gui/src/settings/recipes/places.rs:246-270 draws a per-place Rebuild button
disabled only by `place.building || place.unavailable_reason.is_some() || !base_supported`, where
`base_supported = base.supports(kind)`, and crates/farhelm-proto/src/recipes.rs:111-124 makes
`RecipeBase::ContainerImage` support `ProviderKind::Podman`. So a container-base recipe on a usable container host shows
an enabled Rebuild. What has no action is only the Tensorlake snapshot status
(recipe_tests.rs::container_bases_explain_their_provider_and_offer_no_tensorlake_build asserts `status.action == None`
on the snapshot status). R-88WM4's summary ("offer no snapshot build") is already correctly scoped; R-M56KF's is not.
Fix: say "Build snapshot, Rebuild snapshot and Retry" (the Tensorlake snapshot actions, as R-VBYPY names them) in
R-M56KF's summary and detail, or add "the per-place container Rebuild is R-7Y32C". Checked against code: yes (GUI source
and proto, read, not executed).

Reviewer's suggested bucket: other (spec wording; no security or data consequence).

Confidence: confirmed.

proposed_drop: none

possible_cover: none

### R-8E43S's summary widens the old 'never installs' promise to 'never installs or updates', which R-TSR6T's exception contradicts.

Reviewer record `p06/f1` (finding); location: CONTRACT/hosts-connection.md:30.

Reviewer's TLDR: A reader of the hosts-connection part is told the Hosts panel never updates the Farhelm on the machine
the app runs on. The hosts-ui part says the opposite for the installed desktop app: the local row always offers Update,
which checks for and installs a newer release. Someone changing or reviewing the local row's Update could cite R-8E43S
to remove or forbid that action.

CONTRACT/hosts-connection.md:30-31 (R-8E43S summary): 'The panel never installs or updates a supervisor on the helm's
own machine; with none answering, the local row tells the user to quit Farhelm and open it again.' Its detail section
(hosts-connection.md, '### R-8E43S') only speaks of installing ('the panel never builds a second installation beside the
app's'). The rule's old source, frozen spec-lore/frozen/SPEC.md lines 275-292 (P0029.6, per `spec-for --old R-8E43S`),
says only 'What the panel does NOT do on the helm's own machine is install one.' The migrated summary added 'or
updates'. CONTRACT/hosts-ui.md R-TSR6T (summary and detail, from P0296.10 at frozen spec-lore/frozen/SPEC.md 3195-3229):
'The helm's own machine is not updated from the panel ... Exception: in the installed desktop app the local row always
offers Update, and choosing it checks for a newer release and installs it (the app-updates part)', pinned by test
crates/gui/farhelm-gui/src/hosts/offers/tests.rs::in_the_desktop_app_the_local_hosts_update_checks_for_a_release. After
that update the app replaces its own outdated supervisor (R-V1563 in crates/farhelm-desktop/CONTRACT.md), so the panel's
local Update does lead to an updated local supervisor. The two summaries cannot both be followed literally. Fix: make
R-8E43S's summary say only what P0029.6 said (the panel never installs a supervisor there) and point at R-TSR6T for
updates, or name the desktop-app exception. Verified by reading both rules at the tip and the frozen source text; no
code change needed.

Reviewer's suggested bucket: other (spec wording contradiction; no security or data-loss consequence).

Confidence: confirmed.

proposed_drop: none.

possible_cover: none.

### R-X43PM's summary drops the 'owned by another helm' condition, so on its own it says every Add of a supervisor without an install identity is refused.

Reviewer record `p06/f2` (finding); location: CONTRACT/hosts-connection.md:107.

Reviewer's TLDR: The hosts-connection part says, as a standalone rule, that adding a host whose supervisor reports no
install identity is refused, for users and agents alike. Farhelm actually refuses that only when another Farhelm already
manages the host, since then Take over is impossible. A host running an older or protocol-skewed supervisor that reports
no identity is added normally. Someone working from the rule could add a refusal that blocks adding older hosts, or
report the normal Add as a bug.

CONTRACT/hosts-connection.md:107-108 (summary): 'R-X43PM: Adding a host whose supervisor reports no install identity is
refused, for users and agents alike, explaining why takeover is unavailable.' The detail section
(hosts-connection.md:485-488) is empty apart from enforced_by and adds no condition. The only test,
crates/farhelm-helm/src/provisioning.rs:5623 a_new_owned_host_without_install_identity_explains_the_refusal, covers only
a host another helm owns (report_supervisor_owner, message 'Another Farhelm (ab12) manages this host. Farhelm cannot
take it over because the host reported no install identity.'). Other rules expect unowned identity-less hosts to be
added: crates/farhelm-helm/src/provisioning/CONTRACT.md R-DMXPN ('On protocol skew, Add registers the host as discovered
with an unknown identity'), and notifications-notices R-FG2Z5 ('An older supervisor that does not identify its
installation counts toward the merged fleet'). The old source (frozen spec-lore/frozen/SPEC.md 489-496, P0048.4) put the
sentence inside the Take over paragraph, which supplied the 'owned elsewhere' context; once split out as its own summary
line, that context is lost. Fix: say 'Adding a host another helm owns whose supervisor reports no install identity is
refused ...', or fill the detail with the condition and point the summary at it.

Reviewer's suggested bucket: other (wording; the code is right, and the misreading leads to a usability regression at
worst, not to a security or data-loss mistake).

Confidence: confirmed (rule text, test and sibling rules read at the tip).

proposed_drop: none.

possible_cover: none.

### R-ESBSE's summary line omits the moved-on exception its detail and the code apply.

Reviewer record `p07/f1` (finding); location: CONTRACT/templates-quick-launch.md:40-41 (summary), R-ESBSE detail.

Reviewer's TLDR: Someone reading only the rule list would think a template shortcut that removes the launcher control
you were on always sends focus to the launcher's search box. In fact it does so only if you have not pressed a key or
clicked since pressing the shortcut; otherwise focus goes to the nearest remaining launcher control. A developer
following the summary would move focus after the user moved on, which the focus rulebook forbids.

At the tip, CONTRACT/templates-quick-launch.md summary R-ESBSE reads 'Applying by shortcut to the open launcher leaves
focus and search text alone while the focused control survives; when the edits remove it, focus returns to the
launcher's search.' The detail section reads '... focus returns to the launcher's search, so typing continues there,
unless the user pressed a key or clicked first (R-8E0C9); it never leaves the launcher.' The code matches the detail:
crates/gui/farhelm-gui/src/launcher/view.rs Launcher::apply_batch takes `Mark::take(cx)` at the press, and apply_now
calls `focus::recover_in_layer_to(&self.search.focus_handle(cx), &chosen, window, cx)`, which the focus coordinator
honours only while the user has not moved on (R-RW94D, focus/CONTRACT.md). The press can be separated from the
application by the catalog read (waiting_batches), so the exception is reachable in shipped code.
.agents/spec-compliance-review.md 'Spec edits' requires a summary line to be conservative on its own: a summary-only
reader must never break the rule, and an exception that reverses the line's outcome must be named in the line or pointed
to. Fix: append 'unless the user pressed a key or clicked first (R-8E0C9)' or '(moved-on exception in detail)' to the
summary line. Checked against code: launcher/view.rs apply_batch/apply_now at the tip.

Reviewer's suggested bucket: other (spec wording; a reader who also applies R-V4P1S gets it right; no security or data
consequence).

Confidence: confirmed.

proposed_drop: none

possible_cover: none

### R-JF74J contradicts the settled pill placement in R-CST41.

Reviewer record `p07/f3` (finding); location: crates/gui/farhelm-gui/src/layers/CONTRACT.md:477-483 (R-JF74J).

Reviewer's TLDR: A reader of the overlay layer's rules is told the product puts the quick-launch sequence pill over the
terminal area while a session is open, so a contributor could 're-anchor' it there. The product rule decided on
2026-12-08 keeps it centered on the main area (9 px lower on the Mac).

R-JF74J: 'the feature anchors it to the element the product names for the current state (the terminal area, or the main
area with no session open), best one element drawn under the same key in both states, and otherwise shows the pill again
on the new anchor when a session opens or closes.' That parenthetical is P0132.12's wording. At the tip
CONTRACT/templates-quick-launch.md R-CST41 says 'It is centered over the main area; while a session is open it sits 9
pixels lower in the Mac window', spec-lore/HISTORY.md (2026-12-08, R-CST41) records the decision to keep that place,
templates/INTERNALS.md R-SG8P5 says 'anchored to the main pane in every connected state', and
crates/gui/farhelm-gui/src/templates/armed.rs:448-457 lowers by MAC_LOWERED on the main anchor rather than re-anchoring
on the terminal. R-4DGJ9 (root INTERNALS) asks that a changed decision's detailed contracts be reconciled too. Fix:
reword R-JF74J's parenthetical to 'the main area in every connected state (R-CST41)'. Checked against code: armed.rs at
the tip.

Reviewer's suggested bucket: other (spec text; no user-visible consequence today).

Confidence: confirmed.

proposed_drop: none

possible_cover: none

### R-DTKM4 points to a harness list in the global part that does not exist.

Reviewer record `p08/f1` (finding); location: CONTRACT/session-creation.md:196.

Reviewer's TLDR: The session-creation spec says the known agent types are 'Claude Code, Codex and the other harnesses
the global part lists', but the global product part lists no harnesses. A reader looking for the authoritative list of
agent types the Agent tab can start is sent to a file that does not have it.

CONTRACT/session-creation.md:196 (detail of R-DTKM4). The old text (spec-lore/frozen/SPEC.md lines 58-59, unit P0012.1)
said 'Claude Code, Codex, and the other harnesses under Topology'; the migration rewrote 'under Topology' as 'the global
part lists'. CONTRACT/global.md at the tip names no harness besides Claude Code and Codex in its intro paragraph (grep
for Goose/Cursor/OpenCode/Antigravity in CONTRACT/global.md finds nothing). The per-harness list now lives in the
harness parts (CONTRACT/harness-*.md) and agent-integration.md, and R-QD59H in the same file enumerates harnesses
itself. Fix: point to the part that actually holds the list (likely CONTRACT/agent-integration.md or the harness-*
parts), or drop the clause.

Reviewer's suggested bucket: other (documentation cross-reference; no security or data consequence).

Confidence: confirmed.

proposed_drop: none.

possible_cover: none.

### The session-creation part says every refused quick launch gets the bordered alert, but a quick launch refused by its templates shows a plain line.

Reviewer record `p08/l1` (finding); location: CONTRACT/session-creation.md:185.

Reviewer's TLDR: The spec says that in the launcher every refused launch, quick launch included, shows a bordered
warning alert beside Launch starting "Not launched.", and that only a quick launch whose templates or recent setups
could not be read gets a plain warning line. In the app, a quick launch (the lightning shortcut, a number key, a Cmd+J
or quick-switcher pick) whose template does not apply, or names a template that no longer exists, opens New with a plain
warning-coloured line starting "Not launched." by the command field, not the bordered alert. A reader of the spec, or a
reviewer of a styling change, would expect the alert and could flag correct code or 'fix' it toward the wrong rule.

CONTRACT/session-creation.md:185 (R-Q8HQG summary: 'every refused launch shows a bordered warning alert beside the
action, starting "Not launched."') and :703 (detail: 'This covers New, Clone, Replace with and quick launch'); :187
(R-EZ7S8 summary limits the plain line to 'A quick launch that could not be prepared and opened New') and :711 (detail:
'could not be prepared when its templates or the host's recent setups could not be read'). Code:
crates/gui/farhelm-gui/src/templates/dispatch.rs:151 (refused(): a missing exact name or unbound shortcut without a hint
opens New with Note::Refusal(not_launched(..))), dispatch.rs:317 (pick_from_switcher: template_by_name failure ->
Note::Refusal), dispatch.rs:425 (on_the_page: apply_from_store refusal -> Prepared::Show { note:
Note::Refusal(not_launched(..)) }). Note::Refusal is drawn by crates/gui/farhelm-gui/src/launcher/view/search.rs:832-846
(command_notices) as a plain div in warn ink with Role::Status, not the bordered alert built at
launcher/view.rs:2897-2940 (which handles only draft refusals, helm refusals and Note::WakeRefusal). The templates
module's own contract already says this correctly: crates/gui/farhelm-gui/src/templates/CONTRACT.md R-XENXN ('The
refusal ("Not launched." first) is shown below the command field as one plain line in the warning ink, as every template
refusal in the launcher is'). The bordered alert does apply to a quick launch the helm refuses after it was sent
(crates/gui/farhelm-gui/src/launcher/launch.rs:22). So the part contradicts its own implementing module. Fix: narrow
R-Q8HQG to launches refused by the draft check or by the helm, and widen R-EZ7S8 to every quick launch that opened New
without launching (template refusals included), citing R-XENXN.

Reviewer's suggested bucket: other (presentation rule; no security or data consequence).

Confidence: confirmed (source).

proposed_drop: none.

possible_cover: none.

### R-75ND8 lists the accepted gaps under which Restart may lose the conversation, but not the Codex gap 542278a546 added to R-3XDE5 and R-Q6EV7

Reviewer record `p09/f1` (finding); location: CONTRACT/sessions-restart.md:17.

Reviewer's TLDR: The product spec's headline Restart promise says Restart always preserves the conversation except for a
short, apparently complete list of named cases. A second accepted case (a Codex conversation started through MCP or
recorded with an unknown source is never adopted, so Restart resumes the conversation Farhelm last knew) was added to
two sibling rules but not to the headline one. A reader who relies on R-75ND8 believes such a Codex conversation is
preserved by Restart, and a reviewer may flag the accepted behavior as a defect or miss that it is accepted.

CONTRACT/sessions-restart.md:16-18 (summary) and :145-150 (detail) of R-75ND8 say Restart "always preserves the
conversation, except R-KFY26's missing Claude transcript (accepted tracking gaps: R-BPTZ2, R-J0AV3, R-GC9N8; evidence
loss: R-XH7Z4)" and "The accepted tracking gaps under which Restart may resume an earlier conversation or none are
R-BPTZ2, R-J0AV3 and R-GC9N8". 542278a546 edited R-3XDE5 (tip :156-161, "apart from the accepted cases R-BPTZ2, R-J0AV3,
R-GC9N8 and R-WB6GW name") and R-Q6EV7 (summary :70-71 and detail :320-323, "The one accepted exception is Codex
conversations started through MCP or recorded with an unknown source (R-WB6GW)"). R-WB6GW's accepted gap
(CONTRACT/harness-codex.md:265-270) says "Restart then resumes the conversation Farhelm last knew, or is not offered" —
exactly a case of Restart resuming an earlier conversation, which R-75ND8's detail claims to enumerate. The fix is to
add R-WB6GW to R-75ND8's summary parenthetical and its detail sentence listing the accepted tracking gaps. Checked for
internal soundness only (no code question).

Reviewer's suggested bucket: other (spec wording inconsistency; the gap is accepted elsewhere and admitted in the
harness part, so it does not lead a reader into a data-loss mistake beyond expecting a Restart to resume the newer Codex
thread).

Confidence: confirmed

proposed_drop: none

possible_cover: none

### R-0H21T's detail contradicts its own summary about where the folder ends up after a failed archive move

Reviewer record `p09/f3` (finding); location: CONTRACT/sessions-delete.md:136-141.

Reviewer's TLDR: The product spec's detail for "archiving never blocks Delete" says that when a checkout cannot be
archived, for reasons that include the move failing, Delete leaves the folder where it is. That is false after a failed
or unreconcilable move: the folder may already be at its archive destination. The rule's summary line and R-74JV4 say
so, and so does the Delete notice. A reader who trusts the detail would expect the folder always at its original path,
and could "fix" the notice back to saying it stayed put. The code's own comment warns that this would send users to an
empty path.

CONTRACT/sessions-delete.md:36-38, the R-0H21T summary, says Delete "leaves the folder (after a failed move, possibly at
its journaled archive destination: R-74JV4)". The detail at :136-141 says: "When the checkout cannot be archived safely,
for any reason (its folder or root not matching what was recorded, the move failing, or the outcome of an earlier move
attempt being impossible to establish), Delete still removes the session, releases the checkout from Farhelm's
management, and leaves the folder where it is." Two of the three reasons it lists are exactly the cases where the folder
may have moved. R-74JV4's detail (:147-153) says "After a failed move the folder may be at its journaled archive
destination, and the notice then names that destination rather than claiming the folder stayed put." The code agrees
with the summary and R-74JV4: crates/farhelm-supervisor/src/service/teardown.rs:780-802 builds the notice's whereabouts
from may_have_moved as "stays where it is", "may be there or at {destination}" or "may be there or in its root's archive
folder", with the comment "telling the user it stayed put would send them to an empty path". The detail sentence was
carried over word for word from the old P0203 (spec-lore/frozen/SPEC.md:2172-2175). The migration added the nuance to
the summary and to R-74JV4 (from I0415.2, per spec-for --old R-74JV4) but left the old absolute claim in R-0H21T's
detail. The summary now says the folder may have moved while the detail says it always stays. Under
.agents/spec-compliance-review.md, "Rule defects", that is a summary/detail contradiction. Fix: change the detail's "and
leaves the folder where it is" to "and leaves the folder in place, or after a failed move possibly at its journaled
archive destination (R-74JV4)". Checked against code (teardown.rs notice construction) and against the old spec.

Reviewer's suggested bucket: other. This is a spec wording contradiction. The shipped notice names every place the
folder can be, so no user is misled. A reader of the detail could only be led to make the notice less accurate, not to
lose data.

Confidence: confirmed

proposed_drop: none

possible_cover: none
