# Settings, Checkouts says command line changes show right away, but its values are read only once

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The hover help on the Checkouts page heading says changes from the command line or an agent show there right away. They
do not: after changing the default checkout folder or the post-clone command from the command line, the open page keeps
the old value until a save or until Settings is reopened.

## Details

Bucket: `other`. Wrong help text; a save over a stale value is refused, so nothing is overwritten.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-settings-core-2/l5`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-A39SS (preferences) does not list these fields.

Location: `crates/gui/farhelm-gui/src/settings/frame.rs:156`.

Section::has_live_choices returns true for Checkouts, so page_heading
(crates/gui/farhelm-gui/src/settings/frame.rs:468-473) attaches 'Changes from the command line or an agent show here
right away.' All three Checkouts settings come from routes the helm does not push. settings.rs show() makes the fields
and reads the spare switch once per opening, crates/gui/farhelm-gui/src/settings/checkouts.rs module docs say 'which the
helm does not push' and 'the section reads it once', and crates/gui/farhelm-gui/src/settings/checkout_field.rs sends a
read only at creation (334), on Retry (400) and after a save (542).
`farhelm helm checkout-config set-root / set-post-clone` (crates/farhelm/src/main.rs:1330-1400, 3024) opens the helm's
database directly: checkout_config_cli (crates/farhelm-helm/src/checkout_config.rs:1745) uses
HelmStore::open_existing_current_schema (store.rs:6616-6660), an ordinary read-write SQLite open with a busy timeout and
no check that the helm is stopped, and R-XXY10 speaks of a database 'another process owns'. So the running helm's app
shows the old value, and nothing in the command tells the helm. A save over a stale value is refused (R-C4076), so
nothing is overwritten; the user is only told something false and gets a refusal. Agent pages have the same mix: the
hint switches are pushed, while the trust and hook switches are read once per opening, but no command line writer for
those was found. R-A39SS covers preferences and does not list these fields.

Verify: open Settings > Checkouts, run set-root, hover the scope label.

Fix: return false for Checkouts, or read again when the page is shown.

Confidence: confirmed by source, not observed running.
