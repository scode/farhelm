# When Tensorlake refuses Farhelm's SSH key, existing sandboxes show only a raw SSH error

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user removes Farhelm's SSH key from their Tensorlake account while tidying up, or creates a new key after damage and
does not run the registration command. At the next connection every sandbox becomes unreachable. Hosts says 'SSH could
not connect or log in to the host' and quotes 'Permission denied (publickey)'. Nothing names the Tensorlake key or
Settings. A new sandbox in the same situation gets a clear sentence: register the key with the command in Settings,
Tensorlake.

## Details

`AUTH_REFUSED_MESSAGE` (`crates/farhelm-helm/src/tensorlake/ssh.rs:182`) is used by the build
(`crates/farhelm-helm/src/tensorlake/shell.rs:35`) and by setup
(`crates/farhelm-helm/src/provisioning/tensorlake_backend.rs:69`). The live connection words its failure in
`crates/farhelm-helm/src/manager.rs:7664`, with no case for sandboxes, and the app adds no remedy to an unreachable host
(`crates/gui/farhelm-gui/src/hosts/identity/phase.rs:702`).

To verify, look at the DirectSsh arm for exit status 255. A fix uses the registration sentence when a Tensorlake host's
connection fails with the text that `ssh.rs` already recognizes as a refused key, and keeps SSH's own text after it.

Confidence: confirmed from source for the wording. The trigger is likely: that Tensorlake refuses a removed key at the
next connection was not checked.

Suggested bucket: `other`. It is uncommon, but it takes out every sandbox at once, and Farhelm already has the right
sentence.

Possible cover: R-5J4XP covers a refused key at launch only. `sandbox-identity-advice-names-ssh-settings.md` is about
changed identities.

This came from the whole-product user-experience review. It rests on reading the source; nothing was built or run.
