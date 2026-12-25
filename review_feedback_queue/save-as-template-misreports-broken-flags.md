# Save as template says custom flags are missing when they only have an unclosed quote

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user picks Custom permissions in New, types flags with an opening quote and forgets to close it, then presses Save as
template. The panel opens as if all were well and lists the approvals as just "Custom". After naming the template and
pressing Save, they read "Custom permissions need permission flags", while the flags they typed are in the form above.
Nothing mentions the quote.

## Details

`snapshot` (`crates/gui/farhelm-gui/src/templates/apply.rs:123-125`) leaves out flags that do not parse. The checklist
then has no words to show for them, and `Draft::refusal` (`crates/gui/farhelm-gui/src/templates/fields.rs`) calls
`check_permission_flags` without any, whose answer for that case is that flags are needed
(`crates/farhelm-proto/src/launch.rs:1352-1354`).

`open_save_panel` (`crates/gui/farhelm-gui/src/launcher/view/save.rs:44-59`) already refuses a wrapper prefix that does
not parse, with the parser's own reason, before the panel opens. The flags get no such check.

To verify, read those functions; nothing was run. A fix adds the same check for Custom flags, using the error from
`split_permission_flags`.

Possible cover: R-QTED7 wants incomplete quotes refused "with a clear message", which this message is not.

Confidence: confirmed from source, not run. Suggested bucket: `other`; the user can recover and nothing is lost. This
came from the whole-product user-experience review at the reviewed commit. The problem is still in the source on main as
of 2026-12-24.
