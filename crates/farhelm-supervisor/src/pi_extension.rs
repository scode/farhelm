//! Private materialization of the conversation reporters and Claude adapter.
//!
//! Each vendor's artifact lives under Farhelm's state rather than the vendor's
//! configuration or project directories. A fixed versioned path is trusted
//! only after its exact bytes have been checked through the same bounded,
//! no-follow regular-file reader used for conversation records. A copy that a
//! power loss left empty or cut short is written again, since nothing else
//! would ever replace it and every later launch would hit the same error.

use anyhow::Context as _;
use std::path::{Path, PathBuf};

/// One vendor's host asset: where it is published and what its exact
/// bytes are. The artifact is compiled into this binary, so the bytes on disk
/// are never "whatever is there": a mismatched file is a collision to refuse,
/// unless it is an incomplete copy of these bytes ([`materialize_asset`]).
pub(crate) struct VendorAsset {
    /// The `integrations/` subdirectory this vendor's artifact publishes to.
    pub directory: &'static str,
    /// The artifact's file name inside that directory.
    pub file_name: &'static str,
    /// The exact bytes the published file must contain.
    pub source: &'static [u8],
}

/// Pi's conversation reporter, loaded with `-e` and pointed at the reporter
/// through `FARHELM_PI_REPORTER_EXE`.
///
/// The embedded reporter deliberately keeps its published two-second child
/// timer. Changing those source bytes would require a new asset identity, so
/// keep the published value. The hook it spawns only records its ancestry
/// and writes a report file, which fits well inside that timer whether or
/// not a supervisor is running; Pi's end-of-turn reports heal the rare
/// report that does not.
///
/// `v3` moves vendor getters and encoding inside the silent error guard.
/// The identity must change whenever the bytes do: `v2` followed `v1` (#811, first in
/// v0.13.0) and [`materialize_asset`] refuses a complete file whose bytes
/// differ: every host that had already published `v1` went on launching Pi
/// without the extension. A new name publishes beside the old file instead.
/// `published_assets_are_pinned_to_their_names` below keeps that from
/// happening again.
pub(crate) const PI_ASSET: VendorAsset = VendorAsset {
    directory: "pi",
    file_name: "farhelm-conversation-v3.ts",
    source: include_bytes!("../assets/pi-conversation-v1.ts"),
};

/// OMP's conversation reporter, loaded with `-e` and pointed at the reporter
/// through `FARHELM_OMP_REPORTER_EXE`. Same publication contract as Pi's;
/// the assets are never shared because the vendors' event surfaces differ.
///
/// Its published two-second child timer is intentional for the same reason as
/// Pi's, but OMP also refuses a report whose launch named a different asset
/// identity. Changing the bytes would therefore make every running OMP
/// session lose conversation tracking until relaunched; an end-of-turn report
/// on the next turn heals one cut short by the timer.
///
/// The file name is versioned past OMP's own gateless `v1`: the gated asset must
/// materialize beside — never over — the gateless `v1` bytes an old launch
/// may still be running, so post-upgrade launches capture immediately
/// while old launches fail closed by launch provenance instead of by
/// having their file pulled out from under them.
pub(crate) const OMP_ASSET: VendorAsset = VendorAsset {
    directory: "omp",
    file_name: "farhelm-conversation-v2.ts",
    source: include_bytes!("../assets/omp-conversation-v1.ts"),
};

/// The adapter new launches use. The agent host keeps the Node process
/// alive across supervisor upgrades. Keep the file identity separate from
/// the protocol version. Once a tagged build has published these bytes,
/// even a change that preserves the protocol needs a new file name
/// (R-TA0BV), since a host that already has the file refuses changed bytes.
pub(crate) const CLAUDE_ADAPTER_V5: VendorAsset = VendorAsset {
    directory: "claude",
    file_name: "claude-v5.mjs",
    source: include_bytes!("direct_agent/claude-v5.mjs"),
};

/// The reporter extension a kind's launches load, if it has one: each
/// locator-reporting kind needs its OWN vendor's artifact, because the
/// reporters carry different event surfaces and different `vendor`
/// payloads, so one vendor's asset can never serve the other.
///
/// Exhaustive so a new kind decides whether it loads one.
#[warn(clippy::wildcard_enum_match_arm)]
pub(crate) fn reporter_asset(kind: farhelm_proto::AgentKind) -> Option<VendorAsset> {
    use farhelm_proto::AgentKind;
    match kind {
        AgentKind::Pi => Some(PI_ASSET),
        AgentKind::Omp => Some(OMP_ASSET),
        AgentKind::Claude
        | AgentKind::Codex
        | AgentKind::Goose
        | AgentKind::Grok
        | AgentKind::Antigravity
        | AgentKind::ClaudeDirect
        | AgentKind::CodexDirect
        | AgentKind::AntigravityAcp
        | AgentKind::Muse
        | AgentKind::Custom
        | AgentKind::Generic => None,
    }
}

/// Return the path of one vendor's host asset with its exact bytes in place,
/// writing the file when it is missing or incomplete.
///
/// Incomplete means empty or a shorter beginning of the expected bytes, which
/// is what a power loss can leave of a file that had not reached the disk.
/// Earlier releases published without syncing, so hosts can hold such a file.
/// Any other content, and anything that is not a regular file (a link
/// included), is refused and left alone.
///
/// Launch appends the full error chain to the session notification. The
/// shared reader already names the path and includes the underlying cause.
///
/// Launches may run this at the same time for the same asset. All of them
/// write the same bytes, each by renaming a complete file into place, so a
/// reader sees either the old copy or a whole one.
pub(crate) async fn materialize_asset(
    state_dir: &Path,
    asset: &VendorAsset,
) -> anyhow::Result<PathBuf> {
    let directory = state_dir.join("integrations").join(asset.directory);
    crate::ensure_private_dir(&directory)
        .await
        .with_context(|| {
            format!(
                "Farhelm couldn't prepare the tracking folder {}",
                directory.display()
            )
        })?;
    let path = directory.join(asset.file_name);
    // Compared as raw bytes: a cut can fall inside a character, and decoding
    // would replace that character and hide that the file is a beginning of
    // the expected one. One byte more than expected tells a longer file apart.
    let existing = crate::agent_kind::read_file_start(&path, asset.source.len() + 1)
        .await
        .context("Farhelm couldn't check the tracking file")?
        .unwrap_or_default();
    if existing == asset.source {
        return Ok(path);
    }
    if !asset.source.starts_with(&existing) {
        anyhow::bail!(
            "{} differs from the tracking file this version of Farhelm installs. Remove it so Farhelm can reinstall it on the next launch.",
            path.display()
        );
    }
    let destination = path.clone();
    let source = asset.source;
    tokio::task::spawn_blocking(move || {
        crate::files::overwrite_private_file_sync(&destination, source, &crate::files::RealFs)
    })
    .await
    .with_context(|| {
        format!(
            "Farhelm couldn't confirm that it wrote the tracking file {}",
            path.display()
        )
    })?
    .with_context(|| {
        format!(
            "Farhelm couldn't write the tracking file {}",
            path.display()
        )
    })?;
    Ok(path)
}

/// Publish Pi's extension: [`materialize_asset`] with [`PI_ASSET`]. Kept as
/// the Pi tests' own entry point so they keep exercising exactly the shape a
/// real Pi launch publishes.
#[cfg(test)]
pub(crate) async fn materialize(state_dir: &Path) -> anyhow::Result<PathBuf> {
    materialize_asset(state_dir, &PI_ASSET).await
}

#[cfg(test)]
mod tests {
    use super::*;

    // Adoption keeps the running process. Only the tests need to
    // materialize the others to exercise an upgrade with every file present.
    const CLAUDE_ADAPTER_V1: VendorAsset = VendorAsset {
        directory: "claude",
        file_name: "claude-v1.mjs",
        source: include_bytes!("direct_agent/claude-v1.mjs"),
    };
    const CLAUDE_ADAPTER_V2: VendorAsset = VendorAsset {
        directory: "claude",
        file_name: "claude-v2.mjs",
        source: include_bytes!("direct_agent/claude-v2.mjs"),
    };
    const CLAUDE_ADAPTER_V3: VendorAsset = VendorAsset {
        directory: "claude",
        file_name: "claude-v3.mjs",
        source: include_bytes!("direct_agent/claude-v3.mjs"),
    };
    const CLAUDE_ADAPTER_V4: VendorAsset = VendorAsset {
        directory: "claude",
        file_name: "claude-v4.mjs",
        source: include_bytes!("direct_agent/claude-v4.mjs"),
    };

    /// The owned artifact is private and an exact second materialization
    /// reuses it, which is the ordinary create-then-restart lifecycle.
    #[farhelm_testtrace::test]
    async fn exact_artifact_is_private_and_reusable() {
        use std::os::unix::fs::PermissionsExt as _;

        let state = farhelm_teststate::tempdir().expect("state directory");
        let first = materialize(state.path()).await.expect("first publish");
        let second = materialize(state.path()).await.expect("exact reuse");
        assert_eq!(first, second);
        assert_eq!(
            std::fs::read(&first).expect("artifact bytes"),
            PI_ASSET.source
        );
        assert_eq!(
            std::fs::metadata(first)
                .expect("artifact metadata")
                .permissions()
                .mode()
                & 0o777,
            0o600
        );
    }

    /// A path collision is never trusted by name alone; differing bytes
    /// disable injection instead of executing a file another process placed.
    #[farhelm_testtrace::test]
    async fn mismatched_existing_artifact_is_refused() {
        let state = farhelm_teststate::tempdir().expect("state directory");
        let path = state
            .path()
            .join("integrations/pi/farhelm-conversation-v3.ts");
        crate::ensure_private_dir(path.parent().unwrap())
            .await
            .expect("artifact directory");
        std::fs::write(&path, b"not Farhelm's extension").expect("collision");
        let error = materialize(state.path())
            .await
            .expect_err("mismatched collision must be refused");
        let reason = format!("{error:#}");
        assert!(
            reason.contains(&path.display().to_string())
                && reason.contains("Remove it")
                && reason.contains("next launch"),
            "{reason}"
        );
        assert_eq!(std::fs::read(&path).unwrap(), b"not Farhelm's extension");
    }

    /// A file that a power loss left empty or cut short is written again,
    /// for every vendor, with the exact bytes and private permissions.
    ///
    /// Why it matters: earlier releases published without syncing, and such a
    /// file was then refused at every later launch, so the host had no
    /// conversation capture and no Restart until someone deleted it by hand.
    /// The cut inside a character is its own case: read as text, that
    /// character is replaced, and the copy no longer looks like a beginning
    /// of the expected bytes.
    #[farhelm_testtrace::test]
    async fn an_incomplete_artifact_is_written_again() {
        use std::os::unix::fs::PermissionsExt as _;

        let inside_a_character = |source: &[u8]| {
            let first = source.iter().position(|byte| !byte.is_ascii())?;
            Some(first + 1)
        };
        let omp_cut = inside_a_character(OMP_ASSET.source).expect("OMP's file has such characters");
        assert!(std::str::from_utf8(&OMP_ASSET.source[..omp_cut]).is_err());
        for (asset, lengths) in [
            (PI_ASSET, vec![0, 1, PI_ASSET.source.len() - 1]),
            (OMP_ASSET, vec![0, omp_cut, OMP_ASSET.source.len() - 1]),
            (
                CLAUDE_ADAPTER_V5,
                vec![0, 1, CLAUDE_ADAPTER_V5.source.len() - 1],
            ),
        ] {
            let state = farhelm_teststate::tempdir().expect("state directory");
            let path = materialize_asset(state.path(), &asset)
                .await
                .expect("first publish");
            for length in lengths {
                std::fs::write(&path, &asset.source[..length]).expect("cut the file short");
                std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644))
                    .expect("loosen the mode");
                let repaired = materialize_asset(state.path(), &asset)
                    .await
                    .unwrap_or_else(|error| {
                        panic!("{} cut to {length}: {error:#}", asset.directory)
                    });
                assert_eq!(repaired, path);
                assert_eq!(std::fs::read(&path).expect("artifact bytes"), asset.source);
                let mode = std::fs::metadata(&path)
                    .expect("artifact metadata")
                    .permissions()
                    .mode();
                assert_eq!(mode & 0o777, 0o600, "{} cut to {length}", asset.directory);
            }
        }
    }

    /// Only an incomplete copy is written again. A file with bytes after the
    /// expected ones and a link, even to an empty file, are refused and left
    /// as they were.
    ///
    /// Why it matters: repairing by name alone would let the repair overwrite
    /// something Farhelm did not write.
    #[farhelm_testtrace::test]
    async fn only_an_incomplete_artifact_is_written_again() {
        let state = farhelm_teststate::tempdir().expect("state directory");
        let path = materialize(state.path()).await.expect("first publish");
        let longer = [PI_ASSET.source, b"\n"].concat();
        std::fs::write(&path, &longer).expect("append to the file");
        materialize(state.path())
            .await
            .expect_err("a longer file must be refused");
        assert_eq!(std::fs::read(&path).expect("artifact bytes"), longer);

        let target = state.path().join("elsewhere");
        std::fs::write(&target, b"").expect("empty target");
        std::fs::remove_file(&path).expect("remove the file");
        std::os::unix::fs::symlink(&target, &path).expect("link");
        materialize(state.path())
            .await
            .expect_err("a link must be refused");
        assert_eq!(std::fs::read_link(&path).expect("still a link"), target);
        assert_eq!(std::fs::read(&target).expect("target bytes"), b"");
    }

    /// OMP's artifact materializes under its own directory under the same
    /// exact-bytes contract: private, reused on a second publish, and
    /// refused on a collision — without disturbing Pi's published copy.
    /// The versioned file name keeps the gated asset beside the gateless
    /// `v1` bytes rather than over them.
    #[farhelm_testtrace::test]
    async fn omp_artifact_materializes_privately_and_refuses_collisions() {
        let state = farhelm_teststate::tempdir().expect("state directory");
        let first = materialize_asset(state.path(), &OMP_ASSET)
            .await
            .expect("first publish");
        assert_eq!(
            first,
            state
                .path()
                .join("integrations/omp/farhelm-conversation-v2.ts")
        );
        let second = materialize_asset(state.path(), &OMP_ASSET)
            .await
            .expect("exact reuse");
        assert_eq!(first, second);
        assert_eq!(
            std::fs::read(&first).expect("artifact bytes"),
            OMP_ASSET.source
        );
        use std::os::unix::fs::PermissionsExt as _;
        assert_eq!(
            std::fs::metadata(&first)
                .expect("artifact metadata")
                .permissions()
                .mode()
                & 0o777,
            0o600
        );
        // The vendors' artifacts live in disjoint directories, so neither
        // publication ever sees the other's file.
        let pi_path = materialize(state.path()).await.expect("Pi publish");
        assert_ne!(pi_path, first);

        let collision = state
            .path()
            .join("integrations/omp/farhelm-conversation-v2.ts");
        std::fs::write(&collision, b"not Farhelm's extension").expect("collision");
        let error = materialize_asset(state.path(), &OMP_ASSET)
            .await
            .expect_err("mismatched collision must be refused");
        let reason = format!("{error:#}");
        assert!(
            reason.contains(&collision.display().to_string())
                && reason.contains("Remove it")
                && reason.contains("next launch"),
            "{reason}"
        );
        assert_eq!(
            std::fs::read(&collision).unwrap(),
            b"not Farhelm's extension"
        );
    }

    /// The gated asset publishes BESIDE the gateless `v1` bytes, never over
    /// them: a pre-existing `v1` file (an old launch's loaded artifact) is
    /// left byte-identical while the versioned publish lands separately.
    ///
    /// Why this test matters: the old-asset fail-closed rule depends on the
    /// old file surviving the upgrade untouched — old launches keep running
    /// the bytes they loaded and fail closed by launch provenance, not by
    /// having their artifact replaced under them.
    #[farhelm_testtrace::test]
    async fn omp_gated_asset_publishes_beside_the_old_artifact() {
        let state = farhelm_teststate::tempdir().expect("state directory");
        let old = state
            .path()
            .join("integrations/omp/farhelm-conversation-v1.ts");
        crate::ensure_private_dir(old.parent().unwrap())
            .await
            .expect("artifact directory");
        std::fs::write(&old, b"gateless old bytes").expect("old artifact");
        let gated = materialize_asset(state.path(), &OMP_ASSET)
            .await
            .expect("gated publish");
        assert_eq!(
            std::fs::read(&old).expect("old artifact bytes"),
            b"gateless old bytes",
            "the old launch's artifact is untouched by the upgrade publish"
        );
        assert_eq!(
            std::fs::read(&gated).expect("gated artifact bytes"),
            OMP_ASSET.source
        );
    }

    /// A new adapter must coexist with a running host's copy. A collision
    /// at the current path must leave both files alone.
    #[farhelm_testtrace::test]
    async fn claude_adapter_keeps_other_versions_and_refuses_collisions() {
        let state = farhelm_teststate::tempdir().expect("state directory");
        let directory = state.path().join("integrations/claude");
        let mut others = Vec::new();
        for (old, name) in [
            (CLAUDE_ADAPTER_V1, "claude-v1.mjs"),
            (CLAUDE_ADAPTER_V2, "claude-v2.mjs"),
            (CLAUDE_ADAPTER_V3, "claude-v3.mjs"),
            (CLAUDE_ADAPTER_V4, "claude-v4.mjs"),
        ] {
            let other = materialize_asset(state.path(), &old).await.unwrap();
            assert_eq!(other, directory.join(name));
            others.push((other, old.source));
        }
        let path = materialize_asset(state.path(), &CLAUDE_ADAPTER_V5)
            .await
            .unwrap();
        assert_eq!(path, directory.join("claude-v5.mjs"));
        assert_eq!(std::fs::read(&path).unwrap(), CLAUDE_ADAPTER_V5.source);
        std::fs::write(&path, b"collision").unwrap();
        let error = materialize_asset(state.path(), &CLAUDE_ADAPTER_V5)
            .await
            .unwrap_err();
        let reason = format!("{error:#}");
        assert!(
            reason.contains(&path.display().to_string())
                && reason.contains("Remove it")
                && reason.contains("next launch"),
            "{reason}"
        );
        assert_eq!(std::fs::read(path).unwrap(), b"collision");
        for (other, source) in others {
            assert_eq!(std::fs::read(other).unwrap(), source);
        }
    }

    /// Every published asset's bytes are pinned to its file name: changing
    /// an asset's source without giving it a new name fails here.
    ///
    /// Why it matters: a host keeps the file it published, and
    /// [`materialize_asset`] refuses one whose bytes differ, so an asset
    /// changed under its old name stops loading on every host that published
    /// the old bytes, silently, with no conversation capture and no Resume.
    /// That happened to Pi's `v1`. Spec: a change to an asset's bytes comes
    /// with a new `file_name` and a new row here, never a new hash under a
    /// name that a tagged build has already published.
    #[farhelm_testtrace::test]
    fn published_assets_are_pinned_to_their_names() {
        use sha2::{Digest as _, Sha256};
        let pinned = [
            (
                "claude",
                "claude-v1.mjs",
                "76cfc7813aeb07a685adc8ea2ec98c12b55198701e8f9247cd370a384e460856",
            ),
            (
                "claude",
                "claude-v2.mjs",
                "49869022ad3c26309270a9af3fbc967093df7909ad75e962408e58418367c981",
            ),
            (
                "claude",
                "claude-v3.mjs",
                "60d9b80cf4f886bbca42eb84e89cdaba7d6b2dd56746c1b45069220b70f5e381",
            ),
            (
                "claude",
                "claude-v4.mjs",
                "0717ae11562972fb7e66b8d69a1a3a85f88a8ec48cc0f44aabbdc33b770dc238",
            ),
            (
                "claude",
                "claude-v5.mjs",
                "adc070d56b2fd05b43039ab255a7482971950a2233079dfa0e46c7e298d46631",
            ),
            (
                "pi",
                "farhelm-conversation-v3.ts",
                "b60e95a692119c3c0fe19302dd19edc0fff7134660d663be42dd0e25c6ae8b2d",
            ),
            (
                "omp",
                "farhelm-conversation-v2.ts",
                "bfa0a909db4e488c85c12db0418e4e7ca6f953b56e5344a9bd1f474f49e52a12",
            ),
        ];
        // The per-kind map automatically includes new reporters. Add
        // host children like the Claude adapter separately.
        let assets: Vec<VendorAsset> = farhelm_proto::AgentKind::ALL
            .iter()
            .copied()
            .filter_map(reporter_asset)
            .chain([
                CLAUDE_ADAPTER_V1,
                CLAUDE_ADAPTER_V2,
                CLAUDE_ADAPTER_V3,
                CLAUDE_ADAPTER_V4,
                CLAUDE_ADAPTER_V5,
            ])
            .collect();
        assert_eq!(
            assets.len(),
            pinned.len(),
            "every published asset needs a pinned row"
        );
        for asset in &assets {
            let (_, file_name, sha256) = pinned
                .iter()
                .find(|row| (row.0, row.1) == (asset.directory, asset.file_name))
                .unwrap_or_else(|| panic!("no pinned row for {}", asset.file_name));
            let actual: String = Sha256::digest(asset.source)
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect();
            assert_eq!(
                (asset.file_name, actual.as_str()),
                (*file_name, *sha256),
                "the {} asset's bytes changed under a published name; publish them under a new file name",
                asset.directory
            );
        }
    }
}
