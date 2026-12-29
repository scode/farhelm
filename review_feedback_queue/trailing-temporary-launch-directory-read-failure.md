# A temporary launch directory read failure can make resume tell users to stop an already exited agent

Reviewed commit: cc4ae54be523ddc1042e005014d751985e7ee75b

## TLDR

An exited session with unread shell tab records can block resuming its conversation elsewhere and prompt the user to
stop an agent already gone.

## Details

Review codex-12/l7 at cc4ae54be523ddc1042e005014d751985e7ee75b (later interaction with
0fcde06d911de46b735b07c786aebe2ddb8c9473, attribution corrected by git blame and comparison with #7000).

crates/farhelm-supervisor/src/service/core.rs:8707,8970,9029 tracks unread tabs across reload until repaired.
service/status.rs:687-700,764-769,885-897 hides positive agent exit evidence on public listings while tabs are unread.
service/core/resume_goal.rs:254-290 uses that public listing to decide competing ownership. Compare agent-only exit with
the projected Unknown for a stopped direct capture. Use agent-only evidence for this decision while retaining
uncertainty for genuinely unread agents. Static only.

Suggested bucket: other, rare false refusal. Confidence: confirmed.

Possible coverage: #7027 review group, R-KA324.

Synthesis narrows the case to incomplete launch directory enumeration at startup (service/core.rs:7969-7976,8707), not a
damaged individual tab. R-DCCV6 explicitly singles out unreadable launch folders. The transient window persists even
after directory access returns until retry clears the cells (core.rs:8809-8824,8970,9029). Named Create has no
unread-tabs admission check (service/handlers.rs:320-451, core.rs:10022-10053). R-WQRM7 covers eventual repair. The
actionable defect is the false stop advice and potentially consumed key during that window (R-KA324), not permanent
inability to resume.
