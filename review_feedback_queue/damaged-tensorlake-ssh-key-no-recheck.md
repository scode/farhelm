# The advice for a damaged Tensorlake SSH key cannot be completed on its own page

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user opens Settings, Tensorlake and reads that Farhelm's SSH key is incomplete or unreadable, and that they should
remove the folder and create a new key. They remove it and come back. The red line is unchanged and there is no button
to create a key or to look again. Only closing and reopening Settings helps, and nothing says so.

## Details

In the unavailable state the section draws only the failure
(`crates/gui/farhelm-gui/src/settings/tensorlake_ssh_key.rs:274-282`), and `create` runs only when no key exists
(`:160`). The account is read once each time Settings opens. The text comes from
`crates/farhelm-helm/src/tensorlake/ssh_key.rs:182-188`. The help above it still speaks of 'the command below', although
no command is shown.

To verify, read those places. A fix adds a Check again button in this state that reads the account again.

Confidence: confirmed from source.

Suggested bucket: `other`. It is rare, and reopening Settings recovers.

Possible cover: R-31RCP and R-6NSQC say that a damaged key is reported and never replaced. They do not address checking
again. `unreadable-ssh-key-test-missing-case.md` is a test gap.

This came from the whole-product user-experience review. It rests on reading the source; nothing was built or run.
