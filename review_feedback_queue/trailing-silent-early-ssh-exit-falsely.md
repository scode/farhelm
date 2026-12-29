# Silent early SSH exit can falsely settle cleanup for a legacy container without running Podman

Reviewed commit: 07a71dc1ea522bae02d0445e2b5a548b1410c425

## TLDR

Delete can forget an older container while leaving it and its processes on the host if the login shell exits silently
with status 1 before running the check.

## Details

Review environment-2/l9 at 07a71dc1ea522bae02d0445e2b5a548b1410c425 (incomplete marker handling, unverified legacy exit
handling predates it)

Under crates/farhelm-helm/src/, ssh/startup_banner.rs:158–168 returns no startup error on an empty greeting even when
matched() is false. environment/podman_probe.rs:1106–1153 therefore returns the shell status. With a cached working
route and a legacy binding (environment/podman.rs:170–174,239–261), environment/podman_probe.rs:1853–1858 uses no
additional proof. environment/podman.rs:374–379 treats exit 1 as absent, :397 skips inspection, :615–634 skips removal
and accepts a second identical check, :1873–1874 attests deletion. R-F96FM says a failed scan never proves absence.
Require the SSH marker before accepting Podman statuses even on silent EOF, preserving SSH failure precedence. Compare
the silent exit handling at podman_probe.rs:1493–1498 with the noisy-only cases at :3196–3228. Synthesis confirms the
production route, overlapping environment-7 l3 as described by the coordinator. Under crates/farhelm-helm/src/,
lib.rs:767 and hosts.rs:1897–1915 route host Delete through remove_host_for. hosts.rs:2299–2352 calls provider.destroy
and passes the resulting attestation to delete_registered_host. This bypasses the distinct identity checks in
hosts.rs:1327–1369 (new address needs a recorded identity and positive confirmation) and
environment/forget_host.rs:187–204 (unrecorded host that answered cannot be forgotten). The silent-exit handling in
identify is local to those checks and does not protect exists. The production capture at
provisioning/backend.rs:3097–3134 returns the child status on silent EOF. Additional consequence established at
environment/podman.rs:1785–1796. A single silent exit 1 can incorrectly tell the user that Podman reported the container
deleted outside Farhelm, even before they choose Delete. store/podman.rs:225–237,278–284 leaves pre-upgrade identities
absent (R-1JPG5). hosts.rs:2104–2114,2167–2178,2219–2226 shows the same cleanup path for sealed and ordinary whole-host
removal. This differs from a route with a recorded binding, where environment/podman_probe.rs:677–704,1859–1871 requires
the command-specific proof. No alias collision or unrelated check is needed.

Suggested bucket: high, falsely completed deletion and orphaned resources. User requested removal and actual files
remain. No demonstrated loss beyond the records already intended for deletion. Confidence: confirmed by source for a
legacy binding with a cached route.

Possible coverage: R-S51VJ allows no identity verification but does not say a command that never started proves absence.

### Related report from launch-9/l7

Delete can remove an older container from Hosts while it is still running.

Review launch-9/l7 at 07a71dc1ea522bae02d0445e2b5a548b1410c425 (cross-group environment-7 l3, incomplete handling of
pre-marker exits, not necessarily first possible failure).

Static source. crates/farhelm-helm/src/store/podman.rs:225-238,278-284 keeps older bindings without identity. With a
cached ready route, environment/podman_probe.rs:1755-1759 returns it. environment/podman.rs:169-174,305-331 passes None
so podman_probe.rs:1853-1858 skips proof. ssh/startup_banner.rs:158-168 gives no failure for empty stdout.
podman_probe.rs:1106-1152 passes a silent pre-marker exit 1 through even on failed stdin. podman.rs:367-396,615-634
reads two such replies as absence, skips removal and attests deletion at 1873-1874. hosts.rs:2171,2292-2352 uses
Destroyed to delete the registered host without Forget. Compare podman_probe.rs:1444-1458,1496 where identify checks
unmatched even in silence. The task-local marker there does not guard exists. Require the SSH start marker before
interpreting remote absence and retain the row on uncertainty. The shipped Hosts command
(crates/gui/farhelm-gui/src/hosts/remove.rs:451-464) reaches crates/farhelm-helm/src/lib.rs:767,
hosts.rs:1897-1916,2104-2114,2171. The sealed path also calls the same function at 2219. R-1JPG5 preserves legacy
routing, while environment/INTERNALS.md R-F96FM requires “A failed scan fails before the proof check, so it never proves
absence”. A separate Forget check can refuse even as cleanup passes. This is a status interpretation error, independent
of identity channel crosstalk.

Suggested bucket: high. Revised after cross-check with environment-7/l3. The shipped manager.rs:6552-6556 and
hosts.rs:335-339 also project the result as confirmed missing. At this range end the GUI projection is
hosts/identity/phase.rs:46-58 and hosts.rs:1229-1231,1257. This adds affirmative misleading recovery guidance to loss of
management. Consolidate with environment-7/l3 under 825588b1ec5f2cc3ecaeb81c896b0e4379d422b3 for that projection. No
underlying file loss established. Confidence: confirmed by source given cached readiness and silent exit 1 on both
checks.

Possible coverage: environment-7 l3 duplicate. Separate from hosts-7 identity diagnostics.

### Related report from misc-3/l7

An old container can still exist after Farhelm reports successful cleanup when a remote shell exits silently before
running the check.

Review misc-3/l7 at 07a71dc1ea522bae02d0445e2b5a548b1410c425 (marker handling did not close this pre-existing
silent-exit case).

All paths relative to crates/farhelm-helm/src. Static comparison for environment-7 l3 and hosts-7.
ssh/startup_banner.rs:158-167 returns no banner error for zero bytes.
environment/podman_probe.rs:1049-1055,1106-1108,1150 therefore permits silent exit 1. An old binding with no identity
(environment/podman.rs:170-174) can reuse a previous successful probe (podman_probe.rs:1742-1759) and bypass proof
(1853-1858). podman.rs:368-399 treats 1 as absence, so repeated unstarted checks at 615,631 can skip removal and attest
deletion at 1841-1874. Contrast podman_probe.rs:1456-1458,1493-1498 where the separate host identity path checks
unstarted, and 1867-1870 where bound observations require proof. Require a matched start marker before interpreting a
remote exists exit. Verify by inspecting both status and cleanup callers. R-S51VJ waives identity verification only, not
R-KWVGX confirmed absence.

Suggested bucket: high, loses ordinary management of a still-existing container. Confidence: confirmed by source through
hosts.rs:2311-2352. The provider success becomes Cleared::Destroyed passed to delete_registered_host, bypassing the
failure/hold-release branch. The identity observation lives in a per-check scope (podman_probe.rs:241,1445-1459) and is
not a shared gate for ordinary cleanup. This extends the comparison through the caller. No destruction of actual user
files shown.

Possible coverage: environment-7 l3, merge there. Distinct from Forget and identity failure classification.

### Additional evidence from environment-5/l8

Not highest. Refuted as a distinct regression. The original time guard is from 56659839785691f76da3af5d8f51b511cff4ba8b
(corrected in l5). With no saved place identity, environment/podman_probe.rs:1853-1871 and ssh/startup_banner.rs:166-167
allow a silent status 1 to reach podman.rs:368-399 as missing. A saved container ID takes the two checks at :615,630-634
without the new retry text. Even without an ID, :1845-1869 can attest after 15 minutes on one such result. R-S51VJ
permits skipping identity verification, not treating failure as absence under R-F96FM. Same cause as environment-7 l3.
3a918aaa changed the message, spec and tests, not detection. podman/tests.rs:733-799 supplies an endpoint and covers
ordinary negatives.

### Related report from environment-7/l3

An older container can still be running while Farhelm tells the user it no longer exists and recommends Delete. Delete
can then drop its session records without removing the container.

Review environment-7/l3 at 825588b1ec5f2cc3ecaeb81c896b0e4379d422b3

Source analysis only. With a cached usable host check and an older container with ID but no place identity,
crates/farhelm-helm/src/environment/podman.rs:170-175 and podman_probe.rs:1755-1759,1853-1857 use the unguarded
observation. A login shell that exits silently with status 1 before running the command leaves startup unmatched but
failure(false) is None for empty output (crates/farhelm-helm/src/ssh/startup_banner.rs:159-170).
podman_probe.rs:1106-1153 returns that exit as a command result. Only identify checks unstarted at 1456,1496.
podman.rs:377-379,397,1789-1796 maps it to Missing. manager.rs:6552-6556 and hosts.rs:335-339 now project this as
conclusive, prompting Delete in crates/gui/farhelm-gui/src/hosts.rs:1229-1231,1257. The pre-existing removal path at
podman.rs:615-634,1873-1874 accepts the same result twice and attests cleanup. Verify by comparing the silent_login
fixture against the Exists observation path, which lacks the marker gate of identify. Require a matched SSH start marker
before interpreting exists status 1 even without identity, and cover the unclaimed legacy binding with a cached check.
Synthesis extension for hosts-7: the shared cause is the silent pre-command exit, despite the intent in
podman_probe.rs:1103-1107. #7092's test at environment/forget_host/tests.rs:720-778 exercises identify on both offer and
confirmation, whereas environment/podman/tests.rs:843-888 requires a recorded identity. Neither covers the no-identity
Exists route. Consolidate with hosts-7 if it covers that route, preserving the newly introduced #7031 user guidance.

Suggested bucket: high, false irreversible guidance and orphaned running work. No established loss of the underlying
files or process beyond what Delete authorizes. Confidence: confirmed by source.

Possible coverage: Discovery correction after reading interfaces.md and matching records. Consolidate with
environment-2/l9, misc-3/l7 and launch-9/l7 under the shared cause in 07a71dc1ea522bae02d0445e2b5a548b1410c425,
retaining #7031 for the new projection. Corrected GUI citation. hosts-7/l6 and environment-5/l5 are distinct. R-S51VJ
permits skipping identity verification, not treating an unstarted command as a provider answer. R-F96FM, R-ER9V6 and
R-08DR0 require conclusive evidence.
