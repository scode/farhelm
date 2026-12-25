# Save as template does not say that unticked approvals follow the mode last chosen in New

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user's New form shows Guarded, carried over from an earlier launch. They choose an agent and press Save as template.
The checklist shows "Approvals: Guarded" unticked and does not say what happens instead. They save the template for
quick launch. Days later they choose YOLO for one session. From then on the quick launch, which doesn't show the form,
starts the agent in YOLO. On a host that asks before YOLO launches the question still appears. On a host set not to ask,
nothing does.

## Details

`Candidate::from_draft` (`crates/gui/farhelm-gui/src/templates/save.rs:112`, `:143`) offers the permission whenever the
draft has one and ticks it only after the user's own choice. The panel's only guidance is "Choose what to include in
this template" and the help "Keep this approvals in the template". New and quick launches start from the remembered
permission (`new_draft`, `crates/gui/farhelm-gui/src/launcher/entry.rs:595-600`), which each successful launch with an
explicit choice updates (R-0S4WZ).

To verify, read those places; nothing was run. A fix adds a line at the unticked row, for example "Not included:
launches use the mode you last chose in New".

The bucket is `highest`, uncertain. An agent can run with fewer checks than the user believes they saved, which is the
consequence that puts `quick-launch-inherits-last-approvals.md` there too. Against it: the unticked row is correct as
drawn, and a new host asks before every YOLO launch until the user turns that off. If triage gives those points more
weight, both items belong in a lower bucket.

Possible cover: R-VB8K5 accepts leaving the row unticked ("a passive remembered value must not become a template edit").
It doesn't address telling the user what the template will use instead.
`cloned-command-preselects-template-approvals.md` is about the opposite default for clones.

Confidence: confirmed from source, not run. Suggested bucket: `highest`, uncertain. This came from the whole-product
user-experience review at the reviewed commit. The problem is still in the source on main as of 2026-12-24.
