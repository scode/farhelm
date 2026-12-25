# A template with only an effort, permissions or a wrapper is refused unless an agent is chosen first

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Farhelm invites users to keep small templates that set one thing, such as "high effort", and combine them with others. A
user puts such a template on key 1 and their agent template on key 2. The sequence 1, 2, Enter opens New with nothing
applied and "Not launched. Template "high" was not applied: its effort needs an agent type, and none is chosen",
although the next template in the same sequence chooses one. The sequence 2, 1, Enter works. The message does not
mention order.

Pressing key 1 alone gives the same refusal. The help on that key says that its shortcut opens the session launcher with
this template applied, and the editor says "Another template can supply choices this one leaves out." Neither is true
for this kind of template.

## Details

`apply_template` (`crates/farhelm-proto/src/launcher.rs:1099-1141`) refuses a model, effort, permissions, permission
flags or wrapper prefix while no agent is chosen; a model that only one agent offers is the exception, because it picks
its agent. New preselects no agent, so a launch from the page always starts there. `check` in
`crates/gui/farhelm-gui/src/templates/apply.rs` folds the batch one template at a time and stops at the first refusal,
so a later agent does not help. `on_the_page` (`crates/gui/farhelm-gui/src/templates/dispatch.rs:408-441`) then shows
New on its bare prefill. A template that holds only a first message is accepted without an agent, for this very reason.

The promises are `key_help` (`crates/gui/farhelm-gui/src/templates/shortcuts.rs:236`), which gives one sentence for
every partial template, and the editor's hint (`crates/gui/farhelm-gui/src/templates/editor.rs:1161-1166`). The editor
offers these fields without an agent on purpose (`crates/gui/farhelm-gui/src/templates/fields.rs:195-222`), and Save as
template can store the same shape.

Fix: judge a missing agent after the whole batch, or fold the batch's agent first; when no agent arrives, keep the
choices in New and show the banner about combining templates. If the refusal stays, it should say to put this template
after the one that chooses the agent, and the key help and the editor should say the same. Verify both orders of a
two-template sequence, and the partial template's key alone.

Confidence: confirmed from source, not run. Suggested bucket: high; it defeats the documented way to use partial
templates in one of the two natural orders, and the interface promises the opposite. Two of the four reports suggested
other, because the refusal is visible and can be worked around.

Possible cover: none. R-S53ZM says that pressing such a key alone "opens New with the template applied and a prominent
alert banner", which this contradicts. R-DSP39, R-KP0KP and R-94924 specify ordered application and refusal in general.

Source: the whole-product user-experience review of the commit above; source analysis only.

Save as template makes such templates without a word. The user unticks Agent type, keeps Approvals and saves
(`SavePanel::refusal`, `crates/gui/farhelm-gui/src/templates/save_panel.rs:146-166`). The template list then marks the
template as one that opens New (`crates/gui/farhelm-gui/src/templates/rows.rs:139`), which suggests that it opens ready
to be completed. If the refusal stays, the panel should say, when Agent type is unticked and such a field is ticked,
that the template works only after an agent has been chosen.
