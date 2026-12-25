# Delete sandbox is offered during a slow Suspend or Resume and then refused in unclear words

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user presses Resume, Tensorlake is slow, and they decide to delete the sandbox instead. Delete sandbox is available
and asks its question. After they confirm, it says 'host 7 is busy with another operation, such as a setup, update or
uninstall, or an earlier removal'. They started none of these, and the app shows host numbers nowhere else.

## Details

`offers` allows Delete whenever no request of this window is out and the host is not being deleted
(`crates/gui/farhelm-gui/src/hosts/offers.rs:616-620`). It ignores `changing`, which already withholds Update and the
setup rerun and greys Resume. The helm refuses through `provision_lock_or_busy`
(`crates/farhelm-helm/src/hosts.rs:1704-1717`), because the change holds the host for up to 60 or 120 seconds. Suspend
and Resume have a plainer sentence for the same state (`crates/farhelm-helm/src/environment/lifecycle.rs:25`).

To verify, read `offers` for a host that is changing. A fix greys Delete sandbox during the change with help that says
why, and uses the host's name and the words suspend and resume in the refusal.

Confidence: confirmed from source.

Suggested bucket: `other`. Waiting resolves it.

Possible cover: R-Y79SG withholds competing lifecycle actions, setup and Update during a change and does not mention
Delete.

This came from the whole-product user-experience review. It rests on reading the source; nothing was built or run.
