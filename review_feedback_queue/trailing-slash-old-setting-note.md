# The editor can still say there is no effort setting while showing its current value

Reviewed commit: 4c88ac40108fc0fb2f92619a778024de93db3377

## TLDR

After the agent adds a setting, the editor can still say it is unavailable alongside its current value.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `slash/l71`, log line 167, reviewed `4c88ac40108fc0fb2f92619a778024de93db3377`.

Location — `crates/gui/farhelm-gui/src/direct_agent/view.rs:1703-1707`

Reviewed commit: 4c88ac40108fc0fb2f92619a778024de93db3377 at pinned tip f677bd92fbe8e8a2e05117c293808c31e9ce5f61. TLDR:
After an agent adds a previously unavailable setting, the desktop can show the new value and still tell the user there
is no such setting. Closing the menu does not clear that message.

Details: Reviewed crates/gui/farhelm-gui/src/direct_agent/slash.rs:414-430,437-443 and view.rs:1703-1707 save a
present-tense refusal. The view stores only the formatted message at :474-476, renders it at :2819-2842 and reads the
setting from current metadata at :2757-2770.

At tip a ready agent can publish a newly available effort via
crates/farhelm-supervisor/src/direct_agent/acp.rs:2074-2081,2774-2807. Desktop direct_agent/transcript.rs:497 replaces
the metadata. direct_agent/view.rs:1117-1132 retires only a startup message. The status line now includes the available
setting (:3083-3102,3152-3165) but :3249-3275 still shows “This agent offers no effort setting” from :1974-1979. A
dismissal (slash.rs:643-650), edit or successful drill-down (view.rs:1863-1871,1982-1988) does not invalidate it. No
stale frame, other notice, restart or reconnect required. Tip tests.rs:4832-4849 supplies this very update, then edits
without checking the prior message after the update. Track the refusal reason and retire it when a fresh advertisement
resolves it.

Check with the menu dismissed and the reader at the bottom, leaving other warnings intact.

Bucket: other.

Confidence: confirmed by source. Caveats: R-0GZCQ CONTRACT/global.md:51-52,223-233 requires actionable errors.

R-QHC43 CONTRACT/direct-agents.md:249-251 bases settings on agent advertisements. Neither states a specific notice
timeout. This is contradictory product feedback, no new timing requirement alleged. No execution.

possible_cover: q17 concerns connectivity and clear. l19 and ready/r43 concern missing feedback. Here the refusal is
visible after the setting becomes available. proposed_drop: false. Basis: cited source, contract and changed test.
