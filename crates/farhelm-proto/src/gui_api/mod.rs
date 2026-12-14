//! Helm-GUI API body types that live in the `gui_api` module directory itself.
//!
//! Most of the module's shapes still live in flat files beside `lib.rs` that
//! `gui_api/CONTRACT.md` claims one by one; new shapes go here instead, so the
//! directory's own module owns them without a claim.

pub mod config_bundle;
