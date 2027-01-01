# An outage after successful creation is reported as a definite failure to start

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

When Tensorlake stops answering, Farhelm can say a sandbox never started even if it is running. This misdirects users
diagnosing a stalled setup or snapshot job.

## Details

Review report provision-2/l3 on 33d4dd79d463c78c8000cdfbb2b84495d5f077ac

In crates/farhelm-helm/src/tensorlake/, api.rs:332–336 carries a create status but build.rs:1055–1056,2641–2642 and
hosts.rs:791–795 discard it and initialize an empty observation. Even a pending receipt can be followed by a successful
start during an outage. api.rs:490–506 treats repeated 503s as no answer, yet :270–280 asserts non-start unless a
recovery lookup specifically saw Running. Trace prepared_tests.rs:1101–1107 and build_tests.rs:2056–2063, which expect
this diagnosis without any successful status poll. Use “could not confirm” for unobserved outcomes, preserve any last
pending reason as a past observation, and carry Running from a create into confirmation progress without skipping the ID
check. Earlier host and builder messages were also definitive. The shared formatter newly gives preparation this
diagnosis and distinguishes only recovered Running.

Revision after tracing the existing fixture: build_tests.rs:275–290 uses e2e.rs:255–268, which stores Running and
returns Running on successful creation. build_tests.rs:119–139 restricts the injected failures to reads by ID. Thus the
changed assertions at build_tests.rs:2056–2075 and prepared_tests.rs:1096–1126 actually expect a non-start diagnosis for
a sandbox their own provider has reported running. The host success branch is hosts.rs:793–796. This is source evidence
only.

Suggested bucket: other, inaccurate diagnostic, no change to cleanup demonstrated.

Confidence: confirmed by source, no execution.

Possible cover: none. R-B0VDK and R-1T7K3 require retaining evidence but do not require inferring non-start.

Proposed drop: none
