# The Templates shortcut hint and three loading lines reach screen readers as empty statuses

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When a quick-launch or number-key shortcut has no template to start, the Templates dialog opens with a line explaining
why. A screen reader finds an empty status there. The same goes for the 'Loading recipes…' and 'Loading credentials…'
lines in Settings and the 'Loading credentials…' line above the credential pickers.

## Details

Bucket: `other`. Four short status lines are missing for screen reader users. Nothing is lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-components-3/f3`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: None of these lines is among R-R42A3's named gaps.

Location: `crates/gui/farhelm-gui/src/templates/dialog.rs:1457`

Each of these elements sets the role but no aria_label or value, and its words are a plain string child, which GPUI does
not put in the accessibility tree (vendor/gpui/src/elements/text.rs:183-189: only text with an id gets a role; the
reason is also written at host_text.rs, HostSentence::render). Places: templates/dialog.rs:1453-1459 (templates-hint,
text from Hint::text at 144-158); settings/recipes.rs:740-742 (recipes-loading); settings/credentials.rs:710-713
(credentials-loading); settings/named_credentials.rs:196-200 (the loading line for the recipe editor and host settings
pickers). The three loading lines draw through choices::help (settings/choices.rs:706-713), whose child is a plain
SharedString. R-R6TZG (CONTRACT/keyboard-focus.md) requires all warning and status text to be exposed; R-R42A3 lists the
known gaps, and these are not among them. Not affected, though they also set no name on the status itself:
templates-editor-status and templates-undo-notice (their child is a HostSentence, which names itself as a label) and the
terminal hint band (trust_band.rs copy() names itself). How to verify: read the accessibility record for each id and see
a status with neither name nor value. Existing tests check only that the loading lines are drawn (recipe_tests.rs:899,
credential_tests.rs:801, recipe_credential_tests.rs:209). Fix: give each the shown words as aria_label, as the
neighbouring status lines do.

Reviewer's bucket suggestion: other; it affects screen-reader users only, in less important places than the quick-launch
sequence pill, which has the same defect. Confidence: confirmed from source; not observed running.

Possible cover: none known.
