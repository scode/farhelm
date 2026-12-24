# Allowing an agent's Stop request ends a newer run than the one it asked about

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

An agent asks to stop a session whose agent has failed. If that session is restarted while the approval card waits,
Allow stops the new, working agent and closes every terminal tab. The card never said that the agent had failed or which
run the request was about.

## Details

Bucket: `highest`. A running agent and its tabs can be ended. The harm is arguably within what the card says (it names
the agent and all tabs), which would make it lower. The higher bucket was taken because of that uncertainty.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `proto-core-2/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-2ABHP's detail ('apart from its guards, an agent-approved Stop is unrestricted') and
R-1K60C ('An approved agent stop stops the session's main program and closes all its terminal tabs; the card's Stop
heading names both') describe this behavior, but neither says it is accepted or gives a reason, so they don't meet the
bar for a drop. R-9BG71 asks a request to carry 'the precondition matching what was shown'; the card shows neither
status nor run.

Location: `crates/farhelm-helm/src/agent_requests.rs:654`

The Stop arm (agent_requests.rs:617-679) calls do_stop_session with refuse_if_tabs_open false, refuse_if_agent_running
false and failed_run None. do_stop_session pins the target connection, not the run. A SessionInfo::failed_run_guard
exists (crates/farhelm-proto/src/lib.rs, SessionInfo impl) and the desktop's Stop sends it. The card carries only id,
title, host and launch kind (ApprovalSession, crates/farhelm-proto/src/approvals.rs:82-90; describe_session_with_info,
crates/farhelm-helm/src/approvals.rs:688-708), and its heading is "Stop a session's agent and close its terminal tabs"
(crates/gui/farhelm-gui/src/approvals/model.rs:248-252). R-9BG71 asks a Stop to carry 'the precondition matching what
was shown' and limits a direct Error's Stop to 'that displayed run'. This card displays no status, no Error and no run,
and names the agent and all tabs, so there is no narrower displayed state to hold it to. The restarted agent is within
the words the user allowed. How to verify: read the arm above beside R-9BG71 and R-2ABHP. A fix, if wanted, would put
the run or status on the card and send the matching guard.

Confidence: confirmed for the code. Source reading only.

possible_cover: `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`, R-2ABHP: 'apart from its guards, an
agent-approved Stop is unrestricted.' `CONTRACT/agent-cli-core.md`, R-1K60C: 'An approved agent stop stops the session's
main program and closes all its terminal tabs; the card's Stop heading names both.' Neither text gives a reason or uses
the word accepted. The code comment at the call also says that the card 'authorizes the program and all tabs' and 'never
describes a particular failed run'. The reviewer proposed a drop on this basis; triage decides whether these rules
settle it. See also R-9BG71 (`CONTRACT/destructive-consent.md`).
