# The launcher omits the logout warning in Replace with and Restart with for an existing container

Reviewed commit: be0ae95235d55dc8931d12e6512b2c0927355b5f

## TLDR

The launcher omits the logout warning in Replace with and Restart with for an existing container.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `systemd-3/l10` at `crates/gui/farhelm-gui/src/launcher/view.rs:2853-2887`.

The omission is specific to held destinations. Under crates/gui/farhelm-gui/src/launcher/, entry.rs:288-298,322-339
opens both forms for eligible environment sessions. draft.rs:622-631,639-661,667-688 leaves target absent, so
view.rs:2849-2854,2866-2887 skips the only call to lingering_warning even when the underlying place has a definite off
reading. entry.rs:534-542 shows how the host provides the environment target.
CONTRACT/environments-containers.md:276-280 names the launcher without a New container restriction and R-ZKWC6 keeps
these sessions on the same container. A user returning to an existing container after the account setting changed can
miss the warning. Display the same warning by resolving the held host’s environment to its place without changing the
launch draft, or explicitly narrow the launcher promise if only new environments are intended.

Suggested bucket: other, missing advisory on two launcher paths. The omission is certain, while intended coverage of
held destinations merits clarification.

Confidence: confirmed by source, no execution.

Possible cover: R-2D97P describes New container fields but does not limit R-8A4M7.

Proposed drop: none
