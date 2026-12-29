# The Antigravity strip replaces the reported mode with an unanswered choice

Reviewed commit: a54c031a3f46bf7c7c77df22d0ee308fd375c410

## TLDR

While the agent is still deciding a switch, the visible Permissions value already names the requested mode. In a narrow
pane even the Pending qualifier can disappear.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review agy/l14 at `crates/gui/farhelm-gui/src/direct_agent/view/prompt_strip.rs:1386`.

Change a54c031a3f46bf7c7c77df22d0ee308fd375c410 (Antigravity producer)

Resolved by comparing CONTRACT/direct-agents.md:1289-1295,1310-1312 (R-QHC43) with the immediate offer at
crates/farhelm-supervisor/src/direct_agent/acp.rs:6058-6076,6136-6140,6178-6179. The agent can still report Auto while
Plan is pending. Under crates/gui/farhelm-gui/src/direct_agent, view/prompt_strip.rs:1384-1397 prefers pending for every
scope. Lines 1420-1440,207-218 retain current separately for spoken text, but 1122-1140 renders only the chosen value
and optional timing. Unlike Codex staging, ACP must display the reported setting. Keep the reported mode or Unknown on
the strip for immediate offers and mark the proposed target separately as slash.rs:458-479 does. Check a distinct
current and pending choice before reply and after refusal. tests/slash_menu.rs:1497-1522 checks only prompt handling.
Revision after attribution and caller checks. dfd616578b8ccd5614240c7b007510058ea1bf9c introduced the shared preference
at view/prompt_strip.rs:1384-1396. a54c031a3f first supplies both fields for Antigravity. runtime.rs:5329-5332,2361-2375
publishes the pending offer before a native reply is required. CONTRACT/direct-agents.md:206-210 mentions muted status
for other picks, but the detail at 1291-1294 limits replacement of reported settings to Codex. A separate pending
indication can satisfy both.

Reviewer priority — other, misleading transient display while the menu still distinguishes the two. Confidence:
confirmed by source inspection only.

Possible overlap — R-F20D9 permits dropping timing for space, not substituting an unconfirmed value. approval-ui/l5
concerns a spoken menu row when the two IDs already match.
