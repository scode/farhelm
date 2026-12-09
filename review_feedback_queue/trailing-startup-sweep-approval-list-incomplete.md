# R-7NVTN's lists of approved start-up sweeps and inter-process locks omit ones the module specs require

Reviewed commit: 0707b8918569d7e6cbfe7be26310413179fc1784

## TLDR

The root rule says start-up sweeps for leftovers and inter-process locking each need the maintainer's approval, and
lists the cases approved so far. Module specs for managed checkouts, the trash and the supervisor's host handling
require several sweeps and locks that are not on that list (the repository-cache sweep, spare-claim cleanup, the
reload's ending of superseded agent hosts, among others), and nothing records their approval. A reviewer reading the
list as complete would flag specified behavior as unapproved; one reading the module specs would think the list does not
matter.

## Details

Bucket: `other`. From the trailing review of `b2d540a8..0707b891` (run bfc60e63-3574-41fe-ad2f-3f5afa0bed46). The 3
sections below are the reviewers' records, copied from their findings logs; line numbers are against the reviewed commit
each names (the tip above unless a section says otherwise).

NOTE: Bare mentions of the old root specs in the copied records are spelled here as their frozen copies' paths
(`spec-lore/frozen/SPEC.md`, `spec-lore/frozen/SPEC_impl.md`), which the repository's spec checker requires; nothing
else in them was changed.

### R-7NVTN's lists of approved start-up sweeps and inter-process locking omit sweeps and locks the module specs require.

Reviewer record `s01/f1` (finding); location: INTERNALS.md:436.

Reviewer's TLDR: The root rule says start-up sweeps for leftovers and inter-process locking each need the maintainer's
approval, and lists the cases 'approved so far'. Several start-up sweeps and inter-process locks that module specs
require are not on that list, and no rule or history entry records their approval or says they are grandfathered. A
reviewer who reads R-7NVTN's list as complete would flag them as unapproved; one who reads the module rules would treat
the list as not binding. The two layers disagree about what is allowed, so the rule cannot do its job of stopping new
sweeps and locks without approval.

INTERNALS.md:436-447 (R-7NVTN detail): 'do not add a sweep that reclaims leftovers at a future start-up, and do not add
inter-process locking (lock files, advisory locks, ownership markers or anything else that coordinates between
processes) ... Approved so far, as start-up sweeps: R-AVBFC, R-TTSY5, R-1172X, R-RNNTW; as an ownership marker between
processes: R-5CNBG.' Summary at INTERNALS.md:98-99 says '(approved cases in detail)'.

Start-up sweeps specified at the tip that are not on the list: (a) attachment reconciliation:
crates/farhelm-supervisor/CONTRACT.md:46-47 and crates/farhelm-desktop/INTERNALS.md:211 name it among the supervisor's
startup sweeps; code at crates/farhelm-supervisor/src/attachments.rs:442 `reconcile_at_startup` removes staging files
from crashed uploads, quarantined directories from crashed deletes, and whole session directories whose session is gone.
This is a start-up sweep for crash leftovers in exactly R-7NVTN's sense. (b) R-47P4S/R-PVFKG
(crates/farhelm-supervisor/src/checkouts/INTERNALS.md:46-49): startup sweep of <state_dir>/repo-cache/ that tries each
permanent lock without waiting to tell a cache in use from an abandoned one, which is both a sweep and the lock
machinery R-7NVTN names. (c) R-M3R89 (crates/farhelm-supervisor/src/checkouts/CONTRACT.md:149): 'Startup discards
leftover build artifacts without adopting a job.' (d) The launch-directory startup sweep's removal of launch specs of
sessions that do not exist (crates/farhelm-supervisor/src/launch/INTERNALS.md:96; R-CKFZJ in
crates/farhelm-supervisor/src/service/sweep/CONTRACT.md:79). R-RNNTW approves only that sweep's removal of hold marks.
(e) Arguable: R-151MA (crates/farhelm-supervisor/src/service/core/INTERNALS.md:15), deleting an older build's
<state>/snapshots/ at startup. This is a one-time upgrade cleanup rather than a crash sweep; m11/c5 reads it as no
omission, and I keep it only as a borderline example.

Inter-process locks specified at the tip that are not on the list: R-YHVRD/R-BDJA5
(crates/farhelm-supervisor/src/installation/CONTRACT.md:109-111: every farhelm running from Contents/Versions/<v>/ holds
a shared flock so a deleter can tell an in-use version from an abandoned one); R-B7QRR (the installation lock, an
exclusive flock on ~/Applications, same file :85); R-AGGYF (crates/farhelm/src/uninstall/CONTRACT.md:68 and detail
:211-213: the Linux install-directory pid lock, which 'an installer ... clears ... as stale after a crash'); the
supervisor's and helm's state-directory locks (named in CONTRACT/install-local.md:137 R-KRH2Q and R-TTSY5); and the
repo-cache permanent locks in (b).

History: spec-lore/HISTORY.md:209-238 records the 2026-10-20 rule and points to installation HISTORY for R-1172X
(approved 2026-10-11, before the rule), R-RNNTW and R-5CNBG; host_handover and host_launch HISTORY record R-AVBFC and
R-TTSY5. None records approval or grandfathering for the mechanisms above. The old text
(spec-lore/frozen/SPEC_impl.md:98-107, I0017) had no enumerated list; approvals were scattered as labeled paragraphs
(frozen :124, :144, :8281, :8454), and the migration gathered exactly those into R-7NVTN as 'approved so far'. So the
defect was latent in the old spec, but the enumerated list is new and makes it read as complete. Partial
counter-reading: R-CH45P's detail (INTERNALS.md:420) says 'The next-start case describes cleanup that already exists',
which hints that pre-existing next-start cleanup stands. It says nothing about the locks, though, and R-7NVTN does not
refer to it.

Relation to m12/f4: m12/f4 concerns R-AVBFC itself (the 'one' terminal-host start-up cleanup versus the supervisor's
reload or start-up reclaim of terminal hosts). f1 names none of that; every omission above (a-e and the locks) is beyond
m12/f4. Keep the two apart, or merge with f1 as the umbrella and m12/f4 as one more example.

Verify: grep -rn -i 'startup sweep|flock|lock' over crates/ and CONTRACT/ --include='*.md'; read attachments.rs:410-490;
compare with R-7NVTN's list. Fix (maintainer decides): list the existing sweeps and locks in R-7NVTN with the basis for
each (for example, predating the 2026-10-20 rule), or say that the list covers only explicitly recorded approvals and
that mechanisms specified before the rule stand, and point R-CH45P and R-7NVTN at each other.

Reviewer's suggested bucket: other (spec consistency; neither reading leads to a security or data-loss mistake).

Confidence: confirmed that the list omits these mechanisms, that attachment reconciliation is a crash-leftover start-up
sweep in code, and that no history entry records their approval; likely that they predate the 2026-10-20 rule (not
verified against git history).

proposed_drop: none

possible_cover: m12/f4 overlaps only on R-AVBFC's wording; otherwise none known

### Checkouts and trash specs require startup sweeps that root R-7NVTN's list of approved sweeps leaves out

Reviewer record `m10/f1` (finding); location: INTERNALS.md (R-7NVTN) vs
crates/farhelm-supervisor/src/checkouts/INTERNALS.md (R-47P4S, R-X4J3N),
crates/farhelm-supervisor/src/checkouts/CONTRACT.md (R-M3R89),
crates/farhelm-supervisor/src/checkouts/trash/INTERNALS.md (R-NB8H4).

Reviewer's TLDR: A reader of the specs gets two answers to the same question. The root rule says no startup sweep or
inter-process lock without the maintainer's approval and lists the approved cases. The managed-checkout and trash specs
require several startup sweeps and inter-process locks that the list leaves out: the repository-cache sweep, startup
spare-claim cleanup, discarding leftover spare-build artifacts at startup, and startup recovery of interrupted trash
removals, plus the permanent per-repository cache lock files. A reviewer applying R-7NVTN would call these unapproved.
An agent reading the checkouts rules would not know they bypass it.

Root INTERNALS.md R-7NVTN detail (around line 466 at the tip) ends with 'Approved so far, as start-up sweeps: the
terminal-host startup reclaim (R-AVBFC), the startup retry of failed Restart cleanup ... (R-TTSY5), the installer's
clearing ... (R-1172X), and the startup sweep's removal of an unknown or superseded launch's hold marks (R-RNNTW); as an
ownership marker between processes: the desktop app's supervisor record (R-5CNBG).' The frozen source
(spec-lore/frozen/SPEC_impl.md lines 98-107, unit I0017) has no such list. It forbade adding new sweeps from 2026-10-20
on. The migration added an enumerated list that reads as exhaustive. The tip's module specs require other startup sweeps
and inter-process locking: crates/farhelm-supervisor/src/checkouts/INTERNALS.md R-47P4S (startup sweep of
<state_dir>/repo-cache/ under nonblocking flocks), R-PVFKG and R-Y79FZ (what that sweep removes and evicts), R-X4J3N and
R-RAZEW (startup spare-claim cleanup), and R-VSHMY/R-WJ7CX (permanent per-repository flock files between the supervisor
and preparation shims); checkouts/CONTRACT.md R-M3R89 ('Startup discards leftover build artifacts');
checkouts/trash/INTERNALS.md R-NB8H4 (startup recovery of reserved trash records) and R-5WAA3 (legacy-trash migration
before use). Neither the module histories (spec-lore/crates/farhelm-supervisor/src/checkouts/HISTORY.md and
.../trash/HISTORY.md) nor spec-lore/HISTORY.md records an approval or a grandfathering for these. They probably predate
the 2026-10-20 decision, which only forbade adding new ones. Fix: have R-7NVTN's detail say that the list covers
approvals since 2026-10-20 and that sweeps and locks from before the decision stand (naming the checkouts and trash
ones, or pointing to them). Or add the cases to the list with a spec-lore entry. Either way the module rules stop
reading as violations. Verify: grep R-7NVTN's detail list and the checkouts and trash histories for an approval.

Reviewer's suggested bucket: other (spec consistency; no security or data-loss route: both readings keep existing
behavior or forbid a change, neither deletes anything).

Confidence: confirmed (text of both rules at the tip; the approval record is absent from spec-lore).

proposed_drop: none

possible_cover: none known; the root INTERNALS is outside m10 and another group may report the same list from that side.

### The spec says the startup reclaim is the only approved start-up cleanup of terminal hosts, but every reload also ends superseded agent hosts left behind by an interrupted Restart.

Reviewer record `m12/f4` (finding); location: INTERNALS.md:442.

Reviewer's TLDR: A reader of the rule against start-up sweeps is told that the startup reclaim of orphaned hosts is the
one approved start-up cleanup for terminal hosts. In fact, every supervisor start also ends an agent's
earlier-generation terminal host that a Restart interrupted by a crash left running. That cleanup has no recorded
approval as a start-up sweep. A reviewer could flag it as unapproved and remove it, or could cite the list as proof that
nothing else at start-up ends terminal hosts.

Root INTERNALS.md:436-445 R-7NVTN: 'Do not add a sweep that reclaims leftovers at a future start-up ... Leftovers from
crashes and force-quits ... stay uncovered by default, and a sweep for them is such an addition. Approved so far, as
start-up sweeps: the terminal-host startup reclaim (R-AVBFC), the startup retry of failed Restart cleanup after a
session's deletion (R-TTSY5), [installer R-1172X], [hold marks R-RNNTW]'.
crates/farhelm-supervisor/src/service/core/host_handover/INTERNALS.md:317-320 R-AVBFC 'The approved start-up sweep':
'The maintainer approved this one start-up cleanup for terminal hosts ("Approve startup reclaim") as an exception to
R-7NVTN.' Against both: crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md:364-372 R-SC37A: 'every
reload, after its reconciliation has committed ..., ends each live agent host that no row claimed and whose tag names a
host row at a later generation whose launch is confirmed ... and each one's launch record is removed', run by the reload
in host_handover.rs. R-H2XE3 (host_launch INTERNALS:357-359, 'A crash after the new host started: The old host is ended
by R-SC37A') shows that these are crash leftovers ending at the next start, the case R-7NVTN names. R-SC37A justifies
itself only as 'no orphan, since its session exists' (i.e. why the reclaim does not cover it), and its history
(spec-lore/crates/farhelm-supervisor/src/service/core/host_launch/HISTORY.md, 2026-11-02, 'decided during the terminal
host's design; source: I0260.23') does not record it as an R-7NVTN exception, unlike R-AVBFC's and R-TTSY5's entries.
The tension is old: spec-lore/frozen/SPEC_impl.md:124 ('approved one start-up cleanup for terminal hosts') and :2219
('decided during the terminal host's design') stood side by side before the migration. Side note: the startup ending of
the old private tmux server and its leftover-process sweep (R-X6Y2C/R-VCHS6) is also not named in R-7NVTN's list; it is
a maintainer-decided migration step (R-VVMEA) rather than crash-leftover reclaim, so it matters less. Outside this
group, the core INTERNALS R-151MA startup deletion of the old snapshots directory is a similar unlisted case. Fix: add
R-SC37A to R-7NVTN's approved list and reword R-AVBFC's 'this one' (if the design decision counts as the approval), or
record in R-SC37A's history that the maintainer approved it as a start-up sweep; if no such approval exists, the
maintainer has to decide.

Reviewer's suggested bucket: other (spec consistency; the behavior is decided and safe: it ends only hosts whose tag
names a confirmed later generation of a row that exists, and never the current generation, an unreadable host or a tab
host. A reader who removed it would leave old agent hosts running, a leak rather than data loss.)

Confidence: likely (premise: R-SC37A counts as 'a sweep that reclaims leftovers at a future start-up' in R-7NVTN's sense
rather than as part of reconciliation; the text of R-SC37A, R-H2XE3, R-7NVTN and R-AVBFC is confirmed at the tip).

proposed_drop: none

possible_cover: s01/f1 (R-7NVTN's lists of approved start-up sweeps and inter-process locks omit ones the module specs
require). Relation, judged from s01/f1's title only (I did not read s01's log):

- s01/f1 is broader. f4 covers only the start-up-sweep list, and only the omission this group's specs create: R-SC37A's
  reload ending of superseded agent hosts, with the old-tmux sweep (R-X6Y2C/R-VCHS6) as a side note and core R-151MA
  mentioned in passing.
- f4 does not examine R-7NVTN's inter-process-lock list at all. This group's rules introduce no inter-process lock or
  ownership marker. They use the pre-existing state-directory lock (host_launch INTERNALS.md:86 and :385, R-TTSY5). They
  also use host tags and launch records to tell a live owner's host from an abandoned one, and that use is covered by
  the approved reclaim (R-AVBFC, with R-S3JXN's logged decision to count launch records as knowing a session). Any lock
  omission s01/f1 names is therefore beyond f4.
- f4 adds one thing s01/f1 may not have, because it sits in a module spec rather than the root: R-AVBFC's 'this one
  start-up cleanup for terminal hosts' (host_handover INTERNALS.md:317-320) contradicts R-SC37A. Recording advice: if
  s01/f1 already names R-SC37A, merge f4 into it and carry over the R-AVBFC wording as part of the fix. If it does not,
  keep f4 as the instance in this group, linked to s01/f1.

### Triage notes

Found independently by the s01 (root specs), m10 (checkouts and trash) and m12 (supervisor host handling) reviewers;
m12/f4 also covers R-AVBFC's "this one start-up cleanup for terminal hosts".
