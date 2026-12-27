//! Mark a release-shaped build (D13) from the environment the release build sets.
//!
//! `FARHELM_RELEASE_BUILD`, set and not empty, marks a release-shaped build by setting `farhelm_release_build`, and the
//! mark does exactly two things (packaging R-DT3KE). The provisioning payload download default depends on it
//! (`cfg!(farhelm_release_build)` in `src/lib.rs`): without it a helm, the desktop app's embedded one included,
//! defaults to no host payloads, so adding or updating a remote host is refused unless a payload directory is given.
//! And `farhelm internal build-info` reports it as `release-build=yes`, read through `farhelm_helm::RELEASE_BUILD`
//! (R-AT403). The release workflow exports it for
//! every build job (`.github/workflows/release-candidate.yml`), and `scripts/build-desktop-binary.sh` refuses to run without it.
//!
//! The mark used to be the presence of `FARHELM_UI_DIST`, which named the web UI's built files the helm embedded
//! (D12/D13), when a release build was exactly a build that embedded a UI. The web UI is gone (GPUI migration), so the
//! fact has a name of its own.
//!
//! Provisioning payloads (the `farhelm` binaries hosts are sent) are not embedded either (D2): they are downloaded or
//! staged from a directory at runtime — see `src/provisioning/payloads.rs`.

/// The variable whose presence marks a release-shaped build. See the module doc.
const RELEASE_ENV: &str = "FARHELM_RELEASE_BUILD";

fn main() {
    println!("cargo:rerun-if-env-changed={RELEASE_ENV}");
    // Declared unconditionally so `#[cfg(farhelm_release_build)]` raises no unexpected-cfg warning on ordinary
    // development builds, which leave the variable unset.
    println!("cargo:rustc-check-cfg=cfg(farhelm_release_build)");
    if std::env::var_os(RELEASE_ENV).is_some_and(|value| !value.is_empty()) {
        println!("cargo:rustc-cfg=farhelm_release_build");
    }
}
