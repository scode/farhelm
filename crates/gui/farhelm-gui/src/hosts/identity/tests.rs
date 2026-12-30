//! Pure tests of host marks and names cover each color's tint, each shape's bundled drawing, the local wording
//! of a name the helm sent with a session, and short and full environment labels. The display name is pinned
//! through the rail's identity rule, in the rail's tests (`session_list/host_rail/tests.rs`), the phase words in
//! `identity/phase/tests.rs`, and the times the phase details give in `local_time_tests.rs` and the phase tests.

use farhelm_proto::host_appearance::{HostColor, HostIcon};
use farhelm_proto::ui_channel::HostView;

use super::{
    attention_name_among, display_name, distinct_name_among, environment_with_exact, full_name,
    named, row_name, short_name, tint,
};
use crate::host_text::HostText;
use crate::hosts::tests::{connected, host};
use crate::session_list::environment_tests::{Provider, environment_host};
use crate::{assets, theme};

/// A host's color names a palette token by its place in the color list (R-2W26P: host colors identify hosts), and the
/// default color is the ordinary foreground. A tint written per color must stay in step with that list. Specified: for
/// every color but the default, the tint is the palette's host entry at its place in `HostColor::ALL` less one, in both
/// appearances.
#[test]
fn each_host_color_tints_with_its_palette_entry() {
    for palette in [&theme::DARK, &theme::LIGHT] {
        assert_eq!(tint(HostColor::Default, palette), palette.fg_0);
        for (place, color) in HostColor::ALL.iter().enumerate().skip(1) {
            assert_eq!(tint(*color, palette), palette.host[place - 1], "{color:?}");
        }
    }
}

/// Every shape a user can pick draws its own bundled drawing, so no two hosts' shapes collapse into one and none is
/// missing. Specified: the sixteen `HostIcon`s map to sixteen distinct bundled SVGs.
#[test]
fn every_host_shape_has_its_own_bundled_drawing() {
    let paths: std::collections::HashSet<&str> = HostIcon::ALL
        .iter()
        .map(|icon| super::glyph(*icon).path())
        .collect();
    assert_eq!(paths.len(), HostIcon::ALL.len());
    for path in paths {
        assert!(
            gpui::AssetSource::load(&assets::Assets, path)
                .unwrap()
                .is_some(),
            "{path} is bundled"
        );
    }
}

/// The session pane's details bar names a session's host from the name the helm sent with the session, and only the
/// local host's own registry name may read as `Local (this machine)`: a remote host the user happened to call `this
/// machine` must not pass for the helm's own machine. Specified: `this machine` on a host known to be local reads
/// `Local (this machine)`; the same name on a host not known to be local, and any other name on the local host, read as
/// given.
#[test]
fn only_the_local_hosts_own_name_reads_local() {
    assert_eq!(named("this machine", true).raw(), "Local (this machine)");
    assert_eq!(named("this machine", false).raw(), "this machine");
    assert_eq!(named("laptop", true).raw(), "laptop");
}

/// Host 2 as the helm lists the session-owned environment `provider` made, named `farhelm-sess-dev-a12f` and unaliased:
/// its destination is the one the helm stores (a registry coordinate for a container, an SSH destination for a
/// sandbox), and its name, like its environment's, the machine's own.
pub(crate) fn listed_environment(provider: Provider) -> HostView {
    let mut host = environment_host(provider, connected());
    host.destination = Some(
        match provider {
            Provider::Sandbox => {
                "farhelm-sess-dev-a12f@farhelm-sess-dev-a12f.sandbox.tensorlake.ai"
            }
            Provider::Container => "podman:farhelm-sess-dev-a12f",
        }
        .to_owned(),
    );
    host.name = "farhelm-sess-dev-a12f".to_owned();
    if let Some(environment) = host.environment.as_mut() {
        environment.name = host.name.clone();
    }
    host
}

/// A second address with the same first label expands both names only on surfaces
/// that have room for them. Removing it restores the short form without editing either host.
#[test]
fn collisions_expand_both_addresses_without_changing_short_names() {
    let first = host(2, "ssh", connected());
    let mut second = host(3, "ssh", connected());
    second.name = "ops@build-box.example.invalid".into();
    second.destination = Some(second.name.clone());
    for entry in [&first, &second] {
        assert_eq!(short_name(entry).raw(), "build-box");
        assert_eq!(
            distinct_name_among(entry, [&first, &second]),
            display_name(entry)
        );
        assert_eq!(distinct_name_among(entry, [entry]).raw(), "build-box");
    }
}

/// Repeated launches share a recipe. The suffix distinguishes them in
/// both lists, while the full name stays available to diagnostics.
#[test]
fn environment_row_labels_preserve_aliases_and_exact_registry_names() {
    for (provider, label) in [
        (Provider::Container, "dev container on Build machine · a12f"),
        (Provider::Sandbox, "dev sandbox · a12f"),
    ] {
        let mut host = listed_environment(provider);
        assert_eq!(row_name(&host).accessible_name().as_ref(), label);
        assert_eq!(
            attention_name_among(&host, [&host])
                .accessible_name()
                .as_ref(),
            label
        );
        assert_eq!(display_name(&host).raw(), "farhelm-sess-dev-a12f");
        host.is_session_owned = false;
        assert_eq!(
            row_name(&host).accessible_name().as_ref(),
            host.name.as_str()
        );
        host.is_session_owned = true;
        host.alias = Some("Builder".into());
        host.name = "Builder".into();
        assert_eq!(row_name(&host).accessible_name().as_ref(), "Builder");
        assert_eq!(
            attention_name_among(&host, [&host])
                .accessible_name()
                .as_ref(),
            "Builder"
        );
    }
}

/// A standalone sandbox has a recipe too. Only a session-owned host
/// gets a compound label, and the local host keeps its familiar spelling.
#[test]
fn ordinary_targets_keep_their_display_name() {
    let mut standalone = listed_environment(Provider::Sandbox);
    standalone.is_session_owned = false;
    for (host, expected) in [
        (host(1, "local", connected()), "Local (this machine)"),
        (host(3, "ssh", connected()), "dev@build-box.invalid"),
        (standalone, "farhelm-sess-dev-a12f"),
    ] {
        assert!(environment_with_exact("target", &host, &display_name(&host)).is_none());
        assert_eq!(
            full_name("target", &host).accessible_name().as_ref(),
            expected
        );
    }
}

/// A recipe can identify several launches. Keep the whole resource name
/// or alias alongside it, even if the container's place is unavailable.
#[test]
fn environment_targets_keep_the_exact_name_beside_the_recipe() {
    for (provider, label) in [
        (Provider::Sandbox, "dev sandbox"),
        (Provider::Container, "dev container on Build machine"),
    ] {
        let mut host = listed_environment(provider);
        assert_eq!(
            full_name("target", &host).accessible_name().as_ref(),
            format!("{label} (farhelm-sess-dev-a12f)")
        );
        host.alias = Some("Builder".into());
        host.name = "Builder".into();
        assert_eq!(
            full_name("target", &host).accessible_name().as_ref(),
            format!("{label} (Builder)")
        );
        let blank = HostText::from_host(" \t ");
        let line = environment_with_exact("target", &host, &blank).unwrap();
        assert_eq!(line.accessible_name().as_ref(), label);
    }
    let mut host = listed_environment(Provider::Container);
    host.environment.as_mut().unwrap().place_name = None;
    assert_eq!(
        full_name("target", &host).accessible_name().as_ref(),
        "dev container on an unavailable host (farhelm-sess-dev-a12f)"
    );
}

/// The request's own alias can differ from the registry's. Neither it
/// nor the place or recipe can reorder the surrounding words or brackets.
#[test]
fn environment_targets_isolate_the_requested_name_recipe_and_place() {
    use crate::host_text::tests::{painted_words, paints_isolated};
    let mut host = listed_environment(Provider::Container);
    let env = host.environment.as_mut().unwrap();
    let farhelm_proto::LaunchTarget::Environment { recipe, .. } = &mut env.target;
    *recipe = "שלום\u{202e}".into();
    env.place_name = Some("אבג\u{2069}".into());
    let exact = HostText::from_host("בדיקה\u{202d}");
    let line = environment_with_exact("target", &host, &exact).unwrap();
    let expected = "שלום<U+202E> container on אבג<U+2069> (בדיקה<U+202D>)";
    assert_eq!(line.accessible_name().as_ref(), expected);
    let drawn = line.drawn_text();
    assert_eq!(painted_words(&drawn), expected);
    for value in ["שלום<U+202E>", "אבג<U+2069>", "בדיקה<U+202D>"] {
        assert!(paints_isolated(&drawn, value), "{drawn:?}");
    }
}

/// A right-to-left place name can pull a numeric suffix ahead of the
/// separator. Isolate each field on screen and announce the same escaped
/// words without the drawing's direction controls.
#[test]
fn environment_row_isolates_place_and_suffix() {
    use crate::host_text::tests::{painted_words, paints_isolated};
    let mut host = listed_environment(Provider::Container);
    host.name = "farhelm-sess-dev-1234".into();
    let env = host.environment.as_mut().unwrap();
    env.name = host.name.clone();
    let farhelm_proto::LaunchTarget::Environment { recipe, .. } = &mut env.target;
    *recipe = "שלום\u{202e}".into();
    env.place_name = Some("אבג\u{2069}".into());
    let expected = "שלום<U+202E> container on אבג<U+2069> · 1234";
    for line in [row_name(&host), attention_name_among(&host, [&host])] {
        assert_eq!(line.accessible_name().as_ref(), expected);
        let drawn = line.drawn_text();
        assert_eq!(painted_words(&drawn), expected);
        for value in ["שלום<U+202E>", "אבג<U+2069>", "1234"] {
            assert!(paints_isolated(&drawn, value), "{drawn:?}");
        }
    }
    assert_eq!(display_name(&host).raw(), "farhelm-sess-dev-1234");
}

/// Shortening an SSH hostname must never turn a container's registry
/// coordinate into a name, even where the full row label won't fit.
#[test]
fn an_environment_hosts_short_name_is_its_name_not_its_coordinate() {
    for provider in [Provider::Container, Provider::Sandbox] {
        assert_eq!(
            short_name(&listed_environment(provider)).raw(),
            "farhelm-sess-dev-a12f",
            "{provider:?}"
        );
    }
    let mut aliased = listed_environment(Provider::Container);
    aliased.alias = Some("Builder".to_owned());
    assert_eq!(short_name(&aliased).raw(), "Builder");
    assert_eq!(short_name(&host(3, "ssh", connected())).raw(), "build-box");
}
