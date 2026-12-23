# History: crates/gui/farhelm-gui

Read before changing or removing a cited rule; nothing here is a current rule.

## The GPUI port

- undated (R-F8C4B): "port, not redesign": during the GPUI migration the app copied the old Dioxus app's layout,
  spacing, colors and behavior as of reference commit `24bc0580`, reading old behavior from git at that commit and
  checking screens side by side with the reference screenshots. Text renders differently in GPUI, so pixels could not
  match; a deviation that could not be avoided was recorded and surfaced to the maintainer, never decided quietly. The
  maintainer settled at the spec split that this is history, not a rule for new GUI work (map question Q2), so the
  module rules describe behavior directly and the old-app comparisons live in these history files; source: I0036.1,
  I0036.2.
- undated (R-CFZV1): GUI behavior was ported from SPEC.md and the old Playwright specs' acceptance cases at the
  reference commit (`24bc0580`), not one spec file at a time; source: I0195.3.
- undated (R-Z4SXM): the Dioxus GUI's spec sections ("GUI: Dioxus"; "GUI: sidebar, sounds, text size, quick switcher and
  shortcuts"; "Terminal widget: the grid island" with its "Links in terminals" and "The grid client") were deleted with
  that app in the GPUI migration; the old text is at commit `6ef88c9a`, or at the port's reference commit `24bc0580`;
  source: I0238.1.

## The foundation ownership table

- undated (R-F8C4B, R-Z4SXM): where a GUI rule named an owner that was not built yet, the owner's path was recorded in
  the foundation ownership table (`docs/gpui/foundation-ownership.md`) when it was built. The migration ended and the
  check that held unbuilt owners to the table is gone; the module manifests now say who owns what, and retiring the
  table to spec-lore is a recorded follow-up. Its lint exceptions column is still read by `scripts/check-gui-lints.py`
  and is governed by R-6ZC3N; source: I0033.2.

## GPUI limits that ended with gpui 0.3.0

- 2026-12-23 (R-CSDH0): the rule asked for a `drop_image` call for every released image, because GPUI's atlas never
  evicted anything. Since gpui 0.3.0 a window frees the atlas space of an image once nothing holds the image any more,
  and of images it no longer draws once those take more than a fixed budget (`ResidentImageTile` in GPUI's `window.rs`),
  so the call is no longer owed. The app never had one to make. Glyphs are still never evicted while the window's scale
  stays the same, so the terminal's whole-point text sizes (R-WNZFC) keep their reason; source: the upgrade to gpui
  0.3.0.

retired: R-CSDH0

- 2026-12-23 (R-0MRTA): the rule asked to rule out GPUI's open scheduler deadlock (zed#66801) before blaming the app for
  a hanging test. GPUI fixed that deadlock (upstream commit e0c3b59c) in the 0.3.0 release; source: the upgrade to gpui
  0.3.0.

retired: R-0MRTA
