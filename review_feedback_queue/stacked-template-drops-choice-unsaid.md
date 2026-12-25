# A launched template sequence can drop an earlier template's effort or permissions without saying so

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user queues two templates in a sequence: one with an agent and the effort Max, and one that sets only a model that
does not take that effort. The session starts at the default effort. Another pair can start in a guarded mode although
the first template asked for approvals. In New the same two templates leave a line such as "Cleared effort because that
model doesn't support it." A sequence that launches directly never shows that line, so the user gets a session with
other settings than they queued. The guide says that a later template wins on the fields both set, so nobody expects a
field that only the first one set to disappear.

## Details

`replay` in `crates/gui/farhelm-gui/src/templates/apply.rs` collects the message, whose sentences come from
`crates/gui/farhelm-gui/src/launcher/draft.rs:1597` and `:1646`. For a direct launch it is stored on the hidden launcher
(`crates/gui/farhelm-gui/src/launcher/view.rs:480-482`) and drawn only in New's agent fields (`:2306`). A successful
launch closes the hidden launcher, so the text is seen only when the launch is refused.

Fix: show the sentence once the session opens, in the naming dialog or as a short notice, or open New instead of
launching when a queued choice was dropped. Verify with a dispatch test that queues two such templates and looks for the
sentence after the create succeeds.

Confidence: confirmed from source, not run. Suggested bucket: other; it needs templates that do not fit together, and
the session shows its real settings to a user who looks. A change to YOLO is mostly caught, because hosts ask before a
YOLO launch by default. Possible cover: R-8RFZD and R-DSP39 specify that incompatible choices are cleared, not that it
goes unsaid. `stacked-templates-raise-permission-unwarned.md` is about the missing red banner in New.
`template-model-step-hides-cleared-effort.md` is about one step overwriting the message.

Source: the whole-product user-experience review of the commit above; source analysis only.
