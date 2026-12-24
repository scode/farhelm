# The installer's "nothing was changed" refusal can follow the cleanup of an interrupted install

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When the app's updater hands over to an installer and the installation has changed in between, the installer refuses and
reports that nothing was changed. If an earlier install was killed, that same run has already deleted the earlier run's
leftover folders and may have moved the previous app back into \~/Applications. The recovery itself is wanted and
approved; the message and the rule are inaccurate.

## Details

Bucket: `other`. Inaccurate text and a rule conflict. No harm to the installation was found.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `desktop-3/f6`. Source and contract analysis only, unless the text says otherwise.

Coverage check when recorded: R-1172X approves clearing a killed run's leftovers, so the recovery itself is accepted; it
does not mention exit 75 or its message. FILTER.md's rare-diagnostics filter fits the message alone, but not the wrong
rule text in R-S32AJ.

Location: `crates/farhelm-supervisor/src/installation/install.rs:311`

`Context::run` in `crates/farhelm-supervisor/src/installation/install.rs` calls `remove_own_leftovers` first, then
inspects, then compares the updater's expectation and returns `STATE_CHANGED` with '... changed since this update was
decided; nothing was changed'. `remove_leftovers` (`install.rs:1223-1272`) deletes this module's stage and trash folders
and, if Farhelm.app is absent and a stage holds 'previous', renames it back to Farhelm.app. Before that,
`take_compat_lock_folder` removes a marked leftover lock folder. The inline comment at the comparison also says it
happens 'before anything changes'. `SHARED/updater-installer.md` R-S32AJ says the comparison is 'before changing
anything' and that on a mismatch the installer 'changes nothing and exits 75'. R-3BARK in the same file says recovery
'still happens before inspection', but only about the floor gate.

Route: the updater takes its locked read; a Terminal install then changes the installation and is killed while its trash
folder is still beside the app; the updater's installer takes the lock, deletes that trash and exits 75.
`an_update_runs_only_if_the_installation_is_as_expected` (`install/tests.rs:799`) asserts only that the Installed record
is unchanged, with no leftovers present, so it does not cover this.

Not affected: exit 74 has one producer, a busy installation lock, before the lock folder, recovery or any write inside
or beside the app. Neither status can follow this run's update, rebuild, ownership record, Installed record or Terminal
link writes. `scripts/install.sh` may by then have created \~/.local/bin and \~/Applications, and removes its staging
folder on exit. The updater treats both as a quiet retry, which is safe after recovery.

Fix: say in R-S32AJ that recovery of an interrupted run comes first, as R-3BARK does, and word the refusal as 'this
update changed nothing' or similar.

Confidence: confirmed from source.

Possible cover: R-1172X (`crates/farhelm-supervisor/src/installation/INTERNALS.md`) approves clearing a killed run's
leftovers 'at the next run', so the recovery is accepted, but it does not mention exit 75 or its message. R-3BARK gives
the order for the floor gate only.
