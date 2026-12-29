# Linux desktop startup lost the applicable recovery advice for a missing farhelm binary

Reviewed commit: d75575fd56a99d2582945fa6dca4a3e14b77e7e4

## TLDR

A Linux user starting a standalone desktop build without its companion binary gets only a Mac reinstall command as a
remedy.

## Details

Review hosts-13/f1 at d75575fd56a99d2582945fa6dca4a3e14b77e7e4

crates/farhelm-desktop/src/bundle.rs:74-83,342-364 and 453-469 show the fallback and working FARHELM_DESKTOP_FARHELM
override. The change drops that hint, although CONTRACT/install-local.md:250-263 says Linux users run builds without an
installer. Keep the missing path and explain building the sibling or setting the override outside the Mac bundle. Check
the platform-specific diagnostic in the test at bundle.rs:518.

Suggested bucket: other, the path itself still gives a clue. Confidence: confirmed from source.

Possible coverage: R-8QWNH excludes installation, not diagnostics.
