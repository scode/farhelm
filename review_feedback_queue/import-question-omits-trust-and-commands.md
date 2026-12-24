# The configuration import question does not say the file turns on trust, permissions or commands

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Importing a configuration file can turn on trusting folders without asking, let agents on imported hosts act or launch
in YOLO mode without asking, and install shell commands that run in every new checkout. The question mentions none of
that. It only says checkout settings and hosts are replaced. Host-specific commands are never shown in the app, before
or after.

## Details

Bucket: `highest`. The answer turns on consent to run code and act without asking that the question never names. The
omission and the writes are established. The harm needs a file whose contents the user does not know; for the user's own
export these are choices they already made, and then it is `other`. Recorded in the higher bucket because of that
uncertainty.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `helm-settings-1/f3`, `gui-settings-core-1/l1`. Source and contract analysis
only, unless the text says otherwise.

Coverage check when recorded: Possible cover: R-D49ES (CONTRACT/destructive-consent.md) says the question summarizes
'what it holds, whether it includes credentials, and the Farhelm version it was exported from' and warns that the import
replaces the active configuration. It does not mention trust, hook setup, permissions or the post-clone command, and
does not say that leaving them out is accepted.

Location: `crates/gui/farhelm-gui/src/settings/transfer.rs:937`

`store/config_bundle.rs` `CHECKOUT_UPDATE` 3256-3258 writes the all-hosts post-clone command, the five trust switches
and the Grok and Antigravity hook-setup consents from the file; `CHECKOUT_HOST_INSERT` 3260 writes per-host commands;
`SSH_HOST_INSERT` writes the five host permissions for every non-colliding SSH host (3345-3375). ConfigBundleInspection
and ConfigBundleCounts (`farhelm-proto/src/gui_api/config_bundle.rs` 87-148) carry only counts, versions, the
credentials flag and blockers, so `ImportSummary::render` (`transfer.rs` about 931-1058) cannot name them, and
`imported_line` (775) reports only counts afterwards. The same question does spell out outbound tunnels because of what
they expose, and importing resets tunnel consent. The store's own module calls the bundle untrusted input. R-MSEN9 is
titled 'Consent covers only what the prompt said'.

Route: Settings > Export & import > Import configuration, choose a file prepared by someone else or an old export,
Replace configuration; then launch a managed checkout (the command runs) or an agent in an unfamiliar folder on a host
that follows Settings (trust applied).

How to verify: compare the columns written with the fields of ConfigBundleInspection. Not observed in a running app.

Fix: have the inspection report whether the file enables folder trust, host permissions or hook setup and whether it
holds post-clone commands (a count for per-host ones, since R-8AK1X keeps their text out of the app), and say so in the
question.

What the import carries, by column: `post_clone`, `claude_trust`, `codex_trust`, `muse_trust`, `pi_trust`,
`antigravity_trust`, `grok_hook_setup` and `antigravity_hook_setup`
(`crates/farhelm-helm/src/store/config_bundle.rs:222-233`, written by `CHECKOUT_UPDATE`), and
`skip_session_confirmations`, `skip_host_setup_confirmation` and `skip_host_remove_confirmation` (:428-432). The five
per-host "without asking" permissions travel on SSH rows (:206, :373-393, :3249) and are cleared only on a row that
collides with this machine's identity (:1199).

The trust switches apply to local launches too (R-DAWVX), so the effect is not limited to imported hosts. The question's
only mention is the words "checkout settings" in `REPLACES_ALL` (`transfer.rs:825-831`).

Confidence: confirmed from source for the omission; the harm depends on where the file came from.

Possible cover: `CONTRACT/destructive-consent.md` R-D49ES lists what the question summarizes: 'what it holds, whether it
includes credentials, and the Farhelm version it was exported from'. It neither names these grants nor says leaving them
out is accepted. Templates and custom agents in the file can also carry commands and are shown only as counts.
