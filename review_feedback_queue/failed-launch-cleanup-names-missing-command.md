# A failed launch whose sandbox or container could not be removed gives advice that does not match the app

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user launches into a new sandbox or container. The launch fails and Farhelm cannot remove the new machine either,
often because of the same network problem. The message says to open Hosts "to retry Delete environment or recover its
files manually". Hosts has no such command: it is called Delete sandbox or Delete container. For a sandbox the inserted
reason also says to "remove it again", though the user never removed anything. There are normally no files of the user's
to recover. What matters most is missing: a sandbox may still be running and costing money.

## Details

`finish_session_launch` joins the launch error, the cleanup error and one fixed sentence for both providers
(`crates/farhelm-helm/src/provisioning/tensorlake_add.rs:1344-1348`). The real labels come from `host_delete_label`
(`crates/gui/farhelm-gui/src/environment_ui.rs:673-678`). The cleanup errors come from the shared deletion code and are
worded for someone removing a host (`crates/farhelm-helm/src/tensorlake/hosts.rs:764` and `:791`). A reason that ends in
a period produces two periods.

`LAUNCH_ENDED_WITHOUT_A_RESULT` (`crates/farhelm-helm/src/provisioning/tensorlake_add.rs:338`) has a related flaw: it
says "Check Hosts for the named environment" and names none.

Fix: word the message per provider, for example "The sandbox <name> could not be deleted and may still be charging. Use
Delete sandbox in Hosts." Drop the sentence about recovering files, and give the cleanup reason without the advice meant
for host removal.

Confidence: confirmed from source. Suggested bucket: `other`, because the right command is recognizable once Hosts is
open.

Possible cover: R-DS5H8 and R-7EY82 specify the cleanup and that a leftover stays listed, not the words.
`leftover-cleanup-error-names-missing-host.md` is the same shared text reached from another place. The queued plan
`replaced-key-keeps-sandboxes` corrects other launch advice and leaves this sentence.

This came from the whole-product user-experience review. It was read in source and not run. The behavior is unchanged on
main at `f3cacd97a`.
