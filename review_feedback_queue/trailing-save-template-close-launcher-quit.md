# Save as template can close the launcher while Quit still directs users to its open prompt

Reviewed commit: 8bf54d0e44da6fdbc9f56c8bf5325e2f91f6d35e

## TLDR

If a template finishes saving while the exit warning is open, Cancel may return to a page with no launcher even though
the warning directs the user there.

## Details

Review composer-3/l5 at 8bf54d0e44da6fdbc9f56c8bf5325e2f91f6d35e

Discovery adds a second invalidation path (l7). Observing closure alone is insufficient. Type a prompt before the model
catalog answers, choose a template explicitly replacing it, and request native close while that pick waits. Under
CONTRACT/templates.md:255–267 the pick applies on the catalog answer. launcher/view.rs:1538–1549,626–665,1581–1632 and
templates/apply.rs:291–299 install a loaded prompt on the still-open entity. launcher/draft.rs:1132–1134 resets the
origin, removing it from launcher/launch.rs:338–343. launcher/view.rs:1403–1443 notifies Launcher, which
prompt.rs:2218–2227 does not observe. With no further push the question can keep counting a replaced draft. Relay draft
changes too, or watch the open launcher as well as closure. This does not establish loss beyond the chosen replacement.
Synthesis confirms operations.rs:737–739,1359–1366,1424 orders the store effect before the separate callback. The
settlement notification belongs to Operations, neither of the two entities watched by the question. R-QYKWR expressly
says the store already holds the template on reply. Revised to include line 238, where the subscription is installed.
Source only, under crates/gui/farhelm-gui/src/. Trace a template save with an edited prompt, native close before its
reply and a template push before completion. templates/save_panel.rs:262–263,298 and launcher/view/save.rs:139–153 close
the launcher on success even after the user moved on. desktop/quit.rs:205–206,235–238,267–270 keeps the warning and
observes the launch slot. launcher/view.rs:306–308 removes Shown after closing without notifying the slot.
prompt.rs:2218–2227 observes only store and slot. With no further push the stale recovery advice remains until Confirm
rechecks at prompt.rs:938–945. Notify the slot when removing Shown or observe launcher closure in the warning. Check
warning wording before a press after a successful template save, including a save omitting the prompt.

Suggested bucket: other. The warning can be stale but the confirm check prevents a stale discard. Save already closes
the launcher independently. Confidence: likely. The window depends on no further store notification after the save
reply.

Possible coverage: R-QYKWR requires the launcher close but does not accept stale exit advice.
