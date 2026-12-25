# A container image without systemd fails with a raw Podman error, and later messages speak of a sandbox

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user makes a container recipe on a common image such as a language image. Farhelm needs an image that starts
systemd, which most do not. The build fails with "the container could not start", followed by Podman's own words about
`/sbin/init`. The editor promised that the build checks the requirements first, but nothing names the missing one. If
the image does start but lacks something else, the message speaks of "the sandbox", though the user is using a
container.

## Details

Bucket: `other`. The requirement is stated in the editor; the failure only fails to point back to it.

From the whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9. Source and contract analysis
only; nothing was run.

The helper is started with `--entrypoint /sbin/init` (`crates/farhelm-helm/src/environment/podman.rs:638-680`). An image
without that file fails there, before the readiness script runs. That script
(`crates/farhelm-helm/src/tensorlake/build_script.rs:102-125`) has the clear sentences, such as 'the sandbox's init
process is ..., not systemd' and 'the sandbox user cannot use sudo without a password', which are shared with Tensorlake
and always say sandbox.

Fix: when the start fails because `/sbin/init` is missing, say 'This image does not contain systemd, which Farhelm
needs. Choose an image that boots systemd.' Use the word container in the shared script for containers.

Confidence: likely. The order of steps and the words are confirmed from source, also on the main branch checked while
recording. Podman's exact text for a missing entry point was not observed.

Possible cover: R-XSY62 says that the build checks all requirements first and names the missing one. This contradicts
it.
