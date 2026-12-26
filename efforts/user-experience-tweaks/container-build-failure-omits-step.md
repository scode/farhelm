# A failed container build does not say which step failed

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user's network blocks one vendor's site. The build runs for minutes and ends with "container setup failed (exit
status 1): curl: (22) The requested URL returned error: 403". It does not say whether that was the installer of Claude
Code, of Codex, or something else. A step that is killed for lack of memory says only "no error output".

## Details

Bucket: `other`. It affects the understanding of most build failures, and trying again or reading the log is possible.

From the whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9. Source and contract analysis
only; nothing was run.

`software` (`crates/farhelm-helm/src/environment/podman/build.rs:205-348`) announces each step with `enter` and then
runs its script with a plain `?`, so the error has no step. `script_with_proxy`
(`crates/farhelm-helm/src/environment/podman.rs:548-604`) words every failure 'container setup failed', and other Podman
commands say 'container command failed'. The recorded failure is that text, and the step's name is gone once the job
ends. The installers use `curl -fsSL`, whose errors do not repeat the address.

Fix: add the step to the error where it fails, for example 'Installing Codex failed: ...', and 'Downloading the base
image failed: ...' for the pull.

Confidence: confirmed from source, and unchanged on the main branch checked while recording. The curl line follows its
documented style and was not observed.

Possible cover: R-1927H asks for the failed step on a snapshot's row and R-0GZCQ for an error the user can act on.
Neither is met. `failed-container-build-looks-normal.md` is about how the failure is drawn.
