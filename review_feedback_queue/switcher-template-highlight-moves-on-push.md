# In the quick switcher's tl: search, a template saved elsewhere moves the highlight to another template

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The user types tl: in the quick switcher and arrows to a template. If an agent or the command line adds or removes a
template that sorts earlier, the highlight lands on a neighboring template, and Enter opens New filled from that one.
Nothing launches by itself.

## Details

Bucket: `other`. The moved highlight is visible except for about one frame, and Enter only opens New with another
template applied.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-list-nav-3/l1`, `gui-templates-2/f5`. Source and contract analysis only,
unless the text says otherwise.

Coverage check when recorded: R-NX2GG accepts using a stale control when the result is trivially undone, which closing
New is. Its examples are controls whose target changed, not a highlight that moves to another target.
(CONTRACT/helm-connection.md R-NX2GG)

Location: `crates/gui/farhelm-gui/src/session_list/quick_switcher.rs:739`

`Mode::Sessions` keeps self.selected as a position and `pick_selected` (`quick_switcher.rs:739-766`) indexes the live
template rows with it (rows.selected, :1174-1191). `template_rows::rows` reads the store each time
(`templates/rows.rs:113-141`) and the helm orders templates by name (`crates/farhelm-helm/src/store.rs`,
`launch_templates`, ORDER BY name), so a new name can land above the highlight. Cmd+J, the same card, was made to keep a
name for this reason (R-WN9TW: 'a pushed change never hands Enter to another template'; module docs). Clicks carry the
drawn name and are not affected (:967-973). Writers while the dialog is open: agent template verbs
(`crates/farhelm-helm/src/agent_requests.rs:848-869`).

Not claimed: for about one frame a key can act on rows drawn but not yet presented, which R-5NHH8
(`CONTRACT/helm-connection.md`) accepts ('An action taken in the sub-second window before the screen updates ... may be
carried out as delivered'). Mechanism: GPUI draws a dirty window before dispatching a key
(`vendor/gpui/src/window.rs:7249-7252`), so Enter sees the rows of the latest drawn frame, which may not have been
presented. R-G9KB0 (`CONTRACT/helm-connection.md`) says a key is 'ignored when that frame has not been shown yet';
neither template mode checks that (R-TS3VJ, `prompt::when_shown`). In tl: the moved highlight is used unseen for about
one frame. In Cmd+J, where a pick starts a session, it needs a list that showed nothing, or an exact name that has just
been pushed, which R-PZRJ5 makes the intended choice once shown.

Verify: tl:, Down, push a template sorted first; the highlight moves. No test covers it for tl:.

Fix: use the name-based choice in both template modes.

Reviewer's suggested bucket: other. The move is visible except for that one frame, and the tl: result is New with
another template applied, nothing launched.

Confidence: confirmed by source; not executed.

Possible cover: R-NX2GG (`CONTRACT/helm-connection.md`) accepts using a stale control when 'the result is trivially
undone', which closing New is; its examples are controls whose target changed, not a highlight that moves to another
target.

The selection code is `quick_switcher.rs:657-672` (selection()) and `pick_selected` is 753-762 for the template case.
The ordinary session rows are not affected in this way by template pushes. The module docs give 'a pick launches unseen'
as part of the reason for the by-name choice in Cmd+J, which hints that the difference is deliberate, but no rule
accepts it. R-ZQ9X6 states 'Focus follows the thing, not the position' for the session list. `template_list_tests.rs`
covers the by-name choice for Cmd+J only.
