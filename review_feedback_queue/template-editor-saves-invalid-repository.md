# The template editor saves a repository it cannot use, and every launch from it is refused

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

In a template set to a managed checkout, the user pastes a repository's web address or leaves off the owner. Save
accepts it without a word. Every later launch from the template is refused because the text is not `owner/repo`.

## Details

Bucket: `other`. The template fails with a clear message and one edit repairs it; nothing is lost or created.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-templates-3/l11`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: `R-MDN9D` leaves whether "the remaining fields fit the assembled launch" to application,
but that is the helm's check, and this text is refused whatever launch it is part of. `R-6BFEX` places the owner/repo
parse at application and says nothing about saving.

Location: `crates/gui/farhelm-gui/src/templates/fields.rs:534`

Editor::refusal (crates/gui/farhelm-gui/src/templates/editor.rs, 'Saving') runs check_template_shape, Draft::refusal and
name_refusal. For a Github destination, check_template_shape and check_stored_template_fields
(crates/farhelm-proto/src/launcher.rs) check nothing, and Draft::refusal's list of empty texts (templates/fields.rs, the
loop ending in 'or remove this field') only refuses the empty string. apply
(crates/gui/farhelm-gui/src/templates/apply.rs:330-344) then runs parse_github_repo on it and refuses the whole batch;
the test a_destination_that_is_not_a_repository_is_refused (apply_tests.rs:1133) shows both refusals. parse_github_repo
depends only on the text (crates/farhelm-proto/src/github_checkout.rs:214), so no launcher state makes such a template
usable on its own; the text is wrong at save time already. The two other ways to write a template do not store it: the
agent command line parses the flag with the same parser (crates/farhelm/src/main.rs, parse_checkout_repo; R-VEA30: 'with
the same repository spellings as create'), and Save as template offers only a repository the launcher has chosen.
R-MRGZF-style partial templates do not justify it: the field is present and invalid, not absent. The nearest rule,
R-BKGDB, speaks of 'Incompatible template fields'; whether an unparseable repository is one is a reading, so this is
reported as user-visible misbehavior, not a clear contradiction. Verify by source with destination
Github('https://github.com/a/b'): Draft::refusal(None) and check_template_shape both pass, apply refuses.

Fix: in Draft::refusal, refuse a Github destination that parse_github_repo rejects, with application's two sentences;
keep it out of the stored check so existing templates still load.

Confidence: confirmed from source, not observed running.

Possible cover: none known. Two similar gaps, where Save accepts what application always refuses, concern other fields:
a model on an agent that takes none, and a folder with a new environment. R-MDN9D
(crates/farhelm-helm/src/launches/CONTRACT.md) says of the shared save check 'Whether the remaining fields fit the
assembled launch is decided on application.' That covers the helm's check, not the editor's own (R-BKGDB, R-72V1B:
'other incompatible choices stay visible and refuse save until corrected or removed'), and this template is refused
whatever launch it is assembled into. R-6BFEX (templates/INTERNALS.md) places the owner/repo parse at application and
says nothing about saving.

Another route: switching the destination from Folder to Managed checkout keeps the text (`templates/editor/rows.rs`,
`destination`), so a folder path becomes the repository with no typing, and saves.
