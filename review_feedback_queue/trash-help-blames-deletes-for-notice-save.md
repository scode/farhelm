# The Trash button says checkouts could not be deleted when only saving notifications failed

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If Farhelm reads a host's Trash but fails to save the matching notifications, the Trash button's help says some
checkouts could not be deleted, even though nobody tried to delete anything.

## Details

Bucket: `other`. A false statement that a later successful read clears.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-misc-3/l6`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-WC0GZ (`CONTRACT/checkouts-trash.md`) has the tooltip point to refusals the helm
reports; a failed notice save is not one. The doc comment on has_refusals includes the save failure on purpose, but the
sentence does not fit it.

Location: `crates/gui/farhelm-gui/src/trash/listing.rs:582`.

The helm answers a trash listing with `notice_error` ('Could not save shared notices. Open Trash again to retry.') when
recording the listing's notices fails (`crates/farhelm-helm/src/sessions.rs`, `list_checkout_trash`; the only failure is
the helm's own database work in `notices.rs` `observe_trash`). `Snapshot::has_refusals` (`trash/listing.rs:582`) returns
true for a host with only that error, and `help` then adds 'Some checkouts could not be deleted. Open the trash to see
why.' (`listing.rs:623`). The dialog itself words it correctly ('Couldn't update Notifications: ...'). `sync` also reads
each connected host once at startup, so the sentence can appear before the user has used the Trash. Fix: have the help
name the notification failure separately, or limit the sentence to kept notices. Verify: read the lines named;
`the_summary_and_help_say_what_the_trash_holds_and_who_frees_space` tests the sentence only with a refusal.

Confidence: confirmed from source for the wording; the write failure is not observed.

Possible cover: R-WC0GZ (`CONTRACT/checkouts-trash.md`) has the tooltip point to refusals the helm reports; a failed
notice save is not one. The doc comment on `has_refusals` includes the save failure on purpose, but the sentence does
not fit it.
