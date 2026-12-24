# A release download longer than a minute lets the answered SSH sign-in expire, so the run fails

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

On a host that needs a password or code, the user answers the question and Farhelm then downloads the new release. On a
slow connection the answered sign-in has expired by the time the first command runs, so the run fails and must be
started again. The second try works because the release is then cached.

## Details

Bucket: `other`. The run fails visibly and a retry works because the download is then cached. It needs a host that asks
for a sign-in, a cold cache and a slow link together; if slow first downloads are common this would be `high`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `helm-provisioning-2/l9`, `helm-payloads-1/l5`. Source and contract analysis
only, unless the text says otherwise.

Coverage check when recorded: None accepts it for Add or a manual Update. For automatic updates `R-XERNH` says they 'may
fail on an expired master without a second question', which largely covers that leg.

Location: `crates/farhelm-helm/src/provisioning/service.rs:3867`

`revalidate_and_execute` first runs revalidate, which signs in for a manual run (`establish_for_run`, `service.rs` Add
and Update arms) and probes the host; execute then calls `execute_actions`, whose first act is `prepare_payloads`
(`service.rs:3867` area), which awaits `ReleasePayloadSource::path`
(`crates/farhelm-helm/src/provisioning/installation.rs:37-41`,
`crates/farhelm-helm/src/provisioning/release_payloads.rs:805-860`). That is the only production fetch found in the
setup and Update path, so an uncached release is downloaded there. R-AZHTV gives a progressing download no overall
limit. The shared connection closes 60 seconds after its last client (`ControlPersist=60`,
`crates/farhelm-helm/src/ssh.rs:430`), sign-in runs only a short command, and every host step uses `BatchMode=yes`
(`ssh.rs:353`), so the first step (creating folders) cannot ask again. Nothing signs in again after the download. A
second run finds the release cached and gets past it. Hosts waiting on the same download through the per-asset lock are
exposed together. For an automatic update the failure uses up that connection's attempt (R-ZXJSR).

Stale facts: no step after the download repeats the version, schema, owner or desktop-app check. `ensure_directories`,
`upload_source`, `install_uploaded_source`, `install_source`, `enable_now` and restart check only file hashes and
command results, and the Mac start script rechecks only the loaded plist path
(`crates/farhelm-helm/src/provisioning/macos.rs` `start_script`). A supervisor installed, updated or claimed by another
Farhelm during the download is therefore not noticed. The provisioning lock covers only this Farhelm.

Fix: stage the payload before sign-in and revalidation.

Verify: a payload source that waits past the shared connection's lifetime, with a host that needs an answer.

Confidence: confirmed from source for the order and the missing checks; likely for the failure, not observed running.

Possible cover: R-XERNH says a manual run signs in "before revalidating or changing its host", which the code does; it
does not address the expiry. R-R4XDT describes answered sign-ins lapsing as the reason to start at once.

Further points from a second reviewer:

- `establish_for_run` is called at `service.rs:3290` for Add and :3410 for a manual Update. The server keepalives do not
  count as a client of the shared connection, and the sessions connection uses a different one (`R-0NXFM`). Nothing in
  this path runs ssh during the download. Host steps go through `remote_command`
  (`crates/farhelm-helm/src/provisioning/backend.rs:1091-1114`).
- The cache is keyed by version, so the first run after each Farhelm update starts cold.
- An automatic update signs in during planning (`service.rs:2416`) and can lapse the same way.
- How to verify: hold a fixture release's archive response while the setup connection's fixture is removed, then release
  it.
- An alternative fix is to establish the sign-in again after the download.

Related rules: `R-17698` says a setup connection "that expired while a confirmation was open can require another sign-in
before work starts", which does not cover an expiry inside a run. `R-R4XDT` starts an update whose sign-in was just
answered at once "instead of waiting for that update to end while the answered sign-in lapses", so the spec already
treats this lapse as something to avoid. The comment at `service.rs:3408-3409` accepts an automatic run failing if its
connection expires while waiting for a slot; it does not mention the download.
