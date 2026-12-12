# A slash row click can attach a file that was not yet shown

Reviewed commit: 4c88ac40108fc0fb2f92619a778024de93db3377

## TLDR

Clicking a command can send a just-uploaded file before its chip appears.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `slash/l6`, log line 54, reviewed `4c88ac40108fc0fb2f92619a778024de93db3377`.

Location — `crates/gui/farhelm-gui/src/direct_agent/view.rs:1676-1679`

TLDR: A file finishing upload between the last visible frame and a command click goes to the agent with that command,
before its chip is visible.

Details: slash.rs:824-827 captures the command row but no attachment snapshot. view.rs:1676-1679 sends that command via
send_prompt which reads the current chips at 1254-1256. Tip view.rs:2099-2108 appends completed uploads before the next
draw. Lines 1941-1952,1512,1539-1543 take and clear the updated list.

R-DT3YT and R-2TZ5M prompt/CONTRACT.md:154-160,175-182 require shown request data. No separate R-CYFE7 confirmation.
This is the same session on the host already chosen for this upload, no established unintended host or unauthorized
disclosure. Preserve displayed attachments on the row action or refuse pending redraw and check an upload completion
before presentation.

Bucket: other.

Confidence: confirmed. Source analysis only, no execution.

possible_cover: R-1S9PD direct_agent/INTERNALS.md:374-377 says submit sends the chips.

R-XRNS6 and R-5NHH8 CONTRACT/helm-connection.md:83-90,321-341 permit early delivery, with no explicit rationale allowing
unseen attachments. Ordinary Enter already had this behavior. proposed_drop: false. Basis: cited source and contract
above. Synthesis at f677bd92fbe8e8a2e05117c293808c31e9ce5f61: Shipped editor paste feeds offer at
view.rs:2143-2148,2118-2138, then a successful upload invokes :712,2099-2108. The implicit attachment is the raw path,
not a new cross-host transfer. The next prompt from the clicked command via :1941-1952,1512,1539-1551,1416-1437 includes
it as a resource link (supervisor acp.rs:1587-1597). A changed chip can also move the menu, so the unintended inclusion
requires the command click to land despite that update. This is a direct request under
prompt/CONTRACT.md:154-160,175-180, not a frozen confirmation under :108-115. Keep other with the early-input caveat.
Distinct from q7's previously shown chips with a refused selection, clear l14's attachment stream identity and ready
r11's overflow warning. No additional exposure established.
