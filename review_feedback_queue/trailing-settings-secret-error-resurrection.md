# Credential editor (and sibling TensorlakeKey) filter refusal errors at render time by secret string equality instead of edit revision, resurrecting dismissed errors and retaining an extra copy of the secret

Reviewed commit: c5e3dae640616064022609bb380643f3a57920bb

## TLDR

In Settings → Credentials' secret editor (and in the Tensorlake API key form), editing the token field hides a Save or
Delete refusal only while the typed text differs from what was in the field when the refusal happened. Editing the token
back to its prior value—or typing a replacement token after a failed Delete and then clearing the field—causes the
previously dismissed error message to reappear.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Credential editor (and sibling TensorlakeKey) filter refusal errors at render time by secret string equality instead of edit revision, resurrecting dismissed errors and retaining an extra copy of the secret

Reviewer record `settings-close-and-search/f2` (finding, log line 5); location:
`crates/gui/farhelm-gui/src/settings/credentials/editor.rs:48-57,121-132`.

Reviewed commit: c5e3dae640616064022609bb380643f3a57920bb (pre-existing in in-scope file
crates/gui/farhelm-gui/src/settings/credentials/editor.rs, verified at eb65f30ac97ace103892d916d4adaabb1ef9858b;
identical sibling pattern in crates/gui/farhelm-gui/src/settings/tensorlake_key.rs:309-313,370-376) Suggested bucket:
other Confidence: confirmed proposed_drop: none possible_cover: none TLDR: In Settings → Credentials' secret editor (and
in the Tensorlake API key form), editing the token field hides a Save or Delete refusal only while the typed text
differs from what was in the field when the refusal happened. Editing the token back to its prior value—or typing a
replacement token after a failed Delete and then clearing the field—causes the previously dismissed error message to
reappear. Details: Surfaced by Turn 2 cross-group check against `host-creds-and-regression-tests` `f1`. In
`crates/gui/farhelm-gui/src/settings/credentials/editor.rs:48-51,121-132`, `Editor.error` is
`Option<(HostText, String)>`, storing the refusal message alongside `self.secret_value().to_owned()`. `Editor::error()`
(lines 127-132) hides the refusal at render time via `.filter(|(_, secret)| secret == self.secret_value())` without
clearing `self.error`. Because the comparison is by string equality rather than a monotonic edit revision: (1) if Save
is refused for token `T`, editing to `T2` hides the refusal, and backspacing to `T` resurrects it; (2) if Delete is
refused while the replacement secret field is empty (`""`), typing a replacement secret hides the Delete refusal, and
clearing the field back to `""` resurrects the old Delete refusal. The exact same pattern exists in
`crates/gui/farhelm-gui/src/settings/tensorlake_key.rs:313,371-376`
(`outcome: Option<(Result<SharedString, HostText>, String)>` filtered by `typed == self.key.draft().value()`), where a
refused Save, Clear, or Test resurrects when editing back to the prior text (or back to `""`). Notably, both forms
already use `DraftInput::edit_revision()` (`u64`, monotonic per edit) in `edit_revision()` (editor.rs:195,
tensorlake_key.rs:447) specifically so they can detect later edits without storing secret bytes
(`"without holding the secret's bytes"`). Note: pre-existing before c5e3dae640616064022609bb380643f3a57920bb (which
touched `credentials/editor.rs`). Bucket note: stale error resurrection causes minor UX confusion without data loss or
security boundary crossing (R-0T985; the secret is already held by `TextInputState`/`DraftInput` in the same editor), so
`other`. How to verify: in a credential editor test, trigger a Delete refusal with an empty secret field, type a
character into `credential-secret`, assert `credential-error` is hidden, backspace to empty, and observe
`credential-error` reappearing. Fix: store `self.secret.edit_revision()` (`u64`, or `(FocusHandle, u64)` in
`TensorlakeKey` since `empty_later` replaces the input) instead of `String` in `error`/`outcome`, so any edit
permanently retires the prior outcome without copying the secret bytes.

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `settings-close-and-search/f2` (finding), group `settings-close-and-search`, findings log line 5
