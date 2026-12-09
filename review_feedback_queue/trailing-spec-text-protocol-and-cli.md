# Spec text errors in the protocol, launch vocabulary and CLI specs

Reviewed commit: 0707b8918569d7e6cbfe7be26310413179fc1784

## TLDR

Spec text only. These protocol, launch-vocabulary and CLI rules say something false: R-FTXSA says every `farhelm spawn`
waits for the user, though the host's no-ask setting waives the card; R-7GRHV promises a permanent refusal for clients
that cannot show grids, with no mechanism behind it; R-DT3KE says the release build mark does one thing, while it also
drives an unspecified build-info check; and several counts and pointers are stale.

## Details

Bucket: `other`. From the trailing review of `b2d540a8..0707b891` (run bfc60e63-3574-41fe-ad2f-3f5afa0bed46). The 7
sections below are the reviewers' records, copied from their findings logs; line numbers are against the reviewed commit
each names (the tip above unless a section says otherwise).

NOTE: Bare mentions of the old root specs in the copied records are spelled here as their frozen copies' paths
(`spec-lore/frozen/SPEC.md`, `spec-lore/frozen/SPEC_impl.md`), which the repository's spec checker requires; nothing
else in them was changed.

### The agent CLI contract's R-FTXSA claims every spawn waits for the user, which the approvals part's waivers contradict.

Reviewer record `m14/f1` (finding); location: crates/farhelm/src/agent/CONTRACT.md:79.

Reviewer's TLDR: A reader of the agent CLI contract is told that `farhelm spawn --inherit-agent` needs the helm "because
every spawn waits for the user". That is not true today: on a host whose "Run farhelm commands from this host without
asking" setting is on, an agent's spawn goes through without any approval card. A reader relying on this line would
believe inherited spawns always get a human look, overstating the consent protection.

crates/farhelm/src/agent/CONTRACT.md summary line R-FTXSA ("`farhelm spawn --inherit-agent` needs the helm, because
every spawn waits for the user") and its detail section (only enforced_by). The text was carried verbatim from the old
spec-lore/frozen/SPEC_impl.md unit I0838.12 (spec-lore/frozen/SPEC_impl.md lines 9389-9414:
"`farhelm spawn --inherit-agent` no longer works without the helm, because every spawn now waits for the user"), so the
migration is faithful, but the rationale is false against the current product part: CONTRACT/agent-cli-approvals.md
R-RS4TZ lists exceptions (R-M77NW: a host whose no-ask setting is on is not asked about for commands; R-050NV same-host
session actions), and CONTRACT/agent-cli-core.md R-PHYNF says spawn "asks the user first unless a permission waives the
card (R-RS4TZ)". The obligation (inherited spawn is refused without a connected helm) is right; only the stated reason
overreaches. Fix: reword to "needs the helm, because every spawn is decided by the owning helm (approval or its waiver,
R-RS4TZ)". Checked against rule text only; the obligation itself is enforced by
crates/farhelm-helm/src/agent_requests.rs::an_inherited_spawn_is_carded_and_held_to_the_yolo_rule, not read.

Reviewer's suggested bucket: other. It is a rationale clause in a module contract; the governing product rules state the
waiver explicitly, so it is unlikely to lead to a security mistake on its own. Would be high only if someone designed a
guard around "every spawn is carded".

Confidence: confirmed (text comparison).

proposed_drop: none

possible_cover: none known

### Two migrated rules disagree on whether an attach can tell a non-grid client apart, and the refusal one of them promises has no mechanism

Reviewer record `m13/f6` (finding); location: crates/farhelm-supervisor/src/hosts/CONTRACT.md:911.

Reviewer's TLDR: No user-visible effect today. The supervisor's spec promises that a client that cannot show grids is
refused for good with an invalid-request error, but the protocol spec says an attach says nothing about stream kind, and
the supervisor has no such check. A developer adding a non-grid client (a CLI viewer, say) would rely on a refusal that
does not happen; it would be handed a grid stream it cannot read.

- crates/farhelm-proto/src/grid/CONTRACT.md, ### R-HJEGZ (line 64): "Since every attachment carries a grid stream,
  `Attach`, `Attached` and the client's terminal socket say nothing about stream kind". So the attach request carries no
  capability from which a supervisor could decide the client cannot show grids.
- crates/farhelm-supervisor/src/hosts/CONTRACT.md, summary line 246 and ### R-7GRHV (line 911): "An attach is refused,
  permanently (not as a retryable condition), with `InvalidRequest`, for a client that cannot show grids." enforced_by
  names only the positive test (a_grid_client_attaches_a_host_agent_and_types_into_it) and review.
- Code: the attach handler (crates/farhelm-supervisor/src/service/handlers.rs about 1640-1750) refuses with
  InvalidRequest only for a zero size, a reserved or busy channel, and an over-cap lease; the only other refusal before
  the stream is `host_attach_refusal`, which answers Unavailable for a host that cannot be read. Nothing inspects the
  client. Every peer shares PROTOCOL_VERSION exactly, so every client today is the helm's grid client and the rule's
  case cannot arise.
- Origin: the old spec-lore/frozen/SPEC_impl.md sentence predates the window and was already without a mechanism once
  raw streams were removed; the migration kept it as its own rule rather than dropping it, so the two rules now sit side
  by side in the tree.
- Fix: drop R-7GRHV (or reduce it to "every attachment is a grid stream, R-HJEGZ"), or, if a refusal is wanted, give the
  attach a capability and say so in R-HJEGZ.

Reviewer's suggested bucket: other (spec contradiction, no runtime harm).

Confidence: confirmed from source.

proposed_drop: none

possible_cover: the group reviewing the supervisor hosts module specs may also record R-7GRHV; this record is from the
R-HJEGZ side.

### The release build mark does more than R-DT3KE admits, and its second job has no rule

Reviewer record `m14/f2` (finding); location: packaging/CONTRACT.md:19.

Reviewer's TLDR: R-DT3KE's summary and detail both say FARHELM_RELEASE_BUILD does one thing (helms default to
downloading payloads). At the tip the mark is also exported as farhelm_helm::RELEASE_BUILD
(crates/farhelm-helm/src/lib.rs:187) and printed by the hidden `farhelm internal build-info`
(crates/farhelm/src/main.rs:1539-1555, 2218-2223), whose doc comment declares its two-line stdout an exact-bytes
contract. sign-sums.yml's step 'Prove the published farhelm is release-shaped' (.github/workflows/sign-sums.yml:274-309)
runs that command and refuses to sign a release whose binary does not print release-build=yes. No module spec names
build-info or this gate.

Truth against code: 'does exactly one thing' is false; the mark has a second observable effect that a release-trust gate
depends on. Manifest/spec honesty: crates/farhelm CONTRACT documents the internal namespace (R-HC5E9) and internal
stdio's exits, but not build-info's output contract, which a workflow owned by releasing (releasing/CONTRACT.md owns
.github/workflows/sign-sums.yml) relies on byte for byte. releasing's rules cover the sums signature but not the
pre-signing release-shape proof. A future change that trusts R-DT3KE (for example, dropping RELEASE_BUILD's re-export as
unused beyond provisioning, or reformatting build-info as diagnostic output) would break or silently weaken the gate
with no rule flagging it. Migration fidelity: the 'does one thing' wording is carried over verbatim from
spec-lore/frozen/SPEC_impl.md:8142-8147, which was already stale once #3863 (f53a9a60d) added the gate; the migration
preserved the inaccuracy rather than introducing it.

Reviewer's suggested bucket: other. Spec soundness on a release-pipeline check; no runtime misbehaviour today, but the
gate guarding against shipping a payload-less helm is unspecified and contradicted.

Confidence: confirmed (code and workflow read at the tip).

proposed_drop: none

possible_cover: none known; queue files not consulted per brief.

### R-PSX9S's detail section adds an obligation (a non-displacing attach refused for another holder is `ErrorKind::TakenOver`, never a message-matched `Conflict`) that its summary line omits

Reviewer record `m13/f3` (finding); location: crates/farhelm-proto/CONTRACT.md:152.

Reviewer's TLDR: A developer reading only the summary of the protocol spec would not learn that a refused non-displacing
terminal attach must be reported with its own error code. Reverting that to a generic conflict recognized by its English
text would bring back the wording-dependent detection protocol 31 removed, and the summary would not warn them.

- Summary (crates/farhelm-proto/CONTRACT.md, Session fields, R-PSX9S): "Every terminal detach carries a DetachCode
  (taken_over, stalled, tab_closed, replaced, other) beside free-text reason; the helm forwards the code in its detached
  notice."
- Detail (### R-PSX9S, about line 472 at tip): "A non-displacing attach refused because another client holds the
  terminal is `ErrorKind::TakenOver`, never a `Conflict` recognized by its message." This is a separate obligation about
  an attach refusal's error kind, not nuance of the detach code; under .agents/spec-compliance-review.md, "Spec edits",
  a detail section may add nuance but never a new obligation.
- The old unit (spec-lore/frozen/SPEC_impl.md lines 2974-2980, I0307.1) states both together, so migration kept the
  obligation but placed it only in the detail. The code honors it
  (crates/farhelm-supervisor/src/service/handlers.rs:1874 refuses with `ErrorKind::TakenOver`;
  crates/farhelm-proto/src/lib.rs:534 and :4289 document it).
- Fix: extend the summary line, e.g. "...; a non-displacing attach refused for another holder is
  `ErrorKind::TakenOver`", or split it into its own rule.

Reviewer's suggested bucket: other (summary/detail defect; code complies).

Confidence: confirmed.

proposed_drop: none

possible_cover: none known

Revision: location corrected to the summary line, 152.

### R-MV2BV points at a compatibility re-export instead of where the recipe vocabulary lives

Reviewer record `m13/f5` (finding); location: crates/farhelm-proto/CONTRACT.md:586.

Reviewer's TLDR: No user-visible effect. A developer told by the protocol spec that the shared recipe types live in the
Tensorlake module would look in a four-line file that only re-exports them; the real definitions and validation are in
the provider-neutral recipes module, which also serves container (Podman) recipes.

- crates/farhelm-proto/CONTRACT.md, ### R-MV2BV (line 586 at tip): "The types live in
  `farhelm_proto::tensorlake::recipes`."
- crates/farhelm-proto/src/tensorlake/recipes.rs is 4 lines: "Compatibility path for the shared environment recipe
  catalog. ... pub use crate::recipes::*;". The types and `check_recipe` are in crates/farhelm-proto/src/recipes.rs (851
  lines; `RecipeBase` at about line 77), declared in lib.rs:160-161 as "The shared environment recipe catalog and
  validation." The manifest itself claims `crates/farhelm-proto/src/recipes.rs` ([[owns]]), so the rule text and the
  manifest disagree.
- The old root spec likely predates the move to a provider-neutral module (Podman recipes); the migration carried the
  old path. Fix: say `farhelm_proto::recipes` (with `tensorlake::recipes` kept as a compatibility path).

Reviewer's suggested bucket: other (stale mechanism in a spec rule).

Confidence: confirmed.

proposed_drop: none

possible_cover: none known

Revision: location corrected to line 586.

### R-EC7RJ counts five reserved placeholders; the shared list has six

Reviewer record `m13/f7` (finding); location: crates/farhelm-proto/src/launch/CONTRACT.md:108.

Reviewer's TLDR: No user-visible effect. The launch spec says custom permission words may not be any of five reserved
placeholders; the code refuses six, the sixth being the Antigravity trusted-folder marker. A developer reading the spec
to see which words a user may not type, or writing a second check from it, would leave that marker out.

- crates/farhelm-proto/src/launch/CONTRACT.md, summary line 108 (R-EC7RJ): "The compiler refuses the five reserved
  supervisor placeholders as whole custom words". The detail section (### R-EC7RJ, line 293) adds no list.
- Code: crates/farhelm-proto/src/session_launch.rs:55-62, `RESERVED_PLACEHOLDERS` holds six markers: CWD, CONVERSATION,
  FARHELM_ARGS, CODEX_TRUSTED_CWD, CODEX_UNTRUSTED_CWD and ANTIGRAVITY_TRUSTED_CWD. The helm's custom-word check
  (crates/farhelm-helm/src/launches.rs:1176) calls `is_reserved_placeholder`, so all six are refused.
- History: the sixth marker came with cd2b5b0f1 (2026-11-20, "feat: show antigravity workspace trust as waiting
  (#4349)"), before this review's base; the old spec-lore/frozen/SPEC_impl.md sentence already said "all five" and was
  stale then. The migration copied the count rather than checking it, so a rule new in this window is false at the tip.
- Fix: drop the count ("the reserved supervisor placeholders, `RESERVED_PLACEHOLDERS`") so the next marker cannot make
  it stale again.

Reviewer's suggested bucket: other (stale number in a spec rule; the code shares one list, so no behavior drifted).

Confidence: confirmed from source.

proposed_drop: none

possible_cover: none known

### R-GC02T describes the hello's length caps as covering its only two free-text fields; the hello has grown more, and the rule no longer says which are capped

Reviewer record `m13/f8` (finding); location: crates/farhelm-proto/CONTRACT.md:87.

Reviewer's TLDR: No user-visible effect. The protocol spec says the connection hello has two free-text fields, the build
version and the host identity, each capped at 256 bytes. The hello now also carries a helm's ownership claim (expected
host identity, take-over revision), a refusing supervisor's owner revision, and a spawned peer's session credential, all
retained text with caps of their own, plus an uncapped role. A developer adding a hello field and reading the rule as
the complete list of what needs a cap would see nothing to update.

- crates/farhelm-proto/CONTRACT.md summary line 87 (R-GC02T): "The hello's two free-text fields are capped at 256 bytes
  each at handshake decode; over-long is refused, never truncated, and only length (never shape) is checked." Detail
  (### R-GC02T, line 244): "The two free-text fields are the build version and the host identity."
- Code: crates/farhelm-proto/src/io.rs `read_hello` (about lines 494-553) caps build_version and host_identity at 256
  (MAX_BUILD_VERSION_BYTES, MAX_HOST_IDENTITY_BYTES), and also caps auth.session_id (MAX_SESSION_ID_BYTES), auth.token
  (128, MAX_SESSION_AUTH_TOKEN_BYTES), helm.expected_host_identity, helm.take_over and helm_owner_refusal.owner_revision
  (256 each). helm.identity.id and the tags are checked for shape (64 hex digits; a 4-character tag). `role` is free
  text and uncapped; that is consistent with the rule's reason, because neither side retains it (farhelm-helm
  client.rs:627-629; the supervisor only writes it).
- History: the helm ownership fields came with 30948bf9a (2026-11-19, "feat: remember which helm manages a host
  (#4187)"), before this review's base; the old spec-lore/frozen/SPEC_impl.md sentence was already stale, and the
  migration copied it.
- Fix: say that every retained text field of the hello has a length cap checked at decode (naming the 256-byte ones and
  the token's 128), rather than counting two.

Reviewer's suggested bucket: other (stale enumeration in a spec rule; no field is missing its cap today).

Confidence: confirmed from source.

proposed_drop: none

possible_cover: none known
