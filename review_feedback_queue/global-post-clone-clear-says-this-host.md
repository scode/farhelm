# Turning off the all-hosts post-clone command says it was turned off for this host

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Turning off the post-clone command for every host from the command line prints a confirmation saying it was turned off
for one host. Someone reading it can believe the other hosts still run the command.

## Details

Bucket: `other`. Wrong confirmation text; the stored value is correct and `show` reports it properly.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-settings-1/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-QCSJ1 covers only what an empty per-host command means.

Location: `crates/farhelm-helm/src/checkout_config.rs:1797`

`checkout_config_cli`'s SetPostClone arm (`checkout_config.rs:1794-1804`) picks its text only from `command.is_empty()`,
giving 'set post-clone override to empty (disables the hook for this host)' whether host is Some or None. For the global
scope `after_write` (1814-1822) prefixes 'global: ', so the output is 'global: set post-clone override to empty
(disables the hook for this host)'. `resolve_snapshot` (1647-1675) shows a global empty string disables the command for
every host without its own override, and `render_show` already words the two scopes differently (`post_clone_line`,
`global_line_disabled_aware`).

Verify by reading the arm; no scope test is involved.

Fix: choose the wording from host, for example 'disables the hook for hosts without their own command' when global.

Confidence: confirmed from source.

Possible cover: none known (R-QCSJ1 covers only the per-host meaning).
