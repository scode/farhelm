# A Launch press in New or Clone can send a template applied after the form the user saw

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The user picks a template while New is still loading its model list, so the template waits. If they press Launch just as
the list arrives, the session can start with the template's agent, permissions, folder or prompt, although the form
still showed the old choices. Replace with and Restart with guard against this.

## Details

Bucket: `other`. The window is about one frame, the user had just asked for that template, and nothing existing is
stopped or deleted. A template that sets YOLO still brings up the host's question unless the host is set not to ask.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-templates-2/l4`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: `R-TZDNA` covers only a Launch press that comes before the waiting template applies.
`FILTER.md`, "Races a person would have to win inside a sub-second window", is close, but the template can change the
host, folder or permission of a real launch, which its exclusions name.

Location: `crates/gui/farhelm-gui/src/launcher/view.rs:1208`

apply_batch queues a batch while the catalog read is out (view.rs, waiting_batches) and read_catalog applies it when the
read answers (view.rs:500-535). apply_now raises template_revision only in Restart with and Replace with
(view.rs:1208-1215), and only those modes capture a SourceAction, which shown_consent checks (view.rs:1531). In New and
Clone the footer handler calls press_at(None, ..) (view.rs:3318) and Enter goes through press_current to the same place;
press_at then takes SourceConsent::default() and submit builds the request from the live draft. The only frame checks on
that path are the automatic folder (accepts_default_folder) and the custom agent chips. So a click delivered to the old
frame's handler, or an Enter for which GPUI redraws without presenting, sends the edited draft. The hook setup question
has the same gap in New: continue_launch compares readiness and destination, not the draft, and apply_now withdraws its
shown launch only in the two guarded modes.

How to verify: read those lines; a test would hold the catalog, press a number key, answer the catalog, then use the
already drawn Launch handler.

Fix: count applied batches in every mode and require the pressed frame to have shown the current count.

Confidence: confirmed from source, not observed running.

Possible cover: R-DT3YT (crates/gui/farhelm-gui/src/prompt/CONTRACT.md) is the rule it departs from. R-TZDNA covers only
a Launch press that comes before the batch applies, which drops it. The SourceAction comment (view.rs) limits the guard
to the modes that end a session, but no rule found accepts the gap for New.
