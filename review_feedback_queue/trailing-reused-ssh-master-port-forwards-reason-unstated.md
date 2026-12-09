# R-X13TX accepts port forwards surviving on a reused pre-upgrade ssh master but does not say why

Reviewed commit: 0707b8918569d7e6cbfe7be26310413179fc1784

## TLDR

Farhelm strips SSH port, agent and X11 forwarding from its own connections so a remote host cannot reach the user's
machine through them. Right after an upgrade, a helm reopened within a minute can reuse the previous version's
still-open shared connection, and any port forwards that connection set up keep working until it closes. The security
part accepts this (R-X13TX) and bounds it, but does not say why; the reason (renaming the socket would permanently cost
a character of the socket-path budget) is only in code docs.

## Details

Bucket: `highest`. From the trailing review of `b2d540a8..0707b891` (run bfc60e63-3574-41fe-ad2f-3f5afa0bed46). The
section below is the reviewer's record, copied from its findings log; line numbers are against the reviewed commit.

NOTE: Bare mentions of the old root specs in the copied records are spelled here as their frozen copies' paths
(`spec-lore/frozen/SPEC.md`, `spec-lore/frozen/SPEC_impl.md`), which the repository's spec checker requires; nothing
else in them was changed.

### Accepted gap R-X13TX lets port forwards from a pre-upgrade shared ssh connection outlive the upgrade.

Reviewer record `p02/f2` (finding); location: CONTRACT/security.md:58-59,253-259;
crates/farhelm-helm/src/ssh.rs:93-101,427.

Rule text: security.md:58-59 'Right after an upgrade, a helm started within a minute of the old one stopping can reuse
its shared ssh connection, whose port forwards last until it closes (accepted)'; detail at 253-257 names the exits (idle
over a minute, host connection dropped, ssh -O exit). True at tip: shared masters use ControlMaster=auto,
ControlPersist=60 (ssh.rs:427), and the CONNECTION_OVERRIDES docs (ssh.rs:93-101) describe reuse of a master opened
before the overrides existed. Faithful migration of old P0560.5 (spec-lore/frozen/SPEC.md lines 5594-5596) and I0291.3
(spec-lore/frozen/SPEC_impl.md lines 2818-2821); no change in this range. Practical exposure needs a master from a
version that set up forwards (one predating the overrides, or forwards from the user's ssh config on such a version) and
a reopen within 60 seconds.

Reviewer's suggested bucket: highest only if the triager judges a residual forwarding path on a trust boundary as
security; otherwise other. Recorded as a finding because the brief requires spec-accepted candidates that could be
highest to be findings.

Confidence: confirmed (source and rule text agree).

proposed_drop: explicitly accepted by R-X13TX in CONTRACT/security.md, which states the consequence and its bound
('whose port forwards last until it closes (accepted)'); unchanged from the old spec P0560.5; no defect introduced in
this range.

possible_cover: R-X13TX itself (CONTRACT/security.md).

### Triage notes

Bucket `highest`, uncertain. The reviewer recorded it as a finding with a proposed drop, since R-X13TX explicitly
accepts the behavior. The independent drop check was ambiguous: the rule states the trigger, consequence and bound, but
an acceptance needs its reason, and the reason is only at ssh.rs:118-120 (the old I0291.3 text pointed there). Triage
can settle it by adding that reason to R-X13TX's detail, after which the item is covered and can be removed.
