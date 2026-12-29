# Neither cited test checks the failed agent Delete reply or absence of a bell notice

Reviewed commit: 3fb1b16c56b7865033e157f8d4ef2fc170d3491b

## TLDR

The new rule promises that the asking agent gets container recovery instructions on failure without a duplicate in the
notices bell. Its cited checks can pass if the helm drops that warning or saves an extra notice.

## Details

Review lifecycle-9/l4 at 3fb1b16c56b7865033e157f8d4ef2fc170d3491b

CONTRACT/sessions-delete.md:224-231 cites crates/farhelm/tests/e2e/scoped_podman.rs:409-425. That test checks the
supervisor error and kept session notification correctly, but harness.rs:1051-1052 supplies a SupervisorClient. It
bypasses crates/farhelm-helm/src/agent_requests.rs:3197-3230 entirely. The other cited test there at 9150-9184 returns
SessionDeleted with a checkout notice, so only tests success. Trace either assertion path to see neither observes an
agent failure. Extend the spliced agent test with a failure carrying the warning, checking the agent error and unchanged
notices history.

Suggested bucket: other, a gap in the stated test coverage with no observed product failure. Confidence: confirmed by
source.

Possible coverage: R-WJ1HG covers the supervisor part only.
