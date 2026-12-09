# R-4H1R8 widens a Podman-only security acceptance to all of Farhelm without a recorded decision

Reviewed commit: 0707b8918569d7e6cbfe7be26310413179fc1784

## TLDR

The spec now tells reviewers and implementers that Farhelm, everywhere and not only for container hosts, accepts that a
hostile account on a wrongly reached host may read whatever Farhelm sends it, credentials included. The old spec
accepted that only for the cheap identity checks of Podman container hosts, and no decision records the widening. A
reader can use the new sentence to wave through a missing identity check before credentials go to an SSH host or a
Tensorlake sandbox.

## Details

Bucket: `highest`. From the trailing review of `b2d540a8..0707b891` (run bfc60e63-3574-41fe-ad2f-3f5afa0bed46). The
section below is the reviewer's record, copied from its findings log; line numbers are against the reviewed commit.

### R-4H1R8 widens a Podman-only security acceptance to all of Farhelm without a recorded decision

Reviewer record `m07/f2` (finding); location: crates/farhelm-helm/src/environment/INTERNALS.md:606.

crates/farhelm-helm/src/environment/INTERNALS.md:602-608, R-4H1R8 detail: "Beyond R-0T985 ...: where cheap, Farhelm
applies basic sanity checking to behave sanely, but it adds no significant complexity to protect against concurrent
`~/.ssh/config` edits or against a hostile account on the wrong host reading what it is sent. This stance applies beyond
Podman." `python3 -B scripts/spec-for --old R-4H1R8` gives its only source as I0610.1
(spec-lore/frozen/SPEC_impl.md:6881-6884), which sits in "Podman places, creation and images" and says "These are sanity
checks against an SSH destination that moved, not defenses..." about the Podman place checks only. The general old trust
section (spec-lore/frozen/SPEC.md:5960-5986, now R-0T985/R-569FE/R-BN9KY) accepts only undefined behavior for concurrent
~/.ssh/config re-aliasing; it says nothing about a hostile account on the wrong host reading what it is sent, and it
adds that the deliberate-setup line "never ... removes a protection this specification states for a specific case (such
as a container host's SSH destination moving ...)" (now R-569FE, Limits). R-BN9KY says a remote host must not gain
access to secrets through Farhelm. The added sentence "This stance applies beyond Podman" has no entry in
spec-lore/crates/farhelm-helm/src/environment/HISTORY.md or spec-lore/HISTORY.md, so the migration widened an accepted
security gap from one provider's sanity checks to the whole product. The summary line (INTERNALS.md:142-143) keeps the
Podman scope, so summary and detail also disagree: the detail adds a new, broader acceptance. Fix: delete "This stance
applies beyond Podman." (or, if the maintainer wants the broad stance, record that decision in spec-lore and state it in
a product part such as CONTRACT/global.md next to R-0T985, reconciling it with R-BN9KY and R-569FE's limits).

Reviewer's suggested bucket: highest, with uncertainty: no shipped code is shown to rely on the widened sentence, so the
established consequence is only a misleading security statement; under the documentation clause of
review_feedback_queue/AGENTS.md ("highest only when the statement could lead a reader into a security ... mistake") it
qualifies, but if the commissioner reads the route rule (2026-10-22) as requiring a shown misuse, `other`.

Confidence: confirmed (text and its migration source); the reader mistake is a premise, not observed.

proposed_drop: none

possible_cover: none

### Triage notes

Bucket `highest`, uncertain. No shipped code is shown to rely on the widened sentence; it is recorded as highest under
the documentation clause of review_feedback_queue/AGENTS.md (a statement that could lead a reader into a security
mistake). Moving it down would take a reading that the route rule requires a shown misuse.
