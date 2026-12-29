//! Uninstall remedies describe the host the user sees, without exposing state-machine labels.
//!
//! These functions choose words only. The service retains every admission check and
//! decides which refusals carry the typed permission to offer Remove instead.

use crate::manager::{HostState, peer_text};
use crate::store::HostKind;

pub(super) const REMOVE_INSTEAD: &str =
    "To stop using this host without uninstalling, choose Remove in this host's menu instead.";

/// Why the panel's uninstall does not apply to a Tensorlake host
/// (`HostKind::panel_uninstalls`): its removal deletes the sandbox, which is
/// the only way such a host goes. Answered as a "remove instead" refusal so
/// the UI offers the removal in its place.
pub(super) const TENSORLAKE_DELETE_INSTEAD: &str = "This host is a Tensorlake sandbox, so Farhelm \
     does not uninstall from it. Choose Delete sandbox instead, which terminates the sandbox and \
     deletes its snapshots";

/// A host entry's name, quoted for a sentence that points the user at it.
///
/// Matches the GUI's label for the reserved default name; other names keep the
/// user's alias.
pub(super) fn listed_name(name: &str, kind: HostKind) -> String {
    peer_text(match (kind, name) {
        (HostKind::Local, "this machine") => "Local (this machine)",
        _ => name,
    })
}

/// Explain why an answering host cannot be checked before uninstalling it.
///
/// Only these states offer Remove: no usable connection exists through this
/// entry, and removing the entry leaves the host untouched. A twin's name is a
/// fresh display-name lookup, never an authority to uninstall through that entry.
/// Its kind selects advice the other entry can actually carry out: the local
/// host has no uninstall action in the panel.
pub(super) fn unusable_host(state: &HostState, twin: Option<(&str, HostKind)>) -> Option<String> {
    let reason = match state {
        HostState::VersionSkew {
            peer_protocol,
            peer_build,
            our_protocol,
            our_build,
            ..
        } => {
            let host = peer_text(peer_build);
            let helm = peer_text(our_build);
            if peer_protocol < our_protocol {
                format!(
                    "Farhelm can't uninstall from this host yet: it runs farhelm {host}, which is \
                     too old for this helm ({helm}) to talk to, so Farhelm can't check whether any \
                     of its sessions are still running. Update the host first (its update button \
                     in the host list), then choose uninstall again. If Update refuses because \
                     Farhelm is too old to update, follow its manual removal instructions"
                )
            } else {
                // A development or prerelease label is not a stable upgrade target.
                // Parse the original build, before presentation escaping changes it.
                let target = semver::Version::parse(peer_build)
                    .ok()
                    .filter(|version| version.pre.is_empty() && version.build.is_empty());
                let update = match target {
                    Some(_) => format!("Update this helm to farhelm {host} or later"),
                    None => "Update this helm".to_string(),
                };
                format!(
                    "Farhelm can't uninstall from this host: it runs farhelm {host}, which is \
                     newer than this helm ({helm}), and this helm can't talk to it, so it can't \
                     check whether any of its sessions are still running. {update}, or uninstall \
                     from a helm that already runs that version"
                )
            }
        }
        // The host list spells identities unambiguously, including spaces.
        // Quoting them here would let the dialog collapse distinct values.
        HostState::IdentityMismatch { .. } => {
            "Farhelm can't uninstall from this host: the Farhelm install at its ssh destination \
             is not the one this entry was set up with, for example because the host was \
             reinstalled or the destination now reaches another machine. The host list shows \
             the recorded and reported identities. If it is the machine you mean, choose adopt \
             in the host's menu, then uninstall again; otherwise correct the destination in \
             the host's settings"
                .to_string()
        }
        HostState::OwnedElsewhere { owner, .. } => format!(
            concat!(
                "Farhelm can't uninstall from this host while another Farhelm ({}) manages it. ",
                "Use Take over in Hosts before uninstalling"
            ),
            owner.tag
        ),
        HostState::IdentityUnverified { .. } => {
            "Farhelm can't uninstall from this host: something answers at its ssh destination \
             but doesn't say which Farhelm install it is, so Farhelm can't confirm it is the \
             host you set up or check its sessions. Farhelm keeps checking, and this clears \
             once the host identifies itself; if the destination is wrong, correct it in the \
             host's settings"
                .to_string()
        }
        HostState::Duplicate { twin: owner, .. } => {
            let other = twin
                .map(|(name, kind)| listed_name(name, kind))
                .unwrap_or_else(|| format!("another entry (host {owner})"));
            let uninstall = match twin {
                Some((_, HostKind::Local)) => "To remove Farhelm from the helm's own machine, \
                    run farhelm uninstall there"
                    .to_string(),
                Some((_, HostKind::Ssh)) => format!(
                    "To remove Farhelm from that machine, choose uninstall on {other}, \
                     then remove this entry"
                ),
                // A sandbox has no uninstall; deleting it is how it goes.
                Some((_, HostKind::Tensorlake)) => format!(
                    "That machine is the Tensorlake sandbox of {other}. To stop using it, \
                     delete that sandbox, then remove this entry"
                ),
                Some((_, HostKind::Podman)) => format!(
                    "That machine is the container of {other}. To stop using it, delete that container, then remove this entry"
                ),
                // No twin means the registry no longer holds the entry that owned
                // the machine: it was removed, and this entry stays a duplicate
                // until Retry lets it connect (R-JWFRY's duplicate remedy). Pointing
                // the user at the removed entry would be advice they cannot follow.
                // Uninstall's ordinary checks still apply after the retry, so this
                // promises only that uninstall can be chosen again, not that it
                // will succeed.
                None => "That entry has since been removed: press retry so this entry \
                    can connect to the machine, then choose uninstall on this entry"
                    .to_string(),
            };
            format!(
                "Farhelm can't uninstall through this entry: it reaches the same machine as \
                 {other}, so nothing is connected through this one. {uninstall}. If this \
                 entry should point somewhere else, change its ssh destination in its settings \
                 and press retry"
            )
        }
        _ => return None,
    };
    Some(format!("{reason}. {REMOVE_INSTEAD}"))
}

/// Keep connection advice independent of internal retry phases and their spelling.
pub(super) fn not_connected() -> String {
    format!(
        "Farhelm can't uninstall from this host while it isn't connected, because it has to check \
     that none of its sessions are running. Reconnect the host, then choose Uninstall again. {REMOVE_INSTEAD}"
    )
}

/// A fresh probe must identify the machine whose sessions were checked earlier.
///
/// Retry lets the host list explain the current identity state, including when
/// either identity was missing. Do not promise both values will appear there or
/// imply that the install can be adopted inside the uninstall dialog.
pub(super) fn changed_identity() -> String {
    "Farhelm can't uninstall from this host: the Farhelm answering at its ssh destination \
         is not the install this entry has on record, so Farhelm can't tell it \
         is the same machine whose sessions it just checked. Choose retry in the host's menu \
         and follow what the host list then says, then choose uninstall again"
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Both protocol directions explain which side to update; development
    /// builds must never become a fictitious stable upgrade target.
    #[farhelm_testtrace::test]
    fn version_refusals_name_both_builds_and_the_correct_update() {
        for (peer, ours, build, remedy) in [
            (1, 2, "1.2.3", "Update the host first"),
            (
                3,
                2,
                "1.2.3",
                "Update this helm to farhelm \"1.2.3\" or later",
            ),
            (3, 2, "0.0.0-unreleased", "Update this helm, or uninstall"),
            (3, 2, "1.2.3-rc.1", "Update this helm, or uninstall"),
            (3, 2, "1.2.3+dev", "Update this helm, or uninstall"),
            (3, 2, "unknown\nversion", "Update this helm, or uninstall"),
        ] {
            let state = HostState::VersionSkew {
                peer_protocol: peer,
                peer_build: build.into(),
                our_protocol: ours,
                our_build: "0.9.0".into(),
                remediation: String::new(),
                known_manager: None,
                identity_unexpected: false,
            };
            let text = unusable_host(&state, None).unwrap();
            assert!(text.contains(&peer_text(build)), "{text}");
            assert!(text.contains("0.9.0") && text.contains(remedy), "{text}");
            assert_plain_remove_refusal(&text);
            assert!(!text.contains('\n'));
        }
    }

    /// An identity mismatch permits adoption; an unidentified install does not.
    /// Identities belong in the host list, where spaces remain distinguishable,
    /// rather than in this dialog's whitespace-collapsing refusal sentence.
    #[farhelm_testtrace::test]
    fn identity_refusals_keep_their_distinct_remedies_without_quoting_identities() {
        let recorded = "identity  old";
        let reported = "identity new";
        let mismatch = unusable_host(
            &HostState::IdentityMismatch {
                recorded: recorded.into(),
                reported: reported.into(),
            },
            None,
        )
        .unwrap();
        for identity in [recorded, reported] {
            assert!(!mismatch.contains(identity), "{mismatch}");
            assert!(!mismatch.contains(&peer_text(identity)), "{mismatch}");
        }
        assert!(mismatch.contains("host list shows the recorded and reported identities"));
        assert!(!mismatch.contains("no identity"), "{mismatch}");
        assert!(mismatch.contains("choose adopt") && mismatch.contains("settings"));
        assert_plain_remove_refusal(&mismatch);
        let unverified = unusable_host(
            &HostState::IdentityUnverified {
                recorded: "old".into(),
            },
            None,
        )
        .unwrap();
        assert!(unverified.contains("keeps checking") && unverified.contains("settings"));
        assert!(!unverified.contains("adopt"));
        assert_plain_remove_refusal(&unverified);
    }

    /// The entry to uninstall through is named as in the host list. Once that
    /// entry is gone, the refusal still names it by a fallback, but must not
    /// send the user to it: the remedy that works is Retry on this entry,
    /// then uninstall here.
    #[farhelm_testtrace::test]
    fn twin_refusals_name_the_other_entry_or_its_missing_entry_fallback() {
        let state = HostState::Duplicate {
            twin: 42,
            identity: "shared".into(),
        };
        let text = unusable_host(&state, Some(("build\nbox", HostKind::Ssh))).unwrap();
        assert!(
            text.contains(r#"choose uninstall on "build\nbox""#),
            "{text}"
        );
        assert!(text.contains("press retry"));
        // The shared closing sentence also says "press retry", so pin the
        // removed-entry advice's absence directly.
        assert!(!text.contains("has since been removed"), "{text}");
        assert_plain_remove_refusal(&text);

        let removed = unusable_host(&state, None).unwrap();
        assert!(
            removed.contains("same machine as another entry (host 42)"),
            "{removed}"
        );
        assert!(
            removed.contains("press retry so this entry can connect to the machine, then choose uninstall on this entry"),
            "{removed}"
        );
        assert!(
            !removed.contains("choose uninstall on another"),
            "{removed}"
        );
        assert_plain_remove_refusal(&removed);
        for (name, shown) in [("desk", "desk"), ("this machine", "Local (this machine)")] {
            let local = unusable_host(&state, Some((name, HostKind::Local))).unwrap();
            assert!(
                local.contains(&format!("same machine as \"{shown}\"")),
                "{local}"
            );
            assert!(local.contains("run farhelm uninstall there"), "{local}");
            assert!(!local.contains("choose uninstall on"), "{local}");
            assert_plain_remove_refusal(&local);
        }
    }

    /// Plain refusals explain reconnection without granting the Remove
    /// remedy reserved for the five answering-but-unusable situations.
    #[farhelm_testtrace::test]
    fn neighbouring_refusals_explain_connection_and_identity_recovery() {
        assert!(not_connected().contains("Reconnect the host"));
        assert!(not_connected().ends_with(REMOVE_INSTEAD));
        let text = changed_identity();
        assert!(text.contains("Choose retry in the host's menu and follow what the host list then says, then choose uninstall again"));
        assert!(!text.contains("no identity"), "{text}");
        assert!(!text.contains("remove it"), "{text}");
    }

    /// No state-machine token should leak back into the explanatory dialog.
    fn assert_plain_remove_refusal(text: &str) {
        for token in [
            "version-skew",
            "identity-mismatch",
            "identity-unverified",
            "duplicate",
            "phase",
            "supervisor answers there",
        ] {
            assert!(!text.contains(token), "{text}");
        }
        assert!(text.starts_with("Farhelm") && text.ends_with(REMOVE_INSTEAD));
    }
}
