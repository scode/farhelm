# A failed installer for an agent the user does not use fails the whole snapshot build

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user who works only with Claude Code builds a recipe. Packages and Claude Code install, and then the Codex download
fails because its site is down or blocked. The whole build fails. The recipe has no setting to leave Codex out. Each
Retry pays for the earlier steps again, and until the site recovers the user cannot build any recipe.

## Details

`steps` runs both installers without a condition, and any error ends the build
(`crates/farhelm-helm/src/tensorlake/build.rs:759-784`). The recipe's agent fields choose only the sign-in. The stored
snapshot already treats each agent's version as optional.

To verify, read `steps`. A fix lets a recipe leave an agent out, or finishes the build without the one that failed and
warns on the row.

Confidence: confirmed from source.

Suggested bucket: `other`. It needs an outage or a block at one vendor, and Retry works afterwards.

Possible cover: R-M1AFN says that the editor explains that both are installed. It does not address a failure of one.

This came from the whole-product user-experience review. It rests on reading the source; nothing was built or run.

The whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9 adds that container images have the
same problem. The container build runs Claude Code's installer and then Codex's without a condition, and either error
ends the build (`crates/farhelm-helm/src/environment/podman/build.rs:277-300`). Someone who uses only Claude Code then
gets no image on that host, and so no container session, while Codex's download is down or blocked. Each retry repeats
the package step.

An image that already exists can still be used, so this affects a first build and a Rebuild. No money is involved, as it
is with a snapshot. If a recipe can leave an agent out, or a build can finish without the one that failed, apply that to
both kinds of environment. Confidence: confirmed from source, not run. Bucket: `other`.
