# Enter resolves the default slash row against live agent metadata

Reviewed commit: 4c88ac40108fc0fb2f92619a778024de93db3377

## TLDR

Enter can run a different default command when the agent updates the list before redraw.

## Details

Recorded in `high`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `slash/l4`, log line 47, reviewed `4c88ac40108fc0fb2f92619a778024de93db3377`.

Location — `crates/gui/farhelm-gui/src/direct_agent/view.rs:1233-1238`

TLDR: A command update can cause Enter to send an agent command the user never saw highlighted, with the draft’s
attachments.

Details: In crates/gui/farhelm-gui/src/direct_agent/view.rs:1619-1646 slash_shown_open reconstructs entries from live
metadata. After an edit there is no saved default key. slash.rs:250-268,304-330 chooses the first match in advertisement
order for a command prefix matching no built-in. An available_commands_update (tip
crates/farhelm-supervisor/src/direct_agent/acp.rs:2054-2062) replacing that row changes what Enter invokes at
view.rs:1233-1242, before another frame is presented. slash.rs:444 sends the other name and view.rs:1254-1289 consumes
the draft and chips. Tip view.rs:1465-1469,1893-1919 still does this.

R-DT3YT prompt/CONTRACT.md:154-160 requires the shown request, R-2TZ5M:177-183 allows live state to refuse. No separate
R-CYFE7 confirmation exists.

R-51AQN direct_agent/INTERNALS.md:300-309 says the agent changing its rows never moves the highlight. Store the
presented choice, refuse on mismatch, check a reordered command list between presentation and Enter. The established
impact is an unintended prompt to the same agent, not independently demonstrated downstream loss.

Bucket: high.

Confidence: confirmed. Source analysis only, no execution.

possible_cover: CONTRACT/helm-connection.md:83-90,321-341 R-5NHH8 and R-XRNS6 allow early delivery, but do not
explicitly permit replacing a shown command despite a named identity rule.

R-YT23K preserves named guards. proposed_drop: false. Basis: cited source and contract above. Synthesis at
f677bd92fbe8e8a2e05117c293808c31e9ce5f61: Keep high for default substitution. Supervisor acp.rs:2054-2062 delivers agent
metadata, direct_agent/transcript.rs:497 replaces it. No arrows are needed in l4. With a prefix matching only agent
rows, view.rs:1893-1904 recomputes index 0 even across settled frames, in tension with R-51AQN
direct_agent/INTERNALS.md:301-306. The unseen send additionally requires Enter before presentation. This is distinct
from queue q10: Down uses recomputed count at view.rs:1781-1786, slash.rs:377-384 wraps a now-singleton clear list onto
the built-in and :1465-1469 dispatches it. That route needs withdrawal before Down and no presented correction before
Enter. Queue q7 instead has an explicit picked agent row restored after a prior refusal. The now-present row wins at
:1465-1469 before :1476-1492 can refuse. PICK_GONE_TEXT retires on render :3667-3677, without any presented-state check.
Those cases need separate arrow and reappearance checks. Ready r7 concerns changed readiness at :2006-2014, not changed
row.

R-XRNS6 and R-5NHH8 in CONTRACT/helm-connection.md:83-90,321-341 are possible early-input covers, with R-YT23K and
R-DT3YT still relevant. No claim of a destructive confirmation dialog or downstream data loss in l4. No coverage drop.
