# A template's machine-and-folder choice is not rechecked if the host entry changes before Launch

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A template can name a machine and a folder on it, and Farhelm refuses to apply the host once its entry points elsewhere.
If the entry changes after the template was applied and before Launch is pressed, nothing refuses. A refused launch
reopened from its notice then starts the session in the same-named folder on the other machine.

## Details

Bucket: `high`. A session starts on a machine other than the one the template names, without a refusal. Damage to work
there is not established; if triage counts it, this is highest.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-launcher-form-4/f8`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-SAH4H says a template leaves the same trace as hand edits, and a hand-typed folder is
bound to nothing, so triage may read it as cover. R-N5PTQ points the other way.

Location: `crates/gui/farhelm-gui/src/templates/apply.rs:689`

apply.rs:663-668 finds the host whose recorded installation is the one the template names and calls choose_host.
apply.rs:689 then calls edit_folder, which clears folder_install (crates/gui/farhelm-gui/src/launcher/draft.rs:1283).
With no installation recorded, folder_moved returns false (draft.rs:1202-1211) and the moved-folder refusal
(launcher/request.rs:283-286) cannot fire, although the installation was known at apply.rs:664.

Route: a template launch is refused after the user moved on and waits behind its notice; the user adopts the host entry
onto another machine; the notice brings the same draft back; Launch.

Why wrong: CONTRACT/templates.md R-N5PTQ says a template names a host by install identity 'so a retargeted registry row
makes the host field inapplicable rather than silently aiming at the successor', and R-YX48Z (CONTRACT/launcher-flow.md)
says the installation binding is what guards against launching into another installation's same-named path. After
applying, the launch does silently aim at the successor.

Tests: apply_tests.rs a_host_is_matched_only_by_a_usable_install_identity covers matching at apply time only.

How to verify: follow edit_folder from apply.rs:689 to draft.rs:1283, then the refusal in request.rs.

Fix: when the template names both an ordinary host and a folder, set the folder bound to that host's Install.

Confidence: confirmed by source for the missing refusal and the route (a launcher held as Waiting::User no longer blocks
host changes, hosts.rs:1287-1292, and open_waiting rechecks nothing, launcher/launch.rs:1282-1302). Uncertain whether
R-N5PTQ is meant to reach past applying; its text speaks of the host field being inapplicable.

Possible cover: a Clone's folder and a Browse pick have the same gap from separate code (launcher/draft.rs,
view/browse.rs). R-SAH4H says a template leaves the same trace as hand edits, and a hand-typed folder is bound to
nothing, which a triager may read as covering this.
