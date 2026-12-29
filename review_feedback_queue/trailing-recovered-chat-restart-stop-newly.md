# Recovered chat restart can stop newly reported background work using an old journal position

Reviewed commit: 72b25ab454ae65051314eceaff211b1f9b0c4424

## TLDR

A chat that starts background work while Restart is checking its saved conversation can have that work stopped without
permission.

## Details

Review chat-8/l3 at 72b25ab454ae65051314eceaff211b1f9b0c4424

Source analysis only. Under crates/farhelm-supervisor/src/, service/core/direct_agents.rs:2944-2964 freezes Info while
settling each host. At 3040-3046 it reuses that position. direct_agent/runtime.rs:1043-1045,6201-6236 stops replay at
that old end, then drops the connection. The only consent check for that reading
(service/core/direct_agents.rs:4315-4333) precedes claim_resume at 4363, including a potentially seconds-long Codex
probe (service/core/resume_goal.rs:217-242). Without an old runtime the last check at 4390 is skipped before the sweep
at 4464. A child starting while the parent waits is specifically covered by CONTRACT/sessions-restart.md:298-307 and
service/core/host_launch/CONTRACT.md:567-580. Its report can already be in the journal at stop time. Additional source
evidence for the transition: direct_agent/codex/tests.rs:1252-1269 shows a waiting worker puts an active root in Waiting
with zero background count. The root remains active and can produce another worker, whose turn and relationship
notifications alone establish work (1223-1241, direct_agent/codex/children.rs:693-703). No additional user input is
necessary. Further validation: service/status/CONTRACT.md R-4WW32 explicitly says a question can stay open through a
child's entire run, changing Restart consent. service/core/resume_goal.rs:72-80,248-295 accepts the replaced chat's own
matching stored capture regardless of Unknown status and excludes that chat from the competing-owner check. Synthesis
distinction from pending Stop: direct_agent/runtime.rs:5020-5079 reads and marks closed under the same state lock as
deliver at 4949, so a viewer prompt cannot slip past close_if. This finding requires neither a viewer prompt nor a
competing Stop. service/core/direct_agents.rs:3015-3046 holds a lifecycle claim but reads the independent host without a
following runtime. With old=None the if let at 4390 bypasses close_if entirely. Compare
service/core/tests/direct_agents.rs:6640-6671 which exercises only a runtime. Refresh the verified host reading after
long waits immediately before the sweep and refuse and reconnect if work appeared.

Suggested bucket: highest, the sweep can end user processes. Confidence: likely, the timing assumes the independently
reported child starts during the wait while the parent still awaits an answer. No runtime observations.

Possible coverage: R-BQ832 deferred replay concerns backpressure, not a stale Info cut. R-ZHVGQ weak detection does not
cover ignoring available reports.
