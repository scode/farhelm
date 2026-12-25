# Hosts built on Ubuntu 22.04 or Debian 12 always show 'Credentials not delivered'

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You make a recipe from your own Ubuntu 22.04 or Debian 12 image, which Farhelm accepts, and give it a GitHub token.
Every sandbox or container made from it turns amber and sits in the attention list as "Credentials not delivered", with
an "unknown flag: --force" message. Reconnecting and replacing the token change nothing. The token did arrive, and Git
in your sessions uses it. You go looking for a token problem that does not exist.

## Details

The recipe build installs the distribution's own `gh` (`crates/farhelm-helm/src/tensorlake/build_script.rs:147-153`;
containers use the same function, `environment/podman/build.rs:273`), and its check accepts any Ubuntu or Debian
(`build_script.rs:120`). Delivery then runs `gh auth setup-git --force --hostname github.com` and treats any nonzero
exit as a failure (`crates/farhelm-helm/src/provisioning/backend.rs:2781-2797`). The token file is written before that
step (`crates/farhelm-helm/src/provisioning/credential_delivery.rs:2191-2211`). The failed step leaves the slot
unfinished, so every connection and replacement repeats it and warns again.

In the GitHub CLI's source, `pkg/cmd/auth/setupgit/setupgit.go` defines only `--hostname` at v2.4.0 and v2.23.0;
`--force` exists at v2.45.0. Ubuntu 22.04 packages 2.4.0 and Debian 12 packages 2.23.0, according to their package
indexes. Ubuntu 24.04 and later and Debian 13 have a version with the flag. An image that already carries a newer `gh`
is not affected.

Fix: treat a `gh` without `--force` like a missing `gh`: skip the step and count the delivery as complete, since Git in
Farhelm's sessions gets the token without it (R-AJ5AV, R-3241S). Dropping the flag is not enough, because the command
gets no token and `gh` then refuses a host it is not signed in to.

Confidence: confirmed from Farhelm's source and the GitHub CLI's source; not run. Suggested bucket: `high`: a false and
permanent fault on every host of such a recipe. `other` is arguable, since the credentials work. Possible cover: R-2DMB9
specifies running the setup and R-3241S covers a missing `gh`; neither covers an old one.

This came from the whole-product user-experience review at the reviewed commit. It was read from source; nothing was
run.
