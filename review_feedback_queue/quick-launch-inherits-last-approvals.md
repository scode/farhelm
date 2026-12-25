# A template key starts in the permission mode and wrapper of the last launch, unseen

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A template looks like a fixed recipe behind one key. If it does not store permissions or a wrapper command, a quick
launch takes them from whatever was launched last. A user's "daily" template has always started its agent in the guarded
mode. After they launch one unrelated session in YOLO, the same key starts the agent in YOLO. After one launch with the
wrapper "aws-vault exec prod --", a template for that agent starts inside it. It works the other way too: a template
that usually asks for approval can start in another mode.

No form is shown, so nothing says which mode was used before the agent is running. "Save as template" leaves these
fields unticked when they were only remembered, so ordinary use produces such templates, and the editor says only
"Fields not shown are left as is." A host that asks before YOLO, which is the default, still asks. A host where the user
turned the question off starts at once.

## Details

`new_draft` (`crates/gui/farhelm-gui/src/launcher/entry.rs:590-600`) puts the helm-wide remembered permission into the
draft, and a quick launch applies its templates to that draft (`new_prefill`, `:179`;
`crates/gui/farhelm-gui/src/templates/dispatch.rs:408-441`). Choosing the template's agent loads the remembered wrapper
for that agent (`crates/gui/farhelm-gui/src/templates/apply.rs:537`,
`crates/gui/farhelm-gui/src/launcher/draft.rs:907-910`). `record_launch_history`
(`crates/farhelm-helm/src/store.rs:215-325`) stores one permission for all agents and one wrapper per agent from every
accepted explicit launch, template launches included. The editor's hint is
`crates/gui/farhelm-gui/src/templates/editor.rs:1161-1166`. No permission banner is raised either: a remembered mode
chosen before the first agent is not treated as an escalation (R-5RZZ4), and a launch out of sight has no banner.

Fix, either: a launch that never shows New uses the agent's own defaults for permissions and wrapper when no template
sets them; or today's rule stays, the inherited mode and wrapper are named before the start, and the editor says that
unset permissions and wrapper follow the last launch. Verify: launch once in YOLO, then quick launch a template that
sets only an agent, on a host with the YOLO question turned off.

Confidence: confirmed from source, not run. Suggested bucket: `highest`, uncertain. One key can start an agent without
approvals, or inside a remembered wrapper such as "aws-vault exec prod --", which the user did not choose for that
launch and is not shown before it starts. The wrapper half needs no special setting, and no question covers it. The
permission half needs a host where the user turned off the YOLO question. Comparable findings were kept in `high`
because the form showed the changed mode, and here no form is shown. The argument for `high` is that each part is
specified and that hosts ask before YOLO by default.

Possible cover: R-GGHZ4 says that fields a template omits "keep the launcher's current values", which describes a form
the user can see. R-SAH4H, R-RMC2Y, R-ATHWC, R-CM2KA and R-VB8K5 specify the parts. None says why this is acceptable
when no form is shown.

Source: the whole-product user-experience review of the commit above; source analysis only.
