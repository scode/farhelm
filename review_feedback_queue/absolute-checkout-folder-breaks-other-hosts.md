# A default checkout folder written as a full path breaks other hosts and every new sandbox

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A Mac user sets the default checkout folder to `/Users/me/src`. Checkouts on the Mac work. Later they launch a
repository in a new sandbox and confirm the billed sandbox. It is built and connected, the launch then fails with "could
not create the checkout folder on this host: Permission denied", and the sandbox is deleted. Every further try costs
another sandbox and fails in the same way. On a Linux host over SSH the launcher shows the path as if it were fine, and
Launch fails with the same words. The message names neither the folder nor the setting, and "this host" reads as the
user's own Mac.

## Details

`checkout_config_for` falls back to the home folder of a sandbox or container only when no folder is stored
(`crates/farhelm-helm/src/sessions.rs:205-220`). `validate_root_path`
(`crates/farhelm-helm/src/checkout_config.rs:1681-1700`) accepts every absolute path, although its comment says an
expanded home path "would be wrong on every other host".

On a host, `resolve_checkout_root` treats missing parent folders as creatable without checking
(`crates/farhelm-supervisor/src/service/core.rs:10348-10382`), so the preview succeeds. Creation then fails with the
bare sentence at `:10512-10519`. The neighboring error at `:10337-10345` names both settings to change, so better words
exist. A new sandbox or container has no preview, only "Cloned inside the new environment once it starts"
(`launcher/view/checkout.rs:1083-1088`).

The setting's notes (`settings/checkouts.rs:29-31`, `launcher/view/checkout.rs:96-98`) do not say that new sandboxes and
containers follow it, and the docs say these sessions "already have a checkout folder built in and need no setup"
(`website/src/content/docs/docs/using/start-a-session.mdx:142`). On the command line, `checkout-config set-root ~/work`
stores the expanded path, because the shell replaces `~` first.

A fix puts the path and the advice of the neighboring error into this one, suggests `~/...` when a saved default lies
under this machine's home folder, and in a new sandbox or container either uses the default only when it starts with `~`
or refuses before anything is created.

Confidence: confirmed from source. That the sandbox's user cannot create `/Users` or a folder under `/home` rests on
that user being unprivileged and was not observed. A container whose user is root would create the folder.

Suggested bucket: `high`. An ordinary setting makes every repository launch in a new sandbox fail after billing starts,
and the message does not lead to the cause.

Possible cover: `R-G5A4N` and `R-GMYWK` specify that sandboxes and containers use the default folder, and `R-7WKAX` and
`R-1NYXP` that a preview creates nothing. None discusses a path that cannot exist there.

This came from the whole-product user-experience review, by reading source. Nothing was run. The defect is still there
on main at f3cacd97a.

New containers and sandboxes meet this as well, and there the user cannot give the new host a folder of its own in
advance. `create_in_session_sandbox` (`crates/farhelm-helm/src/sessions.rs:1817`) asks for the folder preview only once
the machine exists, and `finish_session_launch` (`crates/farhelm-helm/src/provisioning/tensorlake_add.rs:1270`) then
deletes the new machine. The launcher should show the folder before the launch, and the failure should name Settings,
Checkouts. R-04S18 is the rule to compare.
