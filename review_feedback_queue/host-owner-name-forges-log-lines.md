# A host can forge helm log lines through the unescaped owner name it reports

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When a host says another Farhelm manages it, the name it gives for that Farhelm is copied as-is into the error text and,
for background updates, into the app's log. A hostile or broken host can use a name with line breaks to write what look
like separate log lines.

## Details

Bucket: `other`. Only the log's integrity suffers and no wrong action follows. A host can already fill the log
(`R-JY959`). It crosses from the host into the helm's log, so a triager could call it security-relevant.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-provisioning-2/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: `R-JY959` accepts a supervisor filling the log with large messages, which covers size but
not forged lines. `R-GZX6D` requires bounding and escaping peer text but names only the host manager's diagnostics.

Location: `crates/farhelm-helm/src/provisioning/service.rs:554`

`owner_refusal` (`service.rs:554-559`) formats owner.tag raw; `probe_owned` does the same at `service.rs:1303-1314`.
HelmOwnerRefusal.tag is a plain String (`crates/farhelm-proto/src/lib.rs:3918-3923`) taken from the hello without
validation by the probe (`crates/farhelm-helm/src/provisioning/backend.rs:2918`, 2953-2960). Peer values beside it go
through `peer_text`, and `attach_refusal`'s doc says builds and identities must (`service.rs:480-484`).

Route to the log: automatic scan -> `plan_update_owned` observes `OwnedSupervisor` -> Refused(owner_refusal) ->
`crates/farhelm-helm/src/provisioning/automatic.rs:412` logs `%error`. The host reaches this by answering the sessions
connection with a version that needs an update and refusing the provisioning probe's hello with an owner.
tracing-subscriber 0.3.23 (Cargo.lock) escapes ESC, BEL, BS, FF, DEL and C1 characters and passes everything else
through, newlines included (its `src/fmt/format/escape.rs:22-45`), so the consequence is forged lines, not terminal
control.

Fix: peer_text(&owner.tag) here and in the two sibling messages; the same pattern is at
`crates/farhelm-helm/src/sessions.rs:921`, `crates/farhelm-helm/src/provisioning/uninstall_refusal.rs:80` and
`crates/farhelm-helm/src/client.rs:1361`.

Verify: a unit test giving `owner_refusal` a tag with a newline and an over-cap length.

Confidence: confirmed from source, not observed running.

Possible cover: R-JY959 accepts a supervisor filling the log with large messages, which covers size but not forged
lines; R-GZX6D requires bounding and escaping but names only the host manager's diagnostics.
