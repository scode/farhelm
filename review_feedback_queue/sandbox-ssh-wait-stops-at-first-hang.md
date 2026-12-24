# The wait for a new sandbox's SSH gives up after one attempt that hangs

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Right after Tensorlake says a sandbox is running, its SSH gateway can lag. Farhelm waits up to a minute for it, but only
if each try fails quickly. If one try hangs, it is cut off after 15 seconds and the whole setup or session launch fails,
and the user has to run setup again.

## Details

Bucket: `other`. A setup can be rerun, and a failed session launch deletes only its new, empty sandbox. How often the
gateway hangs instead of refusing was not established.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `helm-tensorlake-4/f5`, `helm-tensorlake-5/f1`. Source and contract analysis
only, unless the text says otherwise.

Coverage check when recorded: none that accepts it; it contradicts R-40V4W. FILTER.md's unestablished-route filter may
be raised, because nobody has shown the gateway hanging during startup. It does not clearly match, since any stalled
connection attempt in that minute has the same effect.

Location: `crates/farhelm-helm/src/provisioning/tensorlake_backend.rs:67`.

`wait_sandbox_ssh` sets a 60 s deadline and loops, but calls `run_shell`(target, "true", 15 s).await? . On timeout
`capture_child_with_status` returns Err("the host command timed out")
(`crates/farhelm-helm/src/provisioning/backend.rs:2433-2436`), `run_shell` passes it on (:1224-1230) and the ? leaves
the loop. Only a finished ssh with exit 255 or no code reaches the retry arm (`tensorlake/ssh.rs` classify, :173-179).
No ssh option limits connecting below 15 s: a search of the crate for ConnectTimeout finds only a test probe
(`provisioning.rs:14631`), and the sandbox options set only ServerAliveInterval=30 x3 (`tensorlake/ssh.rs:124-125`),
which is longer than the attempt. Callers do not retry: `create_recorded` awaits it once with ?
(`tensorlake/hosts.rs:557-561`), `prepare_sandbox` likewise (`tensorlake_backend.rs:97`), and the review found no other
caller. This contradicts R-40V4W ('Because Running can precede gateway readiness, setup waits for SSH with the bounded
transport retry').

Test gap: `clone_readiness_retries_transport_without_preparing_the_user_manager` (`tensorlake_backend.rs`) covers only a
quick exit 255, not a hanging attempt.

How to verify: read the lines above; a scripted launcher whose first command sleeps past the attempt limit and whose
second exits 0 would show the failure.

Fix: treat an attempt timeout as Unreachable until the 60 s deadline, or set ConnectTimeout below 15 s, and cap each
attempt by the time left.

Confidence: likely. The control flow is confirmed from source; unverified premise: that the gateway sometimes hangs
during startup rather than refusing at once.

The builder's connect loop (`crates/farhelm-helm/src/tensorlake/build.rs:1101-1121`) also stops on a timeout, but its
single attempt is given the whole readiness bound. The function's own contract says 'Retry only ssh transport failures
while the sandbox gateway catches up'.

Possible cover: none that accepts it; it contradicts R-40V4W. `FILTER.md`'s unestablished-route filter may be raised,
because nobody has shown the gateway hanging during startup. It does not clearly match, since any stalled connection
attempt in that minute has the same effect.
