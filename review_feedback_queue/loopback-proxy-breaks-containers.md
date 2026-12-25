# A container host's own local proxy does not work inside its containers

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Some machines reach the internet through a small proxy running on the machine itself, at an address such as
http://127.0.0.1:3128. Farhelm gives its containers the same address. Inside a container that address means the
container, where no proxy is listening. The recipe build fails with a refused connection, and nothing says that the
proxy setting is the cause.

## Details

Bucket: `other`. The setup is uncommon. On such a machine no container recipe can be built.

From the whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9. Source and contract analysis
only; nothing was run.

`read_proxy` (`crates/farhelm-helm/src/environment/podman_probe.rs:1964-2010`) keeps the values as they are. They are
exported into the build steps (`proxy_exports`, `crates/farhelm-helm/src/environment/podman/build.rs:602`) and written
for sessions (`crates/farhelm-helm/src/environment/podman.rs`, around 772-870).

Fix: when a proxy value names localhost, 127.0.0.0/8 or ::1, say on the host's line and in a failed build that
containers cannot reach it. Rewriting the address to one that reaches the host would be a further step.

Confidence: likely. That the value is copied is confirmed from source, also on the main branch checked while recording.
That Podman's default network does not forward the container's loopback to the host was not run.

Possible cover: R-XJNJ2 specifies that the host's proxies are used, and R-GCBXV that a container has its own loopback.
Neither mentions the combination.
