# A setting with no available values silently closes the menu and gives a misleading retry hint

Reviewed commit: 4c88ac40108fc0fb2f92619a778024de93db3377

## TLDR

With no choices available, the menu closes and tells you to reopen a list it cannot show.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `slash/l42`, log line 97, reviewed `4c88ac40108fc0fb2f92619a778024de93db3377`.

Location — `crates/gui/farhelm-gui/src/direct_agent/slash.rs:424-442`

TLDR: When the agent reports its current model or effort but offers no choices, selecting the setting closes the menu
without explanation. Trying a value tells the user to open a list the app cannot show.

Details: At pinned tip crates/farhelm-supervisor/src/direct_agent/acp.rs:2074-2079,2774-2807,2810-2832 can report an
option with a current value and zero choices, including after filtering.
crates/farhelm-proto/src/direct_agent.rs:637-646,860-865 accepts this. At reviewed hash
crates/gui/farhelm-gui/src/direct_agent/slash.rs:233-237,273-303,440-443,496-507 distinguishes missing options but
treats an empty one as usable. Selecting the built-in in the menu fills the editor.
crates/gui/farhelm-gui/src/direct_agent/view.rs:1696-1702,1652-1658 closes it for no entries without a refusal. Enter on
the bare command repeats this, and typing a value produces “Type /… to see its choices” at slash.rs:424-430 even though
no choices exist. Still present at tip view.rs:1982-1987,1926-1932. Unlike l19 this happens with the user following the
bottom and there is no hidden refusal to uncover.

R-QHC43 CONTRACT/direct-agents.md:48-55,249-251 and R-51AQN direct_agent/INTERNALS.md:293-303 describe the chooser.

R-0GZCQ CONTRACT/global.md:223-235 concerns surfaced failures. The explicit defect is the impossible retry advice, not
an asserted requirement to offer values the agent lacks.

Check ready sessions with a setting but no supported choices alongside the absent-option test (tip
direct_agent/tests.rs:4827-4854). Explain that no choices are available and omit the retry hint for both entry points.
Depends on admitted metadata, no specific vendor assumed.

Bucket: other.

Confidence: confirmed. Source analysis only at f677bd92fbe8e8a2e05117c293808c31e9ce5f61, no execution.

possible_cover: none. proposed_drop: false. Basis: cited source and contract above.
