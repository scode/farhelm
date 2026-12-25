# An agent making a launch template YOLO is shown as a plain grey chip

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user asks an agent to tidy a launch template, and the agent also sets its permissions to YOLO. The card lists the
template's settings, among them a small grey "YOLO" that looks exactly as "Guarded" would. On cards that start a session
the user has learned that YOLO is amber with a warning shield. They see nothing amber and press Allow. Sessions started
from that template now skip the agent's safety prompts.

## Details

Bucket: `other`. The word is on the card. On a host that asks before YOLO, the user is asked again when the template is
used.

`template_facts` (`crates/gui/farhelm-gui/src/approvals/model.rs:886-985`) adds the permission as an ordinary value and
the command's claim as the words "claimed YOLO". The card draws such values as chips without a warning color
(`approvals/card.rs:442-458`), where a launch's permission row uses the amber one (`card.rs:573-622`).

A fix draws YOLO, and a claim of YOLO, with the same amber chip and explanation as on a launch card. See
`approval-permission-chip-explains-nothing` for what those words should be.

Confidence: confirmed from source.

Coverage: `R-2SP52` requires the field and the claim to be shown and does not say how.

From the whole-product user-experience review at the commit above. Source and contract reading only; nothing was built
or run. Line numbers are at that commit. Main at `f3cacd97a` still has the problem.
