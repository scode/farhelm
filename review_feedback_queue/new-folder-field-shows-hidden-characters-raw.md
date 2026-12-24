# New's prefilled folder and Replace with's copied name show hidden characters raw

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The folder New fills in comes from a session or a host's history, so another machine or an agent can have chosen its
characters. If the path holds invisible or right-to-left characters, the form shows it as if they were not there, or
reordered, so the folder shown is not the one the agent starts in. The name Replace with copies has the same problem.
Clone spells such characters out.

## Details

Bucket: `other`. The established effect is a misleading display; the launch goes where the draft says. Harm needs a
session or host with a crafted path and a user who trusts the field, which nobody has shown. That would move it to
highest, since R-07RYQ is a security rule.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-launcher-form-3/l4`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: The shown_text.rs module doc lists these fields as raw without a reason. R-07RYQ gives no
exception for fields.

Location: `crates/gui/farhelm-gui/src/launcher/view/shown_text.rs:164`

Input::spelling (shown_text.rs:162-177) returns Spelling::Editable for Folder and Name only when draft.mode is
Mode::Clone; otherwise Spelling::Raw, and present() returns as_typed(raw) (179-203). New's folder is seeded from
host-supplied values: the open session's cwd (view/history.rs settle_folder_default -> session_folder), the host's
history (remembered_folder), host_picker.rs:319 default_folder, and recent setups and saved folders through
take_history_folder. sync_fields (view.rs, 'pairs') writes that text straight into the text input. Replace with copies
the source's title through draft.rs seeded(), so its Name field is raw too; its folder is not affected, since a held
folder is drawn through HostSentence/HostText (view.rs:2719-2731).

The input does not make up for it: Farhelm's text_input.rs has no escaping, and the kit's only marking is
layout_whitespace_indicators (gpui-base-1.1.0 src/input/base/element.rs:2245-2297), which draws spaces and tabs only,
and only with show_whitespaces, false by default (state.rs:1134) and set nowhere in crates/gui.

R-07RYQ (CONTRACT/security.md:112 and 402) requires host-supplied text shown outside a terminal to be escaped 'wherever
the text appears and however it reached the helm', with raw PTY output as its only exception. The fix for Clone, commit
52cfce5c8, gives as its reason that 'A session's folder or name can contain invisible characters', which holds equally
for New's seeded folder and Replace with's name; it does not say why they were left out. shown_text.rs's module doc
lists 'the folder and name outside Clone' as Raw without a reason that covers seeded values. The launch action's name
and the folder dropdown escape the path, the field does not.

Verify: open New beside a session whose cwd contains a direction override and read the folder field's text.

Fix: use Spelling::Editable for Folder and Name in every mode, as Clone does.

Confidence: confirmed by source; not observed in a running app.

Possible cover: the shown_text.rs module doc (a code comment); R-07RYQ's test
every_spoofing_string_is_shown_escaped_and_kept_raw_for_editing concerns the value kept for editing, and the rule text
gives no exception for fields.
