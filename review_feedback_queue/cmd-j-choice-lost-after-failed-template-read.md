# The Cmd+J template list forgets the chosen template after a passing failure to load templates

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

With the template list open and a template chosen, a passing failure to read templates makes the list come back with the
first template highlighted. Enter then starts a session from that one instead of the chosen one.

## Details

Bucket: `other`. The result is an unwanted session, but the changed highlight is on screen and the trigger is rare.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-list-nav-3/l2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-DCCV6 could cover the trigger in which the database read fails. It does not cover the
other one, a stored template this build cannot parse. (R-DCCV6 (healthy local filesystem))

Location: `crates/gui/farhelm-gui/src/session_list/quick_switcher.rs:872`

chosen() returns None whenever rows.templates is Err (`quick_switcher.rs:648-650`), and render stores that
unconditionally (`Mode::Templates` => self.choice = self.chosen(&listed), :872-875). One frame of 'Couldn't load
templates' therefore erases the choice. On recovery chosen() falls to listed.first(). If the user had used the arrows,
self.arrowed is still true, so a template named exactly the query also loses its preference (R-PZRJ5) although no edit
or arrow chose the first row.

The helm's side: a failed read changes only the collection's availability and keeps its entries and order
(`crates/farhelm-helm/src/ui_channel.rs`, diff, the Err arm), so recovery brings back the same rows with only the choice
lost.

Rule: R-WN9TW (`crates/gui/farhelm-gui/src/templates/INTERNALS.md`), 'The Cmd+J list keeps its choice as a template
name, so a pushed change never hands Enter to another template.' It is enforced by review only, and
`template_list_tests.rs` exercises adds, removes and edits but never availability.

Trigger: GET /api/templates fails when the database read fails or one stored template's fields cannot be parsed by this
build (`store.rs`, `launch_templates`). The second lasts until that template is fixed or deleted elsewhere.

Verify: open Cmd+J, Down, push Templates meta Unavailable, then Available; the highlight is row 1.

Fix: keep self.choice while the rows are Err.

Reviewer's suggested bucket: other. The result is an unwanted session, but the changed highlight is on screen and the
trigger is rare.

Confidence: confirmed by source for the state change; how often it happens is unknown.

Possible cover: R-DCCV6 (healthy local filesystem assumed) for the database-failure trigger only.
