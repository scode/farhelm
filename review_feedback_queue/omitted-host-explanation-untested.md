# No test checks the line saying why Save as template leaves the host out

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Nothing is wrong for users today. When the chosen host has not been verified, Save as template leaves it out and says
why. If that line stopped appearing, every test would still pass, and users would save templates without a host and not
be told.

## Details

Bucket: `other`. Test defect; the behavior is present in the source.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-templates-5/f2`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/templates/save_tests.rs:403`

CONTRACT/templates.md R-0ZDVS says 'The omitted host comes with an explanation' and cites save_tests.rs
unchecking_a_field_and_choosing_fixed_change_what_is_saved and
a_template_name_keeps_its_kind_and_an_unidentified_host_is_omitted. The first saves on an identified host and reads only
the request body. The second is a test without a window: it checks candidate.fields.host is None and draws nothing. The
explanation is drawn by save_panel.rs:438-444 ('save-template-host-unidentified'), and that id appears nowhere else
under crates/gui/farhelm-gui/src. The behavior itself is present in the source; only its check is missing.

Verify: search for the id or its words in the tests.

Fix: open the panel on a host without a recorded identity, check the line is drawn and that the saved body has no host.

Confidence: confirmed from source.
