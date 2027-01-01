# The live Claude adapter can run under a Node version that readiness would reject

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

When two login shells choose different Node installations, readiness can pass and the actual Claude session can run on
an unsupported build or fail after Restart has stopped the previous session.

## Details

Review report readiness-1/l7 on 7170363248cba3a24913165ceee88bf8bf2887f2 (version requirement and probe), integrated by
2f11133af1d02060ce7ba77f4b41024e210b70d4 and 46b02d7a550a48e587658abf9688fb3b91d6b9ae

R-A6JEC in crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:2095-2105 requires stable Node.js from 20. Under
crates/farhelm-supervisor/src/, direct_agent/claude/probe.rs:55-60,166-184 checks the probe's Node version and carries
only the CLI and npm paths. service/core/direct_agents.rs:2187-2207 substitutes only the adapter file in the bare node
command (crates/farhelm-proto/src/launch.rs:1548-1557). launch.rs:2837-2839,3000-3015 resolves the executable using the
next login's PATH. This can differ with a version manager or a PATH change between logins. Compare
direct_agent/claude-v2.mjs:296 with :915-945 and direct_agent/claude/setup.rs:109,267. Only the probe reports Node. Live
Load imports the SDK without a Node version gate even though SDK and CLI versions are independently checked. Require the
supported stable runtime in the live adapter before import too, preserving the wrapper contract in
launch/CONTRACT.md:235-239. This does not require claiming an older runtime successfully completes a Query. Discovery
pass 2 clarifies Restart impact. service/core/direct_agents.rs:4678-4701 refuses failed readiness before stopping. For a
live runtime reporting Working, :4490-4502 and :1281-1289,4741-4759 apply the stop consent checks at decision and close
(CONTRACT/sessions-restart.md:322-336, R-2AHS7). This route excludes the separate recovered-host and child-wait cases.
With that authorization :4790-4793,4819-4834 calls :3533-3574 to reap the pinned agent tree before :4874-4888,4923-4949
starts the replacement through a separate login at :2268-2299. Retaining the old host for history does not keep its
agent running. A changed Node resolution at that point can affect replacement startup after a consented stop. The
version mismatch itself cannot bypass those checks. No evidence that a live version check alone would preserve the old
process. To reduce preflight divergence also bind runtime selection before stop where compatible with the wrapper.

Suggested bucket: other, conditional unsupported runtime or startup refusal, no established loss of work. Confidence:
confirmed missing enforcement from source, actual differing login resolutions not observed.

Possible cover: R-A6JEC and R-9GVWJ require a version and the same command but give no exception for a different Node
resolution.

Proposed drop: none
