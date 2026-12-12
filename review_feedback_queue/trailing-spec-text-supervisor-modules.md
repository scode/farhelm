# Spec text errors in the supervisor's module specs

Reviewed commit: 0707b8918569d7e6cbfe7be26310413179fc1784

## TLDR

Spec text only; the code is right or the behavior is decided elsewhere. These supervisor module rules say something
false or incomplete. Among them: the state directory list omits the credential files (R-A9FF3), the seal request's
summary claims a helm-only admission (R-HGZ4T), the startup cost estimates disagree (R-NCAFY vs R-2BBXB), and several
closed lists miss a case the code has.

## Details

Bucket: `other`. From the trailing review of `b2d540a8..0707b891` (run bfc60e63-3574-41fe-ad2f-3f5afa0bed46). The 14
sections below are the reviewers' records, copied from their findings logs; line numbers are against the reviewed commit
each names (the tip above unless a section says otherwise).

NOTE: Bare mentions of the old root specs in the copied records are spelled here as their frozen copies' paths
(`spec-lore/frozen/SPEC.md`, `spec-lore/frozen/SPEC_impl.md`), which the repository's spec checker requires. The
citation of the Spec edits paragraph names its enclosing heading.

### R-A9FF3's 'what the state directory holds' list is presented as complete but omits many current entries, including the two credential files

Reviewer record `m09/f4` (finding); location: crates/farhelm-supervisor/INTERNALS.md:8.

Reviewer's TLDR: The supervisor's spec claims to list everything Farhelm keeps in a host's supervisor state directory,
with the permissions each entry must have. The list leaves out, among other things, the file holding the API endpoint
credentials delivered to that host and the file holding its GitHub token, so someone auditing what secrets live on a
host, or changing the directory's layout or permissions, would be told those files do not exist.

crates/farhelm-supervisor/INTERNALS.md, Summary R-A9FF3: "The state directory's entries are listed in detail ...; each
entry's owner documents its contents." Detail (lines 15-30): "Besides `supervisor.sock` (R-55NEN) and the store, the
state directory holds:" tmux.sock/tmux.conf, hosts/, repo-cache/, hook-log/, hook-reports/, launch/ ("one 0600 JSON spec
per launch ... plus a `.status` failure sentinel and an empty `.waypoint`"), then "The modes are constraints". At tip
the code puts more in the state directory, found by `state_dir.join(...)` in crates/farhelm-supervisor/src and
crates/farhelm-common/src:

- `agent-credentials` (farhelm-common/src/recipe_credentials.rs:44; mode 0600 per SHARED/agent-credentials.md R-Q5FB2)
  and `github-token` (farhelm-common/src/github_token.rs:14; R-865TB), both holding secrets;
- `supervisor.lock` (service/core.rs:1480, the state-directory lock);
- `running-version` (app_bundle.rs:27,134; m09's own R-MXG3S, R-271E8);
- `attachments/` (attachments.rs:133);
- `integrations/` (pi_extension.rs:96, the materialized Pi/OMP assets of agent_kind R-TA0BV, R-YT575);
- `spare-builds/` (service/spare_builder.rs:359);
- `container-launch` (container.rs:148);
- `checkout-preparation/` (launch.rs:4055-4056, preparation state). The launch/ entry also misdescribes its own contents
  against other m09 rules: installation R-RNNTW puts the `.held` and `.launched` marks there, and host_launch R-WBJ5C
  puts host launch records (`<id>.tab-<tab id>.host`, and the agent's) there. Migration: `spec-for --old R-A9FF3` maps
  it to spec-lore/frozen/SPEC_impl.md I0460.3 (lines 5238-5257), which began "The rest of the state directory:" after a
  separate bullet for attachments (5226-5229) in the same 'Runtime state' unit. The migration recast that tail as a
  standalone list ('Besides supervisor.sock and the store') and the summary as a complete enumeration, dropping
  attachments and not covering entries added since (credential files, running-version, integrations). Per
  `.agents/spec-compliance-review.md`, a summary line must be true on its own; this one is not, and the detail
  contradicts sibling rules in the same group. Fix: either make the list complete (with each entry's mode and owning
  module, notably 0600 for agent-credentials and github-token) or reword the summary and the detail's lead-in as
  'includes, among others' and point to the owning rules.

Reviewer's suggested bucket: other (documentation completeness; the omitted secret files are specified with their own
modes in SHARED/agent-credentials.md and the environments-credentials part, so a reader of the whole tree finds them; it
would rise only if someone used this list as the authority for a permissions or cleanup change, a route not
established).

Confidence: confirmed (spec text, frozen source and code paths read at tip).

proposed_drop: none

possible_cover: none

### The seal request's summary line claims a helm-only admission that neither the detail nor the code provides.

Reviewer record `m12/f6` (finding); location: crates/farhelm-supervisor/src/service/sweep/CONTRACT.md:125.

Reviewer's TLDR: A reader of the sweep contract's summary believes that only the helm can ask a supervisor to delete its
last environment session and seal itself. In fact any local client that connects without a session credential can send
that request: a `farhelm` CLI or another tool on the supervisor's socket gets the same full authority. A reader who
relies on the summary, for example when deciding whether some other local tool could seal an environment by accident,
gets a narrower trust boundary than the one that exists.

crates/farhelm-supervisor/src/service/sweep/CONTRACT.md:125-126 R-HGZ4T summary: 'A user's Delete of an environment
session is `ControlMsg::DeleteSessionOrSeal` (protocol 76), accepted only from the helm's full-authority connection.'
The detail at :387-390 says only 'The helm sends `ControlMsg::DeleteSessionOrSeal` (protocol 76) only over its
full-authority connection; a session-authenticated connection's request is refused like a create.' That describes the
sender's behavior and the restricted refusal; it promises no helm-only check. Code:
crates/farhelm-supervisor/src/service/connection.rs:160-165 says 'An auth-bearing hello enters the restricted session
dispatcher; an ordinary local peer keeps the full-authority path.' The full-authority dispatch at
crates/farhelm-supervisor/src/service/handlers.rs:3023-3025 calls handle_delete_session_or_seal with no check of the
peer being the helm. request_modes.rs:263 classifies it as OwnedDelete like DeleteSession. The cited test
(restricted_dispatch_refuses_an_off_list_message_and_any_create) covers only the session-authenticated refusal. So the
summary says more than the detail and the code. That breaks the charter's requirement that each summary line be true and
conservative with no obligation beyond its detail. Which side is wrong: the text. Local full-authority peers are trusted
equally by design ('an ordinary local peer keeps the full-authority path'), and the detail matches the code. Fix:
summary 'accepted only on a full-authority connection (the helm's); a session-authenticated connection's request is
refused'. Migration origin: the old text (spec-lore/frozen/SPEC_impl.md:6942-6943, unit I0616.1, mapped by
`spec-for --old R-HGZ4T`) says the request is 'sent only by the helm's full-authority connection; a
session-authenticated one is refused like a create'. That is a statement about the sender, carried faithfully into
R-HGZ4T's detail. The new summary rewrote it as 'accepted only from the helm's full-authority connection', an admission
promise the old text never made. So the overstatement was introduced by the migration's summary wording in
db2a15b04cea6e4b048e0123a694f93e2ca3be61, and the obligation was narrowed in the summary without a recorded decision.

Reviewer's suggested bucket: other. The overstatement is about which trusted local clients may send the request; every
full-authority peer already has the same authority over Delete and the rest. Session-credentialed agents are refused as
the summary implies, so it cannot lead a reader to expose the seal to agent sessions. Not highest.

Confidence: confirmed (summary, detail and the dispatch path read at the tip).

proposed_drop: none

possible_cover: none

### R-CMP9H names the OMP launch-provenance columns as the only ones a resuming restart clears, but the shared reporting-process pin (column codex_report_pin) clears as well.

Reviewer record `c07/f1` (finding); location: crates/farhelm-supervisor/src/service/core/CONTRACT.md:78.

Reviewer's TLDR: A reader of the supervisor core contract would believe a Restart that resumes keeps every
capture-related column except OMP's reporter asset and launch program. In fact the process pin that decides which
process may report for a launch is also dropped at every relaunch, and per R-9KS5Z that column serves every pinned kind
(Claude, Codex, Muse, Grok, Antigravity, custom agents), not only Codex. A reader relying on the rule (for example when
reasoning about whether a resumed Claude run's first report can come from a different process than before) gets the
wrong picture.

crates/farhelm-supervisor/src/service/core/CONTRACT.md:78-79 at the tip reads 'Ordinary restarts that resume keep the
captured identity, its source and its ownership version; only the OMP launch-provenance columns clear (a fresh Claude
start clears the capture too, R-XV9Y4).' Its detail (same file, '### R-CMP9H', about line 264) gives only 'the OMP
provenance columns describe the launch, not the conversation'. The generation-opening transaction in
crates/farhelm-supervisor/src/store.rs:4926-4943 (begin_relaunch_named) sets omp_reporter_asset = NULL,
omp_launch_program = NULL and also codex_report_pin = NULL (plus launch_hooked, persistent_hook_setup and
launch_boot_ended, which are not provenance). crates/farhelm-supervisor/src/service/core/INTERNALS.md R-9KS5Z says the
shared ReportPin lives in codex_report_pin and serves every pinned kind; R-7YANS (same file) already says relaunch
clears the Muse pin and an abort does not restore it. The store's comment above the UPDATE (store.rs:4922-4925, 'The
Codex pin and OMP launch-provenance columns clear') and abort_relaunch's docstring (store.rs about 4988: 'The Codex
reporting-process pin, OMP reporter asset and launch program stay cleared') both name the pin, though by its historical
Codex name. So the code's intent is clear and consistent with R-7YANS; the R-CMP9H line is what is incomplete (and the
two store comments undersell the pin's scope by calling it Codex's). Fix: say 'only the launch-provenance columns (the
shared report pin and OMP's reporter asset and launch program) clear', extend the detail's Why, and optionally say 'the
shared report pin' in the two store comments. Verify by reading the UPDATE statement in begin_relaunch_named and
R-9KS5Z.

Reviewer's suggested bucket: other (spec wording; the code is consistent with its own comments, R-7YANS and the evident
intent).

Confidence: confirmed.

proposed_drop: none.

possible_cover: none known; the commissioner may know of a broader spec-accuracy item for R-CMP9H.

### R-FMHBT's summary line overstates which existing Codex sessions are moved off Codex's shared background server

Reviewer record `m09/f2` (finding); location: crates/farhelm-supervisor/src/agent_kind/CONTRACT.md:92.

Reviewer's TLDR: The spec's one-line summary tells a reader that every existing Codex session stops using Codex's shared
background server at its next start, restart or resume. Sessions created before launch kinds (legacy sessions) never get
that protection, so a reader relying on the summary would wrongly believe those sessions can no longer end up running
commands in a shared server that may carry another session's Farhelm credential.

crates/farhelm-supervisor/src/agent_kind/CONTRACT.md, Summary, R-FMHBT: "Every spawn re-expands the stored
`{farhelm_args}`, so an existing Codex session gains `--no-daemon` at its next start, restart or resume; a running
process keeps its old command." The detail section narrows it ("This covers an agent session and a command session that
declared Codex."), and the agent_kind INTERNALS R-89EZQ "Known gap" says the flag is absent from `hook_argv` and from
the frozen legacy injection, so a legacy session can still use the shared server when hooks are off or its injection is
skipped. Part harness-codex R-RA9ED also names the legacy exception. The old text (spec-lore/frozen/SPEC_impl.md around
line 4757, unit I0448.6, the only source `spec-for --old R-FMHBT` names) said "an existing agent or declared-Codex
command session gains the flag", which excluded legacy sessions by construction; the migrated summary dropped that
qualifier, widening the promise. Per `.agents/spec-compliance-review.md`, "Checks beyond the verdicts" (Spec edits), a
summary line must be true and conservative on its own, and a detail may add nuance but the summary must not promise more
than holds. R-ZW5KV's own rationale explains why it matters: a shared Codex server keeps the environment of the client
that started it, "possibly another session's FARHELM_SESSION_ID and FARHELM_SESSION_TOKEN". Fix: restore the qualifier
in the summary, e.g. "an existing agent or declared-Codex command session (not a legacy session, R-89EZQ) gains ...".

Reviewer's suggested bucket: other (documentation imprecision; the product part R-RA9ED and the INTERNALS known gap
state the exception correctly, so a reader of the whole tree is not misled; would be high only if a reader relied on the
summary to judge credential isolation of legacy sessions).

Confidence: confirmed (text compared with the frozen old unit and the sibling rules; synthesis re-check at tip: the
summary is at agent_kind/CONTRACT.md:92-93, the narrowing detail at :172-174, the known gap at
agent_kind/INTERNALS.md:180-186, and code adds --no-daemon only in the {farhelm_args} expansion, agent_kind/mod.rs:1528,
not in hook_argv, so legacy sessions indeed lack it).

proposed_drop: none

possible_cover: none

Revision reason (turn 2): location corrected from the db2a15b04 snapshot line to the tip line; re-verified against tip,
no substantive change.

### R-SSCZG's single exception is incomplete: named starts put a command line in the launch spec that the session row never holds

Reviewer record `m09/f5` (finding); location: crates/farhelm-supervisor/src/launch/INTERNALS.md:84.

Reviewer's TLDR: The launch internals spec says the per-launch file Farhelm writes on a host holds nothing beyond what
the session's database record already holds, except one thing (an agent's initial prompt). A session started on a named
conversation is a second exception: its file holds the command that resumes that specific conversation, which the
database record deliberately never stores. Nothing secret is involved, but the rule is the one that justifies treating
these files as no more sensitive than the database, and it is not exactly true.

crates/farhelm-supervisor/src/launch/INTERNALS.md, R-SSCZG summary (line 47 area) and detail (84-91): "Apart from one
thing, it holds nothing the session's own database row does not already hold ... The exception is an agent-requested
create's initial prompt". At tip a named create runs a transient argv (service/core CONTRACT R-K2W85: "runs the
transient argv while saving the ordinary launch"; detail: "The transient argv is never saved as the session's launch").
service/core.rs:9269 builds the spawn argv from `create_start_argv(&launch, named_start.as_ref(), ...)`, and that argv
is LaunchSpec.argv (launch.rs:160-165). The test service/core.rs:17321-17424
(named_create_retry_retains_transient_argv_and_fingerprint) shows the stored row keeps the ordinary launch and
`captured_conversation: None`, and that a pending retry must be handed the named argv again because SQLite does not hold
it (only the reservation fingerprint binds it). Named Restart with (R-RG0ME) likewise runs a transient target argv not
saved in the row. The helm side treats the raw conversation as deliberately unstored (helm launches CONTRACT R-0BF8P:
"the raw conversation stays out of LaunchSelection, composer history and templates"). Migration: R-SSCZG carries
spec-lore/frozen/SPEC_impl.md I0460.3 (lines 5246-5250) faithfully, and protocol 50's named starts
(spec-lore/frozen/SPEC_impl.md 9509-9524) already existed in the frozen spec, so the inaccuracy is pre-existing, not
introduced by the migration. It is still a false statement at tip in this group's spec. Fix: name the second exception
("... and a named start's or named Restart with's transient argv, which holds the selected conversation"), or reword to
say the spec holds nothing more sensitive than the row.

Reviewer's suggested bucket: other (pre-existing documentation inaccuracy; the extra content is a conversation selector,
not a credential, and the file is 0600 in a 0700 directory and unlinked by the shim on read).

Confidence: confirmed (spec text, core.rs spawn path and its retry test read at tip).

proposed_drop: none

possible_cover: none

### R-QGEBR's 'removal only under the state directory's lock' contradicts stop-terminal-hosts' unlocked socket removal

Reviewer record `m10/l1` (finding); location: crates/farhelm-supervisor/src/hosts/CONTRACT.md (R-QGEBR summary and
detail; R-MF7C8; R-YMW5B); crates/farhelm-supervisor/src/hosts/stop.rs:616.

Reviewer's TLDR: The hosts contract gives two answers about who may delete a terminal host's socket file. One rule says
only the supervisor that holds the state directory's lock, never at the same time as its own host starts. Another rule
says the uninstall and cleanup command `farhelm internal stop-terminal-hosts` deletes leftover socket files of gone
hosts, and a third says that command takes no lock and may run while a supervisor is still running. A reader who trusts
the first rule may build on a guarantee that the shipped command breaks: for example, that no socket file disappears
under a running supervisor between its own checks.

crates/farhelm-supervisor/src/hosts/CONTRACT.md R-QGEBR (summary under Discovery: 'Socket-file removal runs only in the
supervisor holding the state directory's lock, never concurrently with its own spawns there'; detail: the window between
the goneness check and the unlink 'is closed by a precondition, not a mechanism: removal runs only in the supervisor
holding the state directory's lock'). The same file's R-MF7C8 ('a gone host's leftover socket file is removed') and
R-YMW5B ('The command takes no lock, so a supervisor still running there loses its hosts') describe the stop command.
Code: crates/farhelm-supervisor/src/hosts/stop.rs:607-631 (`remove_left_socket`) stats and unlinks through the hosts
directory handle with no lock. The module doc (lines 59-63) says 'no state lock is taken'. The doc on
`remove_left_socket` names the residual race instead ('short of a new host drawing the same random name in between').
The practical risk is small: names are 40 random bits (R-R41GB, R-BXHPM), so a running supervisor's new host would need
to draw the same name in that window. The defect is that R-QGEBR is stated without scope. It sits under Discovery and
presumably means discovery's and the startup reclaim's removals. Fix: scope R-QGEBR's summary and detail to discovery
and the reclaim, and say that stop-terminal-hosts removes without the lock and relies on the random names (or point to
R-MF7C8/R-YMW5B). Verify by reading the three rules and stop.rs:607-631.

Reviewer's suggested bucket: other (spec contradiction; the residual race needs a 40-bit name collision, so no
established data-loss route).

Confidence: confirmed (both texts and the unlocked unlink at the tip).

Revision (synthesis turn): migration check. In the frozen source (spec-lore/frozen/SPEC_impl.md lines 1857-1887, unit
I0249, via scripts/spec-for --old R-QGEBR) the lock sentence sits inside the registry discovery paragraph about 'The
removal' of gone sockets found by the scan, so its scope was clear from context. The migration lifted it into a
standalone rule (CONTRACT.md:145 summary, 478-484 detail) whose summary names no scope, which is what produces the
contradiction with R-MF7C8/R-YMW5B. Rechecked at the tip: CONTRACT.md:145, 163, 171, 478-484 and stop.rs
remove_left_socket unchanged.

Revision (discovery turn 3): the same unscoped reading affects two neighbouring rules in the Discovery block, so the fix
should scope all three. R-T7MEZ (CONTRACT.md:143-144 summary, 465-476 detail: 'Only gone sockets' files may be removed,
and removal re-judges goneness and the file's identity at the moment of removal') is not what stop-terminal-hosts does:
stop.rs:616-631 remove_left_socket, called at stop.rs:502 once a host counts as Stopped (R-SCC4F), checks only that the
name is still a socket (statat SYMLINK_NOFOLLOW) and unlinks; it does not re-run the refusal-window/process-search
goneness test at the moment of removal and does not compare the file's device/inode with what was listed. Its doc
accepts the residual case ('short of a new host drawing the same random name in between'). R-3CPK9 (CONTRACT.md:146,
486-490: 'When to remove gone sockets is the startup reclaim's policy, not discovery's') also reads as excluding the
stop command's own removal policy (R-MF7C8). Fix: open the block with a scope ('Within a running supervisor ...') or
name stop-terminal-hosts as the exception in R-T7MEZ, R-QGEBR and R-3CPK9. Bucket and confidence unchanged (other;
confirmed).

proposed_drop: none

possible_cover: none known

### R-F8MHP's 'recursive deletion lives only in the trash module' is false for the repository-cache sweep

Reviewer record `m10/l2` (finding); location: crates/farhelm-supervisor/src/checkouts/trash/INTERNALS.md (R-F8MHP);
crates/farhelm-supervisor/src/repo_cache.rs:366-369.

Reviewer's TLDR: A reader of the trash internals is told that all recursive deletion in managed checkouts goes through
the trash module's confined remover. It does not. The startup sweep of the per-host repository cache (also part of
managed checkouts) deletes cache directories with the standard library's recursive delete. Someone auditing where
Farhelm can recursively delete user-adjacent data, or someone changing that sweep, would skip a real deletion path.

crates/farhelm-supervisor/src/checkouts/trash/INTERNALS.md R-F8MHP summary: 'Recursive deletion lives only in the trash
module, so the checkout registry keeps its rule of never removing recursively.' The detail is narrower: 'so that the
checkout registry (`working_copies`) keeps its rule of never removing recursively'.
crates/farhelm-supervisor/src/repo_cache.rs:366-369 (`remove_if_present`) calls `std::fs::remove_dir_all` on unselected
cache generations, legacy trash and evicted caches under <state_dir>/repo-cache. repo_cache.rs is owned by the checkouts
module (checkouts/CONTRACT.md [[owns]]), and checkouts/INTERNALS.md R-PVFKG admits the sweep 'recursively removes real
directories'. The path is under the supervisor's state directory and the call does not follow a symlink in the slot, so
no user checkout data is at stake. Spare cleanup, by contrast, does use the trash's confined remover (repo_cache.rs:10,
spare_checkouts.rs). Fix: change the summary to match the detail, for example 'Recursive deletion of checkouts and
archives lives only in the trash module, so the checkout registry never removes recursively', or name the cache sweep as
the other recursive remover. Verify by grepping remove_dir_all in crates/farhelm-supervisor/src.

Reviewer's suggested bucket: other (summary overstates a structural fact; the extra remover works under the private
state directory without following slot symlinks, so no data-loss route).

Confidence: confirmed.

Revision: migration check. The frozen source (spec-lore/frozen/SPEC_impl.md lines 4071-4087, unit I0419, reached through
scripts/spec-for --old R-SSM0S) says 'Recursive deletion lives in this module, preserving working_copies'
no-recursive-removal rule'; it has no 'only'. The migration strengthened the wording into the overstatement, so the fix
is to restore the old scope.

proposed_drop: none

possible_cover: none known

### R-JT6BN's list of outright rename refusals omits the too-long-path refusal the code rolls back

Reviewer record `m10/f5` (finding); location: crates/farhelm-supervisor/src/checkouts/CONTRACT.md:106-107,257-267;
crates/farhelm-supervisor/src/working_copies.rs:1920-1950,2018-2024.

Reviewer's TLDR: When Delete archives a managed checkout and the move fails, the spec says which failures count as
'nothing moved' (the checkout stays where it is with a notice and its archive record is rolled back) and says every
other failure keeps the record as 'may have moved'. The code has one more 'nothing moved' case, a path too long to
archive, which the spec's catch-all puts on the other side. A reader trusting the spec would expect such a checkout to
stay journaled and keep blocking Restart and new sessions in the folder until recovery, and would misjudge a change to
either list.

crates/farhelm-supervisor/src/checkouts/CONTRACT.md:106-107 (R-JT6BN summary): 'A rename the filesystem refuses outright
rolls the journal back and leaves the checkout in place with a notice; any other rename error keeps the journal.' Detail
at :259-260: 'an outright refusal is no support for a no-replace rename (as on NFS, CIFS and some FUSE mounts), or a
cross-device, permission or read-only refusal; it moves nothing.' Code: working_copies.rs:1934-1950
`rename_refused_without_moving` lists ENAMETOOLONG first, with EINVAL, ENOSYS, ENOTSUP, EOPNOTSUPP, EXDEV, EACCES,
EPERM, EROFS, and its doc (1928-1931) names 'the destination path is too long to resolve (ENAMETOOLONG, for a checkout
admitted before admission reserved room for the archive suffix)'. working_copies.rs:2018-2024 unjournals on any of them.
checkout_trash.rs:878 uses the same set for trash retirement. The frozen source (spec-lore/frozen/SPEC_impl.md lines
4025-4033, unit I0414, via spec-for --old R-JT6BN) has the same four-category list, so the gap predates the migration.
The code's choice is safe (a too-long name fails path resolution before anything moves); the spec is what is wrong. Fix:
add 'or a destination path too long to resolve (a checkout admitted before admission reserved room for the archive
suffix)' to R-JT6BN's detail, and keep the summary's catch-all. Verify by reading the two places above.

Reviewer's suggested bucket: other (spec omission in a data-handling rule; the code's extra case moves nothing, so no
data-loss route; not highest because the misreading errs toward keeping the journal).

Confidence: confirmed.

proposed_drop: none (pre-existing in the frozen text; it is still a false rule at the tip)

possible_cover: none known

### R-0FP2B states a stale schema version as if current.

Reviewer record `m11/f1` (finding); location: crates/farhelm-supervisor/src/service/CONTRACT.md:99.

Reviewer's TLDR: A reader of the supervisor protocol server's spec is told the supervisor database is version 36. It is
version 40 at the tip. The old spec said version 36 was the schema step that added the owner record, and the migrated
sentence lost that meaning.

crates/farhelm-supervisor/src/service/CONTRACT.md:99 reads "R-0FP2B: The supervisor database (version 36) holds the
owner record, left empty on upgrade". The source unit is I0329.3 (spec-lore/frozen/SPEC_impl.md:3139): "Version 36 of
the supervisor database adds the owner record, left empty on upgrade." At the tip, crates/farhelm-proto/src/lib.rs:287
has SUPERVISOR_SCHEMA_VERSION = 40, and the store CONTRACT already names schema 39 (R-78B0E). The detail section
(line 187) adds nothing. The parenthetical now reads as a current fact, and it goes staler with every schema step. The
obligation itself survived the migration: the owner record is stored, left empty on upgrade, and never populated by
probes. Fix: reword to "Schema 36 added the owner record ...", or drop the number.

Reviewer's suggested bucket: other (a documentation inaccuracy with no security or data-loss consequence).

Confidence: confirmed.

proposed_drop: none.

possible_cover: none.

### Two rules in the same module give different worst-case costs for the same settle-a-launch-record fence.

Reviewer record `m12/f2` (finding); location: crates/farhelm-supervisor/src/service/core/host_handover/INTERNALS.md:237.

Reviewer's TLDR: A reader judging how long a supervisor restart can take before it serves, or whether the 60-second
reclaim budget can be outlasted, gets two incompatible numbers for the same step: 'about twenty seconds' in one rule and
'forty seconds' in another.

crates/farhelm-supervisor/src/service/core/host_handover/INTERNALS.md:231-238 R-NCAFY says the record is settled 'as a
retried create settles its own' and that the cost is 'at worst, for a first stage that never finishes, about twenty
seconds (its five-second wait, the verified signal's graces, a forked second stage's five-second wait)'.
crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md:221-223 R-2BBXB says, for the reclaim's settle of
the same kind of record: 'Its fence alone can take 40 seconds.' The code's own arithmetic at
crates/farhelm-supervisor/src/service/core/host_reclaim.rs:172-187 (docs of ORPHAN_RECLAIM_BUDGET) counts the same fence
as: the wait (5 s); the verified signal ('two process-table reads of up to ten seconds each around SIGTERM's and
SIGKILL's five-second graces, up to 30 s'); the forked second stage's wait (5 s); and a connect with its refusal window
(up to 8 s). That is about 40 s for the fence and up to about 48 s with the connect. The verified signal is
crates/farhelm-supervisor/src/hosts/process.rs:470-500 (terminate_process_within: verify_off_worker, SIGTERM, wait
TERMINATE_GRACE, verify_off_worker, SIGKILL, wait KILL_GRACE); each verify_off_worker read is bounded by
PROCESS_SEARCH_DEADLINE = 10 s (:256, :527); TERMINATE_GRACE and KILL_GRACE are 5 s (:46-49); STARTER_WAIT is 5 s
(crates/farhelm-supervisor/src/service/core/host_launch.rs:183). R-NCAFY's twenty seconds omits the process-table read
bounds (and the refusal window), so it is not a worst case.
crates/farhelm-supervisor/src/service/core/host_tabs.rs:88-89 repeats 'about twenty seconds for a first stage that never
finishes'. Fix: make R-NCAFY say 'about twenty seconds, up to about forty when the process-table reads stall' (or cite
R-2BBXB), and align the host_tabs.rs comment.

Reviewer's suggested bucket: other (a cost estimate in spec text; no security or data consequence: the reload's settle
has no budget that would drop work, and the reclaim's budget overrun is accepted in R-S9BVK/R-2BBXB).

Confidence: confirmed for the disagreement between the two rules and with the code docs; the exact worst case depends on
stalled kernel reads.

proposed_drop: none

possible_cover: none

### The host_scan lock rule's list of current scans is incomplete.

Reviewer record `m12/f3` (finding); location: crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md:269.

Reviewer's TLDR: A reader of the host-launch contract learns that the only scan of the terminal-host socket directory in
a running supervisor is the restart reload's. They could change or add a scan elsewhere, or reorder the reclaim,
believing nothing else depends on the lock. The startup reclaim of orphaned hosts also scans that directory under the
same lock.

crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md:264-272 R-JNRMR says the lock 'is held exclusively by
the removal of an ended host's socket file (by a create or by Delete), and by any scan of the socket directory inside a
running supervisor (today `serve`'s reload).' At the tip the startup reclaim also scans the socket directory and takes
the lock exclusively. In crates/farhelm-supervisor/src/service/core/host_reclaim.rs:772-786 scan_for_orphans takes
`let _no_spawns = self.host_scan.write().await;` before HostRegistry::scan. Its module docs (host_reclaim.rs:138) say
the scan and the removal of gone sockets hold `host_scan` exclusively. host_handover INTERNALS R-ZBTJ4 says the same.
Every host_scan use at the tip was listed with grep. Shared holds are the agent and tab spawns: host_launch.rs:562 and
host_tabs.rs:657. Exclusive holds are the socket removal at host_launch.rs:835, the reload's scans (host_handover.rs:607
and host_tabs.rs:1317, passed from core.rs:8213) and the reclaim at host_reclaim.rs:786. So the reclaim is the only
exclusive scan the parenthetical misses. The obligation itself (any scan holds it exclusively) is still true; only the
enumeration is stale. Fix: '(today `serve`'s reload and the startup reclaim, R-ZBTJ4)'. Checked and consistent: R-A0APH
(Delete's record settling does not take host_scan) does not contradict R-JNRMR. Delete's socket removal goes through
`Supervisor::remove_ended_socket` (host_launch.rs:834-837, which takes host_scan exclusively; called from
crates/farhelm-supervisor/src/service/session_hosts.rs:762 and :820), while `settle_launch_record` itself takes no lock.

Reviewer's suggested bucket: other (documentation completeness, with no route to a user-visible failure).

Confidence: confirmed.

proposed_drop: none

possible_cover: none

### The known-gap list of undeletable sessions is shorter than the code's own list.

Reviewer record `m12/f5` (finding); location: crates/farhelm-supervisor/src/service/sweep/CONTRACT.md:311.

Reviewer's TLDR: A reader of the sweep contract's known-gap rule would believe it names every situation in which Delete
keeps refusing until a person intervenes. One such situation is missing: a terminal the restarted supervisor could not
adopt, with no launch record, whose socket is now served by something that is not this session's host. A user stuck in
it finds no documented explanation.

crates/farhelm-supervisor/src/service/sweep/CONTRACT.md:309-314 R-1P2ZG lists the cases: a record that cannot be read or
decoded; a record whose socket serves another terminal's host; a recorded host whose process is not known, whose command
line the verified signal rejects, or that survives SIGKILL; and a recorded host whose child runs but cannot be read to
pin it. The code's module docs at crates/farhelm-supervisor/src/service/session_hosts.rs:98-105 list the same items plus
'and a startup placeholder no record names whose socket is served by anything but a host tagged as this session's'. That
is the behavior R-DMQQK specifies (sweep CONTRACT.md:262-267: 'anything else there keeps the session and is never
signalled'), implemented by settle_unrecorded_placeholder (session_hosts.rs:455-499), which refuses with an error for a
host that does not answer, does not report its Info, carries another session's tag or carries an unreadable tag. R-DMQQK
states the refusal but not that it lasts until a person acts. R-1P2ZG is the rule that admits permanence, and it omits
this case. Fix: add the unrecorded-placeholder case to R-1P2ZG's list, or have R-1P2ZG point at R-DMQQK. A related
nuance is not worth its own finding: session_hosts.rs:68-70 says an unanswering recorded host still gets a sweep root
when a prior runtime pinned its child, which R-JTD92/R-75GZX ('gives the sweep no root') do not mention. The code does
more cleanup than the spec promises, so it is harmless. Migration origin: the old residual list
(spec-lore/frozen/SPEC_impl.md:2279-2285, I0261.18, mapped by spec-for --old R-1P2ZG) already omitted this case, while
the old text right after it (:2286-2291, now R-DMQQK) stated the refusal. The omission predates the migration and was
carried over faithfully.

Reviewer's suggested bucket: other (documentation of an accepted gap; the behavior itself is specified by R-DMQQK and is
the safe one, never signalling an unattributed process).

Confidence: confirmed (spec and code compared at the tip).

proposed_drop: none

possible_cover: none

### The reload's list of reasons a terminal comes back unavailable is incomplete.

Reviewer record `m12/f7` (finding); location: crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md:132.

Reviewer's TLDR: After a supervisor restart, a session whose terminal host says its program is running, but whose
program process cannot be read, comes back as an unavailable terminal that Stop, Restart and a guarded Delete refuse.
The host-handover contract's list of reasons that happens does not name this case. A reader trying to explain such a
session from the spec finds no matching cause.

crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md:130-136 R-6EKEX says 'at reload the causes are no
answer, another protocol version, busy, a tag this build cannot read, a tag naming another launch, a socket directory
that cannot be scanned, or a launch record that cannot be read.' It is phrased as the complete list. In the code,
adoption fails with Unavailability::ChildUnpinned when the host reports a running child whose process cannot be read to
pin its start identity (crates/farhelm-supervisor/src/hosts/terminal.rs:1782-1794; the variant is at :557-560). The
reload turns every adoption failure of that kind into an unavailable handle
(crates/farhelm-supervisor/src/service/core/host_handover.rs:833-836, and :1637-1638 for the readoption path).
ChildUnpinned may pass on its own, so the supervisor adopts the host again later (terminal.rs:600-631, may_pass). The
resulting behavior is what R-6EKEX's summary (:66-68) promises in general terms ('a host that may run but cannot be used
is never treated as gone'), so only the detail's list is short. The sweep contract's R-1P2ZG already names the same
state for Delete ('a recorded host whose child runs but cannot be read to pin it'). Checked and not an omission: a
snapshot this build cannot restore is not a reload adoption cause. Adoption returns before any restore, and the running
runtime then becomes unavailable (terminal.rs:3386-3389), which R-NNGTQ covers. Fix: add 'a host whose child runs but
cannot be read to pin it' to R-6EKEX's list, or turn the list into examples.

Reviewer's suggested bucket: other (documentation completeness; the behavior is the safe one and matches the summary).

Confidence: confirmed (code path read at the tip).

proposed_drop: none

possible_cover: none

### A new session's work-start key is not allocated monotonically, though the status contract's summary says every work-start key is.

Reviewer record `m12/f8` (finding); location: crates/farhelm-supervisor/src/service/status/CONTRACT.md:364.

Reviewer's TLDR: A reader of the status contract believes that, on one supervisor, a later key always sorts after an
earlier one, even across a backward clock step. A newly created session gets a key from its creation time in whole
seconds instead. So until its agent first starts work, a new session can sort below sessions that started work before
it. This happens within the same second, and also for longer after the system clock steps backwards (a time correction,
a resumed VM). A reader relying on the promise would not expect a brand-new session to appear below older ones in the
work-start order.

The summary R-E9Y4G (crates/farhelm-supervisor/src/service/status/CONTRACT.md, summary list) says 'Work-start keys are
epoch milliseconds allocated monotonically per supervisor, seeded from the greatest loaded key; each start reserves
`max(now_ms, previous + 1)`, saturating.' Its detail (:364-370) says the same and gives the reason 'this orders
same-millisecond bursts and survives a backward clock step on one supervisor.' The summary R-5TQY9 (detail :360-362 has
only 'enforced_by: review') says 'A new session's work-start key starts at its creation time in milliseconds.' Code:
Supervisor::reserve_work_start (crates/farhelm-supervisor/src/service/core.rs:15633-15650) implements R-E9Y4G for work
bursts. A new session's key is not reserved there. It is `last_work_started_at: created_at.saturating_mul(1_000)`
(core.rs:11044; also :11200 and :11562), where created_at is whole seconds, and the allocator is only raised to that
value afterwards (core.rs:11609, seed_work_start_allocator, whose docs at :15617-15622 handle only the opposite order: a
burst after a creation). Two consequences, both from source: (1) a session created in the same second as, but after,
another session's work start gets a key up to 999 ms below that start; (2) after a backward clock step, a new session's
key is below every key the allocator issued before the step, so it sorts below those sessions until its own first work
start reserves a key through the allocator. The rules do not contradict each other if 'work-start key' in R-E9Y4G means
only burst keys, but the summary says 'Work-start keys' without that qualification, and R-5TQY9 calls the creation value
'A new session's work-start key'. The bypass is deliberate: core.rs:11605-11609 says 'Creation uses its own timestamp
rather than pretending the sampler observed a work transition. It still raises the allocator floor'. So the text is what
is wrong. Fix: narrow R-E9Y4G's summary and detail to work bursts, and say in R-5TQY9 that a creation key is a plain
clock reading in whole seconds that can sort below earlier bursts, for example after a backward clock step. The
alternative of reserving the creation key through the allocator would change a decided design. The helm reads the key
for ordering (crates/farhelm-helm/src/manager.rs:9188, crates/farhelm-helm/src/aggregate.rs). Migration origin: the same
pairing stood in the old spec. spec-lore/frozen/SPEC_impl.md:4393-4399 (I0437.6 and I0437.8, mapped by spec-for --old
R-E9Y4G and R-5TQY9) says 'allocation is supervisor-local monotonic state ... a start reserves max(now_ms, previous +
1)' and, in the next paragraph, 'New sessions start at their creation time in milliseconds.' So the tension predates the
migration and was carried over faithfully. The new summary's unqualified 'Work-start keys are ... allocated
monotonically' makes it easier to misread. The old text's 'helm's deterministic creation/id/host tie-breakers' break
only equal keys, so they do not reorder the same-second case (keys differ by up to 999 ms) or the backward-step case.

Reviewer's suggested bucket: other (an ordering promise on a display sort; the effect is a new session briefly listed
below older ones, with no data, security or process consequence). It is not 'high' because R-P5TXB already treats the
order as wall-clock approximate across supervisors, and the window ends at the session's first work start.

Confidence: confirmed for the text-versus-code mismatch. Whether the helm's tie-breakers hide the same-second case was
not checked; the backward-step case is not affected by tie-breakers.

proposed_drop: none

possible_cover: none
