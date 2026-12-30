//! What startup reads from the helm's host listing to tell whether the window can open, and if it never can, why;
//! plus the escaping that makes host-supplied text safe to show in a native alert.
//!
//! Startup checks the reserved local row in the embedded helm's `GET /api/hosts` response. A duplicate or a compatible
//! ownership refusal needs the window for recovery (R-JWFRY, R-X4HJ6). The app has to explain a protocol mismatch
//! before the window exists. The other manager's tag can be historical, so it cannot tell us who started the supervisor.
//!
//! The listing decodes into the shared [`HostView`] from `farhelm-proto`, the same type the helm serializes and the
//! GPUI app receives over the UI channel, so there is no second description of a host to drift. Strict decoding is safe
//! here because the desktop binary and the helm it embeds are always the same build.

use farhelm_proto::text::notation;
use farhelm_proto::ui_channel::HostView;
use serde::Deserialize;

/// `GET /api/hosts`'s body.
#[derive(Debug, Deserialize)]
struct HostListing {
    hosts: Vec<HostView>,
}

/// Whether `host` is the reserved row for the machine the app runs on, whose supervisor the desktop app manages.
pub(crate) fn is_this_machine(host: &HostView) -> bool {
    host.kind == "local"
}

/// Decode `GET /api/hosts`'s body.
pub(crate) async fn decode_hosts(resp: reqwest::Response) -> Result<Vec<HostView>, String> {
    resp.json::<HostListing>()
        .await
        .map(|listing| listing.hosts)
        .map_err(|e| e.to_string())
}

/// Show an identity so that two different ones can never look alike: everything but printable ASCII is escaped, and
/// so are `<` (which starts an escape) and the parentheses of the `(empty)` placeholder, so neither can be imitated.
/// Comparisons must still use the raw bytes. Ported from the old UI's `peer.rs`.
///
/// The GUI crate's `HostText::identity` spells identities the same way, and the two must agree: a refusal here and a
/// question in the window name the same installation. This copy stays because it feeds a stderr line and a native
/// alert, while `HostText` deliberately hands its spelling only to its own elements and accessible names; change the
/// two together.
///
/// It takes the raw identity so the generated escapes go directly to the alert.
pub(crate) fn display_identity(raw: &str) -> String {
    // Only an empty identity needs the placeholder: every space gains a
    // visible spelling, so an otherwise blank identity is never blank.
    if raw.is_empty() {
        return "(empty)".to_string();
    }
    raw.chars()
        .map(|ch| {
            if ch.is_ascii_graphic() && !matches!(ch, '<' | '(' | ')') {
                ch.to_string()
            } else {
                notation(ch)
            }
        })
        .collect()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use farhelm_proto::text::{can_be_spelled_out, escaped_or_placeholder};

    /// A host row as tests need it: only the kind and connection phase matter to startup, so every other field takes a
    /// fixed placeholder.
    pub(crate) fn host(kind: &str, state: farhelm_proto::ui_channel::HostStateView) -> HostView {
        HostView {
            id: 1,
            tailscale: false,
            entry_uuid: String::new(),
            kind: kind.to_string(),
            is_session_owned: false,
            environment: None,
            container_check: None,
            destination: None,
            alias: None,
            name: "this machine".to_string(),
            identity: None,
            remote_farhelm: None,
            remote_state_dir: None,
            yolo_without_asking: false,
            commands_without_asking: false,
            own_sessions_without_asking: false,
            links_without_asking: false,
            local_links_without_asking: false,
            icon: Default::default(),
            color: Default::default(),
            state,
            connection_failure: None,
            retry_probe: None,
            incarnation: 0,
            trash_epoch: 0,
            wake_outcome: None,
            removal_outcome: None,
            credentials: None,
            outbound_tunnels: None,
            tunnels: None,
            credential_warning: None,
            provisioning_warning: None,
        }
    }

    /// The helm's pinned `GET /api/hosts` body, the same file the helm's own contract test holds its serializer to.
    const HOST_LIST_JSON: &str = include_str!("../../farhelm-helm/http-contract/host-list.json");

    /// Startup must decode the listing the helm really serves, or the desktop app refuses to start against its own
    /// helm. Decoding the helm's pinned contract fixture (rather than rows this test serialized itself) means a
    /// helm-side change to the shape fails here as well as in the helm's contract test. The unreachable row
    /// carries Retry progress and the connected local row omits it. Both have to decode at startup.
    #[farhelm_testtrace::test]
    fn the_helms_pinned_listing_decodes_with_its_local_row() {
        let hosts = serde_json::from_str::<HostListing>(HOST_LIST_JSON)
            .unwrap()
            .hosts;
        assert_eq!(
            hosts.len(),
            12,
            "the fixture's rows, one per connection phase"
        );
        let local: Vec<_> = hosts.iter().filter(|host| is_this_machine(host)).collect();
        assert_eq!(local.len(), 1, "exactly one reserved local row");
        assert_eq!(local[0].retry_probe, None);
        assert_eq!(
            hosts.iter().find(|host| host.id == 3).unwrap().retry_probe,
            Some(farhelm_proto::ui_channel::RetryProbe::Running)
        );
        assert!(
            matches!(
                local[0].state,
                farhelm_proto::ui_channel::HostStateView::Connected { .. }
            ),
            "the local row's phase decodes as connected: {:?}",
            local[0].state
        );
    }

    /// Why this matters: startup's refusal asks the user to compare a recorded identity with the one the supervisor
    /// reports. The shared escaping leaves the selector inside an emoji alone, so two identities that differ only in
    /// one would look identical (R-ZTSHZ). Spec: identities escape every non-ASCII character, so such a pair renders
    /// differently, as does a pair that differs in a selector after a digit, while a plain UUID renders as itself;
    /// spaces are visible even beside ordinary text. Ported from the old GUI's `peer.rs`.
    #[farhelm_testtrace::test]
    fn identities_that_differ_invisibly_render_differently() {
        let recorded = "8f1c2a7e-0000-4000-8000-000000000001";
        let with_heart = format!("{recorded}\u{2764}");
        let with_emoji_heart = format!("{with_heart}\u{FE0F}");
        // Premise: the ordinary peer escaping leaves this selector alone, so it would not tell the two apart.
        assert_eq!(escaped_or_placeholder(&with_emoji_heart), with_emoji_heart);
        assert_eq!(display_identity(&with_heart), format!("{recorded}<U+2764>"));
        assert_eq!(
            display_identity(&with_emoji_heart),
            format!("{recorded}<U+2764><U+FE0F>")
        );
        let reported = format!("{recorded}\u{FE0F}");
        assert_eq!(display_identity(recorded), recorded);
        assert_ne!(display_identity(recorded), display_identity(&reported));
        assert!(display_identity(&reported).ends_with("<U+FE0F>"));
        assert_eq!(display_identity(""), "(empty)");
        assert_eq!(display_identity("   "), "<U+0020><U+0020><U+0020>");
        assert_eq!(
            display_identity(&format!("{recorded} ")),
            format!("{recorded}<U+0020>")
        );
        assert_eq!(
            display_identity(" install  id "),
            "<U+0020>install<U+0020><U+0020>id<U+0020>"
        );
    }

    /// Escape syntax and the empty marker must not hide a changed installation. The first two pairs used to produce
    /// identical labels; the third checks that escaping placeholder punctuation cannot introduce a new collision. The
    /// refusal shows these display values, while any comparison still uses the raw bytes. Ported from the old GUI's
    /// `peer.rs`.
    #[farhelm_testtrace::test]
    fn identity_escape_notation_and_empty_marker_cannot_be_impersonated() {
        for (raw, imitation) in [
            ("left right", "left<U+0020>right"),
            ("", "(empty)"),
            ("(install)", "<U+0028>install<U+0029>"),
        ] {
            assert_ne!(
                raw, imitation,
                "the fixture must compare distinct identities"
            );
            assert_ne!(
                display_identity(raw),
                display_identity(imitation),
                "distinct identities {raw:?} and {imitation:?} must stay distinguishable"
            );
        }
        assert_eq!(display_identity("(empty)"), "<U+0028>empty<U+0029>");
        assert_eq!(display_identity("<"), "<U+003C>");
        for host in [
            "example.com",
            "127.0.0.1",
            "[::1]",
            "sub-domain.example.org:8443",
        ] {
            assert_eq!(display_identity(host), host);
        }
    }

    /// Why this matters: one listed invisible (U+3164, a Hangul filler) is not whitespace, so a value made only of it
    /// used to render as a blank. Spec: such a value renders visibly escaped, and an ordinary emoji with a variation
    /// selector still renders as itself. Ported from the old GUI's `peer.rs`.
    #[farhelm_testtrace::test]
    fn newly_listed_invisibles_are_escaped_and_emoji_are_not() {
        assert_eq!(escaped_or_placeholder("\u{3164}"), "<U+3164>");
        assert_eq!(
            escaped_or_placeholder("a\u{034F}b\u{E0041}"),
            "a<U+034F>b<U+E0041>"
        );
        assert_eq!(
            escaped_or_placeholder("ship it \u{2764}\u{FE0F}"),
            "ship it \u{2764}\u{FE0F}"
        );
    }

    /// Peer-supplied text must not be able to lay out the sentence around it: an RLO inside an identity reverses
    /// everything after it, and two identities that differ only by a zero-width joiner or a selector render
    /// identically. Every such character shows as an escape, ordinary text is untouched, and strong right-to-left
    /// letters (legitimate text with no control character) pass through. Ported from the old GUI's `peer.rs`.
    #[farhelm_testtrace::test]
    fn directional_and_invisible_characters_are_escaped_rather_than_rendered() {
        for hostile in [
            "\u{202E}reversed",
            "id\u{200B}with-zero-width",
            "id\u{2066}isolated",
            "id\u{FEFF}bom",
            "id\u{0007}bell",
            "id\u{2028}line-separator",
            "id\u{FE0F}emoji-selector",
            "id\u{180B}mongolian-selector",
            "id\u{E0100}ideographic-selector",
        ] {
            let shown = escaped_or_placeholder(hostile);
            for ch in hostile.chars().filter(|ch| can_be_spelled_out(*ch)) {
                assert!(
                    !shown.contains(ch),
                    "{hostile:?} must not render {ch:?} literally: {shown}"
                );
                assert!(
                    shown.contains(&format!("<U+{:04X}>", ch as u32)),
                    "{hostile:?} must show {ch:?} as an escape: {shown}"
                );
            }
        }
        assert_eq!(
            escaped_or_placeholder("d1444cac-789f-4264-879c-38010250630a"),
            "d1444cac-789f-4264-879c-38010250630a"
        );
        assert_eq!(
            escaped_or_placeholder("\u{05e9}\u{05dc}\u{05d5}\u{05dd}"),
            "\u{05e9}\u{05dc}\u{05d5}\u{05dd}"
        );
    }

    /// An identity that is empty, or nothing but whitespace, must render as something a person can see and name, so
    /// the refusal never compares a gap with a gap. A value whose only content is an escape is visible because of the
    /// escape. Ported from the old GUI's `peer.rs`.
    #[farhelm_testtrace::test]
    fn empty_and_blank_identities_get_an_unambiguous_display_form() {
        assert_eq!(escaped_or_placeholder(""), "(empty)");
        assert_eq!(
            escaped_or_placeholder("   "),
            "(whitespace only: 3 characters)"
        );
        assert_eq!(
            escaped_or_placeholder("\u{00A0}"),
            "(whitespace only: 1 characters)",
            "a non-breaking space is still invisible, and is still whitespace"
        );
        assert_eq!(escaped_or_placeholder("\u{202E}"), "<U+202E>");
    }

    /// The startup alert and version readout share the same peer formatter. An escape written by the peer must
    /// differ from a generated escape so a user can distinguish a literal `<U+202E>` from a real override.
    ///
    /// Specification: a peer value's literal `<U+` has its `<` escaped, so a literal and a real override show
    /// differently; an identity holding the same literal shows it the same way, and a real override in an identity is a
    /// single escape.
    #[farhelm_testtrace::test]
    fn literal_escape_notation_from_a_peer_cannot_pose_as_an_escape() {
        assert_eq!(escaped_or_placeholder("<U+202E>"), "<U+003C>U+202E>");
        assert_eq!(escaped_or_placeholder("v1<U+202E>2"), "v1<U+003C>U+202E>2");
        assert_ne!(
            escaped_or_placeholder("v1<U+202E>2"),
            escaped_or_placeholder("v1\u{202E}2")
        );
        assert_eq!(escaped_or_placeholder("a < b"), "a < b");
        assert_eq!(display_identity("<U+202E>"), "<U+003C>U+202E>");
        assert_eq!(display_identity("\u{202E}"), "<U+202E>");
        assert_ne!(display_identity("<U+202E>"), display_identity("\u{202E}"));
    }

    /// Host text reaches a native alert, so hidden and direction-changing characters must be visible and an identity
    /// must not hide its spaces.
    #[farhelm_testtrace::test]
    fn host_text_is_shown_with_hidden_characters_escaped() {
        assert_eq!(escaped_or_placeholder("v1\u{202e}2"), "v1<U+202E>2");
        assert_eq!(escaped_or_placeholder(""), "(empty)");
        assert_eq!(
            escaped_or_placeholder("  "),
            "(whitespace only: 2 characters)"
        );
        assert_eq!(display_identity("a b"), "a<U+0020>b");
    }
}
