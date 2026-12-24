# A container recipe build that loses SSH access tells the user to register a key with Tensorlake

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A user who builds a container recipe on their own SSH machine, and loses SSH access to it mid-build, is told 'Tensorlake
refused Farhelm's SSH key. Register it once with the command in Settings → Tensorlake'. Tensorlake is not involved, and
following the advice cannot help.

## Details

Bucket: `other`. Wrong advice in a narrow window; nothing is lost and the build can be run again once SSH access is
back.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `helm-environment-1/f3`, `helm-tensorlake-5/f2`. Source and contract analysis
only, unless the text says otherwise.

Coverage check when recorded: FILTER.md's rare, self-correcting glitches filter is close: the window is narrow and the
consequence is a misleading message. It is not clear that it matches, because prepare_images stores the wrong text as
the place's last failure, where it stays in Settings until another build.

Location: `crates/farhelm-helm/src/provisioning/tensorlake_backend.rs:68`.

Podman image preparation calls `prepare_user_manager` twice, from software() and from `prepare_images_owned()`
(`crates/farhelm-helm/src/environment/podman/build.rs`), and passes the container route to
`backend.prepare_tensorlake_sandbox`. `prepare_sandbox` runs `wait_sandbox_ssh` first
(`crates/farhelm-helm/src/provisioning/tensorlake_backend.rs:57-97`), and that maps any ssh exit 255 whose stderr
contains 'Permission denied (publickey' (classify in `crates/farhelm-helm/src/tensorlake/ssh.rs`) to
AUTH_REFUSED_MESSAGE (`ssh.rs:182`). For a container route the ssh that failed is the user's own login to the container
host. Neither function looks at the route's kind. The wait's other caller,
`crates/farhelm-helm/src/tensorlake/hosts.rs:557`, is Tensorlake only, where the text is right. `prepare_images` saves
the text as the place's last failure, which Settings and a waiting launch show (`podman/build.rs:379-421`). When access
stays lost, the failed cleanup's own reasons follow the Tensorlake sentence, so the true cause can appear below the
wrong advice. Contradicts R-0GZCQ (`CONTRACT/global.md:51`): 'Every failed operation surfaces a concrete, actionable
error'. Limits: the same machine answered SSH commands moments earlier in the build, so access must be lost in between
(an emptied key agent, a removed authorized key), and a refusal without 'publickey' in it is not affected. Verify by
reading the calls above. Fix: choose the refusal text from the route, naming the container host's SSH login for a
container.

Confidence: confirmed from source (not run).

The two `prepare_user_manager` calls are at `podman/build.rs:261` and 498 (function at 177-199). `resolve_remote_status`
passes 255 through for a Podman route nested in SSH (`backend.rs:2020-2027`, `route_uses_ssh` at 2045-2054). Other
wording on this shared path is Tensorlake's too: other failures read 'reaching the Tensorlake sandbox'
(`tensorlake_backend.rs:82`), and a container without systemd gets the 'tensorlake/ubuntu-systemd' hint (line 7). Choose
all of it from the route or provider, exhaustively. To check it, run `prepare_sandbox` with an SSH-nested PodmanExec
route and a child that prints the refusal and exits 255.

Possible cover: `FILTER.md`'s rare, self-correcting glitches filter is close: the window is narrow and the consequence
is a misleading message. It is not clear that it matches, because `prepare_images` stores the wrong text as the place's
last failure, where it stays in Settings until another build.
