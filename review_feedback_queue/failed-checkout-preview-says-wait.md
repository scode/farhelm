# After a failed checkout folder lookup, Launch says to wait for a path that will never load

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The user picks a repository for a managed checkout and the host is slow, so the folder lookup fails. Farhelm does not
retry and offers no Retry button. Launch says to wait for the folder path to load, and the main action still calls the
folder 'preview pending'. Waiting does nothing; the user has to guess that picking the repository again or changing the
name asks again.

## Details

Bucket: `other`. The launch is blocked with wrong advice, but the host's error shows on the Folder line and picking the
repository again gets past it. Nothing is lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-launcher-env-1/l7`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: No rule accepts it. The doc comment on WAIT_FOR_PREVIEW describes the shared wording.

Location: `crates/gui/farhelm-gui/src/launcher/request.rs:465`

Supported by source, not run. The helm bounds the preview and answers a timeout
(crates/farhelm-helm/src/sessions.rs:4114-4137), so a transient failure reaches the launcher as an ordinary refusal.
crates/gui/farhelm-gui/src/launcher/view/latest.rs keeps an answer, a refusal included, for the unchanged key, and
follow() asks again only when the key changes, so follow_preview (checkout.rs:391-396) sends nothing more. The key
(checkout.rs:352-376) changes on a new pick, a name, agent or host edit, a reconnect, a newer configuration revision, a
lost race or a checkout-folder save, none of which follows from a timeout. request.rs:463-466 returns WAIT_FOR_PREVIEW
for Preview::Failed as for Preview::Waiting, and checkout.rs:1145-1147 words a failed preview as '(preview pending)'.
The Folder line itself does show the host's error (checkout.rs:1092-1099), so the cause is visible, but the refusal
beside Launch contradicts it and names no way forward. Only the launcher's own stale-preview error says 'Pick the
repository again'. This falls short of CONTRACT/global.md R-0GZCQ ('Every failed operation surfaces a concrete,
actionable error').

The same applies after a hidden quick launch whose preview timed out: New is shown with the error and the same dead-end
refusal.

Verify: read latest.rs follow() for a kept refusal. checkout_tests.rs
a_checkout_launches_only_with_a_repository_and_a_current_preview currently asserts the same words for Waiting and
Failed.

Fix: give Failed its own refusal that points at the Folder error and says how to try again, or add a Retry that bumps
checkout.retry, and stop calling a failed preview pending.

Confidence: confirmed by source.

Possible cover: the doc comment on WAIT_FOR_PREVIEW (request.rs, just above line 223) says a failed preview says this
too, as the old launcher did; no rule was found that accepts it.
