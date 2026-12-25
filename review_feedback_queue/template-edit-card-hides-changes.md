# The card for an agent's template edit does not show what changes

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user has a launch template with a long prompt, a model, permissions and a folder. An agent asks to change it. The
card says "Change a launch template" and lists every setting as it would be afterwards. Nothing marks which one is new
or what it was before, and a setting the edit removes is simply not in the list. To judge the request, the user has to
remember the old template or open Templates and compare by eye while the card waits. If they allow it on trust, the old
version is overwritten. The changed line may be the permissions, going from guarded to YOLO.

## Details

Bucket: `high`. The card is where the user judges the change, and it hides the change. A template the user wrote can be
overwritten without undo, which could be argued into `highest`. It is not put there because the full result is shown and
the user allows it.

`write_template_for_agent` (`crates/farhelm-helm/src/agent_requests.rs:3509-3594`) holds the stored template in `before`
but builds `ApprovalAction::TemplateWrite` from the merged fields and a `replaces_existing` flag, so the window has no
old values. `template_facts` (`crates/gui/farhelm-gui/src/approvals/model.rs:886-985`) draws one row for each field that
is set. Merging can also drop fields the agent did not name, such as the custom agent when the agent changes, or the
permission flags when permissions are given (`merge_template_fields` in `agent_requests.rs`).

The app does this better on two neighbouring cards. A host edit shows "Alias now" and "New alias" (`model.rs:697-718`),
and moves of the quick launch mark or a number key name the template that loses them. An agent's host edit that changes
nothing is refused without a card (`agent_requests.rs:3810-3815`), while a template edit that changes nothing still
asks.

A fix sends the stored fields with an edit, marks changed settings with old and new values, lists removed ones, keeps
the whole template on the card, and refuses an edit that changes nothing. An older helm will not send the old fields, so
the window needs words for that case.

Confidence: confirmed from source.

Coverage: `R-Z7K9Q` and `R-V36Z3` require the whole resulting template on the card. Neither says that leaving the change
unmarked is accepted. `template-card-yolo-unwarned` covers how a YOLO setting is drawn on the same card.

From the whole-product user-experience review at the commit above. Source and contract reading only; nothing was built
or run. Line numbers are at that commit. Main at `f3cacd97a` still has the problem.
