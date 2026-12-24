# A proxy password containing #, ? or / is not hidden in container setup errors

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm promises to hide proxy passwords when it shows why a container setup failed. If the password contains a plain
'#', '?' or '/', the masking finds nothing to hide. A setup tool that repeats the proxy address in its error then puts
the password in Settings and in the stored failure.

## Details

Bucket: `highest`. A proxy password is shown in Settings and stored in the failure record despite the promise to mask
it. curl was checked separately to quote the whole proxy address for such a value; a whole container build was not run,
so the higher bucket is used under that uncertainty.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-environment-2/l1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-Q0BDK (environment INTERNALS.md) accepts only that 'exact-string masking cannot catch a
tool that prints a transformed credential (for example, percent-decoded)'. Here the credential is printed unchanged, so
the accepted gap does not cover it.

Location: `crates/farhelm-helm/src/environment/podman.rs:1922`.

`mask_proxy_credentials` cuts the authority at the first '/', '?' or '#' (`podman.rs:1922`) before looking for '@'
(1923). For `http://user:pa#ss@proxy:3128` the cut value is `user:pa`, with no '@', so no secret is registered. The
value is not refused earlier: `read_proxy` keeps the user manager's exact value (`podman_probe.rs:1996-2008`). It is
exported to setup scripts (`podman/build.rs`, `proxy_exports`, 602), and a failed script's stderr goes through this mask
into the error (`podman.rs:586-589`). `prepare_images` stores the reason as `last_failure`, or in the build registry
(`podman/build.rs:404-420`), and it is shown in Settings and to waiting launches. A failed supervisor restart masks its
stderr with the same function (`podman.rs:1645-1653`). The agent install step appends curl's output to its log
(`tensorlake/build_script.rs:189`), and its failure helper prints the log's tail to stderr (`build_script.rs:51`). The
proxy file transfer is not affected: its failure keeps only a redacted reason (`podman.rs:860-868`).

R-Q0BDK requires masking
`the userinfo and password (when at least four characters) of every authenticated proxy URL passed to the script`; its
accepted gap is transformed credentials only.

Test gap: the tests use passwords with letters, spaces, quotes, '$', backslashes and a bidi control, none with '#', '?'
or '/' before the '@' (`podman/failure_tests.rs:14`; `podman/tests.rs:1084`, 1121, 1154, 1188, 1251).

Verify: call `mask_proxy_credentials` with that URL in both arguments. Fix: take the userinfo up to the last '@' of the
whole value after the scheme as well as the parsed authority, and mask both.

Confidence: confirmed from source that the mask misses the value.

Whether a tool quotes such an address was checked while recording this: curl 8.5.0, given
`http://user:pa#ss@proxy.invalid:3128` as its proxy, prints
`curl: (5) Unsupported proxy syntax in 'http://user:pa#ss@proxy.invalid:3128'` and sends nothing. With `?` or `/` in
place of `#` it does the same. The agent install step runs curl with `-fsSL` and appends its stderr to the log
(`crates/farhelm-helm/src/tensorlake/build_script.rs`, agent()). A container build with such a proxy was not run, so it
is not shown that every build step before the agent install gets past the malformed address (an image pull, for
example).

Possible cover: R-Q0BDK (environment `INTERNALS.md`) accepts only that 'exact-string masking cannot catch a tool that
prints a transformed credential (for example, percent-decoded)'. Here the credential is printed unchanged, so the
accepted gap does not cover it.
