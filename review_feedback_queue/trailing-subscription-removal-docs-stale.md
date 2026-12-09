# The parity checklist and text-input docs still describe the removed agent-login editor

Reviewed commit: 38a6c2c35642a4270d10519912e43c9a71387960

## TLDR

Documentation only. The GPUI parity checklist for Settings and hosts still says Settings → Credentials has an
agent-login editor (Codex's auth.json pasted or chosen through a file dialog) and that recipes have a Subscription mode,
and points at tests that no longer exist. The text input's module docs still name a credential as a user of the
multi-line field.

## Details

Bucket: `other`. From the trailing review of `b2d540a8..0707b891` (run bfc60e63-3574-41fe-ad2f-3f5afa0bed46). The
section below is the reviewer's record, copied from its findings log; line numbers are against the reviewed commit.

### Parity checklist and text-input docs still describe the removed agent-login editor and cite deleted tests

Reviewer record `c13/f1` (finding); location: docs/gpui/parity/settings-and-hosts.md:413.

Reviewed commit: 38a6c2c35642a4270d10519912e43c9a71387960

The commit removed the agent-login list, the Codex file picker and the recipe Subscription mode, and deleted the tests
a_chosen_codex_login_is_hidden_and_saved_only_on_submit, close_save_cannot_send_a_later_codex_file,
close_discard_cannot_drop_a_later_codex_file, switching_agents_empties_the_secret,
a_cancelled_file_dialog_frees_choose_file, and renamed switching_an_agents_mode_keeps_each_modes_draft,
claude_modes_keep_drafts_and_submit_only_the_selected_credentials and
codex_modes_keep_drafts_and_submit_exclusive_selections. At the tip 0707b8918,
docs/gpui/parity/settings-and-hosts.md:413-433 still says "Settings → Credentials is ported: the three lists, the
in-place editor with its write-only secret, the agent-login kinds with Codex's `auth.json` pasted or chosen through the
platform's file dialog" and names a_chosen_codex_login_is_hidden_and_saved_only_on_submit (line 424),
switching_agents_empties_the_secret (432) and a_cancelled_file_dialog_frees_choose_file (433); lines 1288-1291 name
claude_modes_keep_drafts_and_submit_only_the_selected_credentials,
codex_modes_keep_drafts_and_submit_exclusive_selections and switching_an_agents_mode_keeps_each_modes_draft and describe
"a local refusal for Subscription without a login" and "each login picker offering only its agent's logins". The parity
files are maintained (docs/gpui/parity/README.md: "Each area's port updates its own file"; recent fixes such as
182bf603e and 489e16bf2 edited this one), so the checklist now maps old Playwright cases to tests that do not exist.
Separately, crates/gui/farhelm-gui/src/components/text_input.rs:39-40 lists "a recipe or a credential" among growing-box
users; no credential editor uses TextInputState::new_growing any more (git grep new_growing finds only tests and other
callers). Verify with git grep on the test names. Fix: rewrite the Credentials and recipe-credential entries of the
parity file to say the agent-login cases were dropped with subscription logins (R-RCF9H) and point to the surviving or
renamed tests (switching_an_agents_mode_keeps_the_endpoint_draft,
claude_modes_keep_the_endpoint_draft_and_submit_only_the_selected_choice,
codex_modes_keep_the_endpoint_draft_and_submit_only_the_selected_choice,
a_close_save_does_not_send_a_token_typed_after_the_question), and drop "or a credential" from the text-input module
docs.

Reviewer's suggested bucket: other (documentation accuracy only; no product behavior is wrong).

Confidence: confirmed (git grep at the tip).

proposed_drop: none

possible_cover: none known

### Commissioner note: the intermediate state between #5218 and #5221

c13's reviewer set aside (c13/c1) that at 38a6c2c35 alone, the recipe editor silently dropped a saved subscription login
on any Save. The independent drop check agreed for released and tagged builds (no tag contains 38a6c2c35 without
df29491ef; the two landed 32 seconds apart, and schema 107 deletes those logins anyway). The only remainder outside that
agreement is a local or devbuild made from main in that 32-second window, recorded here for completeness; nothing needs
fixing.
