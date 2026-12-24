# A required update's 'Sessions stay unreachable' line is not exposed to screen readers

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When a host must be updated before its sessions can be reached, the sidebar row says so in amber text. A screen reader
user hears only 'Update required; open Hosts for details' and is not told that the host's sessions stay unreachable
until then.

## Details

Bucket: `other`. 'Update required' is announced; only the consequence is missing for screen reader users.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-list-bulk-3/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-R42A3's list of accepted R-R6TZG gaps covers approval cards and the Add host request
only.

Location: `crates/gui/farhelm-gui/src/session_list/attention.rs:1070`

`identity_line` draws REQUIRED (`attention.rs:140`) as a plain div child with no id or role (`attention.rs:1070-1074`,
added at 1110). ListRow gives the open control an explicit role and `aria_label` (`components/list_row.rs`, render), and
its description is the same hover sentence. In the vendored GPUI a text element without an id has no accessibility role
(`vendor/gpui/src/elements/text.rs:183-189`) and only elements with an id and role enter the tree
(`vendor/gpui/src/element.rs:460-475`), so the line is not exposed as a child either. `row_element` builds the
accessible name from the state, a deletion reason, the current step and the setup warning, never from REQUIRED. The
Update button does not carry it: its name is 'Update host \<name>' and its help ends 'Update required - click to update'
(`hosts/update.rs`, hover and `accessible_name`). R-R6TZG (`CONTRACT/keyboard-focus.md`) requires that all consent,
warning and status text shown is exposed; R-X9NQB (`CONTRACT/hosts-ui.md`) says required updates say that sessions stay
unreachable. The tests pin the omission: `the_list_draws_one_row_per_host_with_its_words_and_action`
(`attention/tests.rs:949`) and `a_required_update_row_keeps_its_update_and_names_its_warning`
(`attention/tests.rs:1023`) assert the exact name without the line while checking only that the text is painted.

Verify: read the accessible name and description of `host-attention-open-<id>` for a skewed host.

Fix: append the REQUIRED sentence to the control's accessible name (or description) when the kind is a required update,
and extend those two tests.

Reviewer's suggested bucket: other. Nothing is lost and the state 'Update required' is announced; only the consequence
is missing.

Confidence: confirmed by source analysis; no screen reader was run.

Possible cover: none found. R-R42A3's list of accepted R-R6TZG gaps covers approval cards and the Add host request only.
