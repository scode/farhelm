#!/bin/bash
# Finish turning a boat into a Farhelm test worker, after kd installed the packages `.kd/boatpool.toml` lists. kd runs
# it from the root of the synced tree, once per boat and again whenever it or the package list changes or the tree was
# emptied, so every step is safe to repeat and quick when there is nothing left to do.
#
# What boat's image already has and the work here relies on: a real systemd with logind and a lingering user manager
# for `user` (the supervisor's transient scopes need it), Python 3.12, glibc 2.39 (the development machine's locally
# built debug binaries run unchanged), and an sshd on port 22 for the Rust suite's ssh-to-localhost second host.
# What this adds: the exact production base image the Podman test requires, and a key for passwordless self-ssh.
set -u
H=/home/user
echo "== podman base image"
base=docker.io/library/ubuntu@sha256:fe81560990fae86dc4743202b2cb4d3df98d0bcf949173cecef15ce1127ef852
# Only when it is missing: this runs again for every emptied tree, and must not depend on the registry each time.
podman image exists "$base" || podman pull -q "$base" >/dev/null || { echo "podman pull failed"; exit 1; }
echo "== self-ssh"
install -d -m 700 $H/.ssh || exit 1
test -f $H/.ssh/id_ed25519 || ssh-keygen -q -t ed25519 -N '' -f $H/.ssh/id_ed25519 || exit 1
grep -qF "$(cat $H/.ssh/id_ed25519.pub)" $H/.ssh/authorized_keys 2>/dev/null \
  || cat $H/.ssh/id_ed25519.pub >>$H/.ssh/authorized_keys || exit 1
chmod 600 $H/.ssh/authorized_keys || exit 1
for host in localhost 127.0.0.1; do ssh-keygen -q -f $H/.ssh/known_hosts -R "$host" >/dev/null 2>&1; done
ssh-keyscan -4 -H localhost 127.0.0.1 >>$H/.ssh/known_hosts 2>/dev/null
ssh -o BatchMode=yes localhost true || { echo "self-ssh failed"; exit 1; }
echo "== versions"
podman --version
tmux -V
mutter --version 2>/dev/null | head -1
rsvg-convert --version
dpkg-query -W -f='${Package} ${Version}\n' mesa-vulkan-drivers
df -h / | tail -1
