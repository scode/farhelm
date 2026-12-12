# Restart can proceed while its second host check already shows a lost connection

Reviewed commit: 5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f

## TLDR

Restart can proceed after its second check has already seen a lost connection.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

The missing refusal is established. I have no evidence of an unapproved stop in this particular ordering. That would
warrant highest.

Reviewer `restore/r22`, log line 78, reviewed `5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f`.

Location — `crates/farhelm-supervisor/src/service/core/direct_agents.rs:367-410,1754-1769`

TLDR Restart can stop an agent while Farhelm is reconnecting and no longer knows what the agent is doing, even though it
should refuse until the connection returns.

At f677bd92fbe8e8a2e05117c293808c31e9ce5f61 in crates/farhelm-supervisor/src/, service/core/direct_agents.rs:1713-1748
tests the old link before directory checks and store access. During those waits
direct_agent/runtime.rs:1966-1981,2010-2015 can publish Link::Unavailable after connection loss, leaving the earlier
caught-up core installed. Its replay flag stays false (:523-525,1861-1874). service/core/direct_agents.rs:1756-1761
actually samples the unavailable link, but :378-410 only uses it if replaying. For a matching conversation the code
proceeds to detach, close and sweep (:1766-1769,1829), despite the explicit refusal in :304-341. Recheck the link when
retiring the runtime and reject unavailable/connecting states even for a fully replayed older core.

Check loss during the asynchronous steps with the prior core still present.

R-BQ832 direct_agent/INTERNALS.md:138-142 “One still connecting or reconnecting is refused with "try again shortly"” and
:147-149 “stopped retrying its host is refused with or without consent”.

Bucket other for confirmed bypass of the refusal during a narrow timing window. Source confidence confirmed on
connection loss, no execution. Potentially highest if unconsented work is stopped, no additional process loss beyond r2
established by this ordering alone. Different from r2 because this applies even with consent, with no change of turn or
conversation. Caveat initial check predates patch, new carry check misses this new reading.

possible_cover none. proposed_drop false. Reviewed revision service/core/direct_agents.rs:365-408,1711-1767.

At tip runtime.rs:2260-2264 gives an ordinary connection-loss path. Assume the earlier live core has no recorded exit.
service/core/direct_agents.rs:201-209 then returns None for the later link and
service/core/tests/direct_agents.rs:1140-1173 expressly expects refusal in this state. service/core.rs:14099-14118
detaches, direct_agents.rs:1312-1345 sweeps, neither validates the latest status.

possible_cover CONTRACT/destructive-consent.md:96 R-9BG71 “an idle, waiting or unknown agent is still stopped unasked”
and CONTRACT/sessions-restart.md:217-219 R-ZHVGQ accept weak activity detection to avoid habituation. They govern
whether to prompt when work is unknown, not a waiver of R-BQ832's direct host availability requirement even with
consent. No claim of a new consent violation on that basis. Keep other. proposed_drop false.
