# A late /permission command moves the highlight off /clear in the open slash menu

Reviewed commit: dfd616578b8ccd5614240c7b007510058ea1bf9c

## TLDR

When commands arrive during startup the selected command can change from Clear to Permissions without a keystroke.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review approval-ui/l4 at `crates/gui/farhelm-gui/src/direct_agent/slash.rs:537`.

At range end crates/gui/farhelm-gui/src/direct_agent/slash.rs:482-501 omits Permissions before offers or commands
arrive. In the unfiltered list Clear then occupies index 2. A late agent command named permission inserts the reserved
built-in at 2 (524-549). view.rs:4200 routes metadata to slash.rs:1981-2001 which replaces entries without remapping a
present highlight. selected at 1782-1784 and step at 2007-2016 index the replacement vector. R-QHC43 and R-51AQN promise
stable highlights. Compare the ordinary append in tests/slash_menu.rs:1052 with this insertion. Preserve the action by
identity and navigate previously shown entries by identity until presentation. ACP supports late lists at
crates/farhelm-supervisor/src/direct_agent/acp.rs:5120-5124.

Reviewer priority — other, wrong menu selection, no permission change from the command alone. Confidence: confirmed for
the supported late collision by source, no claim about which agent versions advertise it.
