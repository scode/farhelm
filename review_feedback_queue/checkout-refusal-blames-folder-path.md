# A new checkout refused during launch preparation blames the folder path

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

If a custom agent disappears after the user chooses it for a new GitHub checkout, the helm can refuse the launch. The
launcher tells the user to review the folder path even when the path is fine. Changing the folder cannot bring the agent
back.

## Details

The launcher catches malformed built-in model IDs before launch. Other preparation errors still reach the same checkout
refusal path. In `crates/farhelm-helm/src/sessions.rs`, the block that prepares a fresh checkout also calls
`create_mode`. The helm can mark a failure there as never accepted with `FreshCreateUnaccepted`.

In `crates/gui/farhelm-gui/src/launcher/view/checkout.rs`, `refusal_suffix` adds the same folder advice to every marked
refusal with a repository selected. Keep the marker's own text out of the alert and give folder advice only when the
refusal concerns the folder or its preview.

To verify, have the helm refuse a new checkout because the chosen custom agent is gone. Read the full alert.

Confidence: confirmed from source. Suggested bucket: `other`. The real reason appears between two misleading messages.

Possible cover: R-QH0VN covers what the marker means for trying again, and R-3AJV4 the case of a folder that was taken
meanwhile. Neither covers these words for other refusals.

Found by the whole-product user-experience review. Source reading only.
