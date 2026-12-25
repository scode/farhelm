# Test checks the saved Tensorlake key while a different one is typed

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user pastes a new API key and presses Test before saving. Farhelm tests the old saved key and answers 'The key
works. It can see 3 sandboxes.' beside the new text. If the paste was wrong, they save it and replace a working key with
a bad one. If the old key has expired, they read its refusal and discard a good new key. One general help line says that
Test uses the saved key.

## Details

`test` in `crates/gui/farhelm-gui/src/settings/tensorlake_key.rs:562-600` sends no key and keeps the outcome beside the
typed text. Test stays available whatever is typed, and the answer does not say 'saved key'. The ntfy form has the same
design but shows a line while edits are unsaved: 'Unsaved changes: alerts and Send test use the saved settings until you
Save.' (`crates/gui/farhelm-gui/src/settings/ntfy.rs:426`).

To verify, read `test`. A fix tests the typed key when there is one, or shows a line like the one in the ntfy form and
says 'The saved key works'.

Confidence: confirmed from source.

Suggested bucket: `other`. The help states the rule, and Test after Save shows the truth.

Possible cover: R-DHQA5 specifies that Test uses 'the saved key, never unsaved text'. It gives no reason and does not
address an answer that leaves this out. `key-form-keeps-outcome-of-replaced-key.md` is about an outcome that outlives a
key change.

This came from the whole-product user-experience review. It rests on reading the source; nothing was built or run.
