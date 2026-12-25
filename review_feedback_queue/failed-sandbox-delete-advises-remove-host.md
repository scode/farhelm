# A failed sandbox deletion advises 'remove the host again', an action the screen does not have

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user chooses Delete sandbox and Tensorlake has a brief outage. The message says that the host stays in the list and
to 'remove it again to retry'. The menu has Delete sandbox and no Remove. A user who knows Remove from SSH hosts, where
it forgets the entry and leaves the machine alone, may fear that it would leave a billed sandbox behind. After a failed
launch, one message uses two more names for the same button.

## Details

The texts are at `crates/farhelm-helm/src/tensorlake/hosts.rs:638-643`, `:709-714`, `:756-768` and `:786-793`. Line 686
in the same function already says 'Try Delete sandbox again'. Hosts adds 'Couldn't remove this host: ' in front
(`crates/gui/farhelm-gui/src/hosts/remove.rs:400-440`), and a failed session deletion shows the text beside a Retry
button. After a failed launch, `crates/farhelm-helm/src/provisioning/tensorlake_add.rs:1345-1347` speaks of 'Delete
environment'. The label on screen is 'Delete sandbox' (`crates/gui/farhelm-gui/src/environment_ui.rs:675`).

The same words in Settings' list of leftover sandboxes are already recorded in
`leftover-cleanup-error-names-missing-host.md`, and the plan `replaced-key-keeps-sandboxes` corrects them there while it
keeps the present host advice for deletions from Hosts.

To verify, read those strings. A fix says 'Delete sandbox' in the host texts, or states only the fact and the reason and
lets each screen name its own button.

Confidence: confirmed from source.

Suggested bucket: `other`. The words are wrong on an uncommon failure, and the right button is nearby.

Possible cover: R-8ZHNE calls the action Delete sandbox, which these texts contradict.

This came from the whole-product user-experience review. It rests on reading the source; nothing was built or run.

A Delete of a session together with its sandbox, or of the last session in one, goes through the same host removal
(`delete_whole_environment`, `crates/farhelm-helm/src/sessions/sandbox.rs:511`, and `finish_seal_locked`, called at
297). The user deleted a session and may not know that a sandbox counts as a host. Without an API key the text says to
add the key and "then remove the host again". The row shows these texts without the name of the action.

When the environment is already marked for deletion, the advice is wrong in substance as well. The session's own Delete
is then refused, and Retry in Hosts is what works, so the text should point there. The busy refusal on this route names
a host by its number (`provision_lock_or_busy`, `crates/farhelm-helm/src/hosts.rs:1704`).
