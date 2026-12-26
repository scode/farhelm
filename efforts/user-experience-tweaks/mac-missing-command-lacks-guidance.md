# A Mac that lacks a command is refused with only the name of the command

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user adds an older Mac over SSH and gets 'remote Mac provisioning requires the command sha256sum'. The message does
not say what to do: update macOS, or install something. Installing it with Homebrew often does not help, because
commands run over SSH may not see Homebrew's folder, so the user presses Add again and reads the same line. The check
stops at the first missing command, so another can follow.

## Details

The check is `MACOS_REACH_SH` (`crates/farhelm-helm/src/provisioning/backend.rs`, about 4319 to 4334), which stops at
the first missing tool. The sentence is built in `parse_macos_reach_output` (4362 to 4367) and shown as it is by Add
host and by the refusal dialogs of Update and Uninstall. The website's page on adding a host lists only 'Apple-silicon
Macs reachable over SSH'.

Verify: read the two places. Fix: list all missing commands at once, name the macOS versions that have them, and say
that they must be found by commands run over SSH. Or document the requirement on the website and link to it.

Suggested bucket: `other`, because it affects older Macs only and nothing is lost.

Confidence: Confirmed from source for the words. Which macOS versions lack one of the listed commands was not checked,
nor that Homebrew's folder is missing for a given user.

Possible cover: R-X6YMD specifies refusing and naming the command, with 'no version floor or fallback implementations'.
It does not accept leaving out the guidance.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was built or run. The
code on the main branch of 2026-12-24 still behaves this way.
