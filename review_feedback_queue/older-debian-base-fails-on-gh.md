# A custom base that meets the listed requirements can fail on a package the user never asked for

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user points a recipe at their own Debian 11 image. The editor lists what the image needs, and it has all of it. The
build passes that check and then fails with 'Unable to locate package gh'. Their package list has no 'gh', and nothing
says that Farhelm added it or that a newer release would help.

## Details

`packages` puts `ca-certificates`, `curl` and `gh` in front of the user's packages in one install command
(`crates/farhelm-helm/src/tensorlake/build_script.rs`, `packages`). The check before it accepts any release of Ubuntu or
Debian (`readiness_script`). The editor's list of requirements
(`crates/gui/farhelm-gui/src/settings/recipes/editor.rs:128`) does not mention `gh`. The docs say that the build
installs `gh`, but not that the base must be able to supply it.

To verify, run the package step on a Debian 11 and an Ubuntu 20.04 image. A fix treats `gh` as optional when apt has no
such package, since R-3241S says that hosts without it still work, or checks for it in the first step with a message
that says Farhelm needs it.

Confidence: likely. The code is confirmed; the unverified premise is which releases lack `gh` in their default package
sources. That is general knowledge about Debian 11 and Ubuntu 20.04.

Suggested bucket: `other`. It affects only custom bases on older releases.

Possible cover: R-KD6JX specifies the install, and R-XSY62 says that the full set of requirements is listed and checked
first, which this contradicts.

This came from the whole-product user-experience review. It rests on reading the source; nothing was built or run.
