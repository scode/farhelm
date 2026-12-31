//! Uninstall remedies describe the host the user sees, without exposing state-machine labels.
//!
//! The service checks admission. Use RemoveInstead here for an answering but unusable supervisor (R-RZVT2).

use super::http::ProvisioningRequestError;
use crate::manager::{HostState, duplicate_refusal_text, peer_text};
use farhelm_proto::ui_channel::{DuplicateIdentityRefusal, DuplicateIdentitySurface};

pub(super) const REMOVE_INSTEAD: &str =
    "To stop using this host without uninstalling, choose Remove in this host's menu instead.";

/// Why the panel's uninstall does not apply to a Tensorlake host
/// (`HostKind::panel_uninstalls`): its removal deletes the sandbox, which is
/// the only way such a host goes. Answered as a "remove instead" refusal so
/// the UI offers the removal in its place.
pub(super) const TENSORLAKE_DELETE_INSTEAD: &str = "This host is a Tensorlake sandbox, so Farhelm \
     does not uninstall from it. Choose Delete sandbox instead, which terminates the sandbox and \
     deletes its snapshots";

/// An answering but unusable supervisor blocks even an offline retry.
///
/// The holder's raw display name is for the explanation only. A missing
/// name (including at the post-sign-in check) leaves the refusal intact.
pub(super) fn unusable_host(
    state: &HostState,
    holder: Option<&str>,
) -> Option<ProvisioningRequestError> {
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
        // Only duplicates carry raw fields to the dialog. Keep the pair
        // of identities for an adoption decision together in Hosts.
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
        HostState::Duplicate { identity, .. } => {
            let duplicate = DuplicateIdentityRefusal {
                identity: identity.clone(),
                holder_name: holder.map(str::to_owned),
                surface: DuplicateIdentitySurface::Uninstall,
            };
            let reason = duplicate_refusal_text(&duplicate);
            return Some(ProvisioningRequestError::RemoveInstead(
                format!("{reason} {REMOVE_INSTEAD}"),
                Some(duplicate),
            ));
        }
        _ => return None,
    };
    Some(ProvisioningRequestError::RemoveInstead(
        format!("{reason}. {REMOVE_INSTEAD}"),
        None,
    ))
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
            let text = unusable_host(&state, None).unwrap().to_string();
            assert!(text.contains(&peer_text(build)), "{text}");
            assert!(text.contains("0.9.0") && text.contains(remedy), "{text}");
            assert_plain_remove_refusal(&text);
            assert!(!text.contains('\n'));
        }
    }

    /// An identity mismatch permits adoption; an unidentified install does not.
    /// Keep the comparison for Adopt in Hosts, where spaces remain visible.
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
        .unwrap()
        .to_string();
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
        .unwrap()
        .to_string();
        assert!(unverified.contains("keeps checking") && unverified.contains("settings"));
        assert!(!unverified.contains("adopt"));
        assert_plain_remove_refusal(&unverified);
    }

    /// A lookup can fail or find no current holder. The collision must
    /// still block Uninstall without naming the entry from the failed dial.
    #[farhelm_testtrace::test]
    fn a_duplicate_always_refuses_even_without_a_confirmed_holder() {
        let state = HostState::Duplicate {
            twin: 42,
            identity: "prod 1".into(),
        };
        for (name, shown) in [
            (Some("build\nbox"), r#"matches the ID of "build\nbox""#),
            (None, "matched another entry's ID"),
        ] {
            let Some(ProvisioningRequestError::RemoveInstead(text, Some(duplicate))) =
                unusable_host(&state, name)
            else {
                panic!("a duplicate must refuse Uninstall and offer Remove");
            };
            assert_eq!(duplicate.identity, "prod 1");
            assert_eq!(duplicate.holder_name.as_deref(), name);
            assert_eq!(duplicate.surface, DuplicateIdentitySurface::Uninstall);
            assert_eq!(
                text,
                format!(
                    "This host reported Farhelm ID \"prod<U+0020>1\", which {shown}. \
                     Resolve the conflict in the Hosts panel in the main window before choosing Uninstall again. {REMOVE_INSTEAD}"
                )
            );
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
