# Checking one slow host holds up session actions on every other host for up to 20 seconds

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Pressing Update, Uninstall or Add host for a host that has stopped responding also freezes actions on unrelated hosts:
launching or restarting a session, opening a tab, renaming or saving a setting does nothing until the check ends, up to
20 seconds. Update all adds the waits up. Settings pages that list or delete leftover containers and Tensorlake
sandboxes cause the same stall, even after Settings is closed.

## Details

Bucket: `high`. One sleeping host or slow container host makes most of the window's actions (launch, restart, rename,
new tab, save) appear dead for up to 20 seconds each time, longer with Update all.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `helm-provisioning-4/f4`, `gui-hosts-setup-1/f1`, `gui-hosts-manage-4/l4`,
`gui-settings-env-1/f3`, `gui-settings-env-4/l8`. Source and contract analysis only, unless the text says otherwise.

Coverage check when recorded: Not covered. `TODO.md` 'Near term' has 'A slow host still delays ordered desktop actions',
which names host management and settings as remaining ordered work; it is not in `Planned`, so it does not cover the
finding, but a fix should narrow that entry. `R-FECK4` bounds the wait and `R-WWEPC` accepts waits for a planning slot;
neither accepts other hosts' actions waiting, and `R-AHFM9` forbids it.

Location: `crates/gui/farhelm-gui/src/operations.rs:262`

The helm runs one ordered command at a time per window and starts the next only when the previous one has replied
(`crates/farhelm-helm/src/ui_channel.rs`, run: `ordered_in_flight`). `Work::lane` (`operations.rs:262-295`) puts Probe,
`UpdateHost` and `UninstallHost` in the ordered lane together with Restart, `TabOpen`, `TabClose`, Rename and Pin. The
planning requests answer only when the host's probe and inspection finish, or at `HOST_REPLY_BOUND`, 20 seconds
(`crates/farhelm-helm/src/sessions.rs:3979`; `crates/farhelm-helm/src/provisioning/http.rs`, `planning_reply`). Update
all sends one planning request per available host (`crates/gui/farhelm-gui/src/hosts/update.rs`, `start_all`), so N
stalled hosts hold the lane for up to about N x 20 s. The watchdog does not cut this short, because an ordered command's
clock starts only when the previous one is answered.

Rule: R-AHFM9 (`CONTRACT/host-operation-waits.md`): 'Session operations, terminals, session status and listing, and host
removal on another host never wait on any provisioning run or probe'. Host removal is in the same lane (`RemoveHost`),
so R-09A25's prompt answer is affected too. R-E2H8W asks for the user's order and prompt answers; it does not accept
this wait.

Route: a host whose shared setup connection still exists but whose network is gone (sleep, VPN drop). `setup_ready`
checks only the local control socket (`crates/farhelm-helm/src/ssh_sign_in.rs:145-171`), so planning goes on to the
remote probe, which waits up to 15 s (`crates/farhelm-helm/src/provisioning/backend.rs:21`). Podman and Tensorlake hosts
skip that check altogether. An SSH host without a live setup connection does not cause it: the reply is an immediate 202
and the sign-in runs in the background. New launches are refused during such work anyway (R-0762X,
`changes_host_registry`).

Tests: the bound tests check that the reply comes, not what else waits for it.
`crates/gui/farhelm-gui/src/operations_tests.rs:142-143` pins Rename and `RemoveHost` to the ordered lane.

Fix: send the planning requests (which change nothing on the host) unordered, fenced by the host's own key as Retry
already is, or answer 202 at once and push the result.

Confidence: confirmed for the ordering and the bounds from source; likely for how often users meet it. Unverified
premise: a dead network leaves the shared connection's local check passing until its keepalives expire.

Possible cover: R-WWEPC accepts waits only behind a full provisioning limit 'of the same kind' and itself says session
management on existing hosts never waits on these limits.

### Update all

- `start_all` (`hosts/update.rs:158-175`) sends one request per available host, and `available()` includes unreachable
  ones. The helm starts each only when the previous one has replied (`ui_channel.rs:1028-1043`). `R-67TBP`
  (`CONTRACT/hosts-provisioning.md:284`) says: "Each remote host keeps its own validation, progress and result, so one
  failure does not hide or delay the others." The lane also defeats `R-WWEPC`, which lets four host checks run at once.
  The confirming request for a healthy host queues behind the remaining checks.
- Nothing found says that ordering host checks was deliberate. Commit 21c2cdfb1 (#4631), which introduced the lanes,
  gives no reason for the probe, and `each_work_kind_uses_its_declared_channel_lane` (`operations_tests.rs:121`) does
  not cover `Probe`, `UpdateHost` or `UninstallHost`.

### Settings: Containers and Tensorlake

- Containers: `read_leftovers` (`crates/gui/farhelm-gui/src/settings/containers.rs:265-287`) goes through `read_route`
  (`crates/gui/farhelm-gui/src/settings/choices.rs:619-634`) to `operations::read` (`operations.rs:820-827`), and
  `Containers::delete` (`crates/gui/farhelm-gui/src/settings/containers.rs:339-381`) uses `operations::send`
  (`operations.rs:742-751`). Both take the ordered lane. `GET /api/container-orphans` asks every container host and
  answers at the slowest one, up to 20 seconds (`crates/farhelm-helm/src/environment/podman.rs:1125-1191`); the leftover
  Delete has the same bound (`environment/podman.rs:1197-1262`). Refresh is disabled only while a Delete is out
  (`crates/gui/farhelm-gui/src/settings/containers.rs:496`), so repeated presses queue several listings.
- Tensorlake: `Sandboxes::read` and `Sandboxes::delete`
  (`crates/gui/farhelm-gui/src/settings/tensorlake_sandboxes.rs:236`), `TensorlakeKey::test`
  (`crates/gui/farhelm-gui/src/settings/tensorlake_key.rs:577`) and `SshKey::create`
  (`crates/gui/farhelm-gui/src/settings/tensorlake_ssh_key.rs:164`) take the same lane. The helm holds the list read and
  Test for up to 20 seconds (`R-E34X2`) and a leftover Delete until termination and snapshot deletion end or 20 seconds
  pass (`R-7XK88`). A Delete is followed by another list read, so one Delete can hold the lane for up to about 40
  seconds. Approval answers and the session filter (`R-RQCY2`) wait too. Closing Settings does not cancel a request
  already sent.
- The Checkout Trash read, which also waits on a host, already uses the unordered lane with its own serial for this
  reason (`crates/gui/farhelm-gui/src/trash.rs:309`, `operations.rs:753-764`).
- The helm's notes above `list_leftovers` and `delete_leftover` (`environment/podman.rs`, near :1140 and :1212) say the
  reply is bounded so one host does not hold "the GUI's ordered channel past its watchdog", decided 2026-11-15. That
  bounds the hold; no text found accepts other hosts' commands waiting on it.

### What a fix must keep

1. Always update (`crates/gui/farhelm-gui/src/hosts/status.rs`, `always_update`) sends the plans and then saves the
   preference. Ordered, every plan is answered before the preference is acted on. Unordered, the automatic scan could
   start beside the manual plans; an automatic run that claims a host first makes the manual confirmation a busy refusal
   (`crates/farhelm-helm/src/provisioning/service.rs:2195`) and raises a false Update warning.
2. The wait for one of the four planning slots (`service.rs:77`, 1958, 2340) counts inside the 20-second bound. Sent all
   at once, plans beyond four slow hosts can time out before they start. The bound would have to start once a slot is
   held, or the app send at most four at a time, while staying under the client's 30-second watchdog, which for an
   unordered command counts from send (`crates/farhelm-helm-client/src/channel.rs:479-480`).
3. Re-run of a failed Tensorlake setup reads the "without asking" setting just before the check and relies on both being
   ordered (`crates/gui/farhelm-gui/src/hosts/setup.rs:787`, `crates/gui/farhelm-gui/src/hosts/add/tensorlake.rs:82`).
   If only the check moves, the user may be asked although they chose not to be.
4. The Settings lists rely on ordering to know that a read sent after a key change used the new key, and that a Delete
   finished before the follow-up read. Their round and key-state checks cover part of that. Key the requests by round,
   and ignore Refresh while a listing is out.

The helm itself needs no order for planning: it changes nothing on a host, and the host's own key separates each plan
from its confirmation.

To verify the Settings routes, leave the leftover listing unanswered with the fake helm, start a launch and look at the
two commands' lanes. Add lane tests for the three kinds of host check. How long a host that refuses connections takes to
fail was not measured; the wait may then be short.

### Rules that come close

`R-17MA0` states the ordered default. `R-FECK4` (`crates/farhelm-helm/CONTRACT.md`) says "An ordered command waits only
for preceding ordered commands' bounded replies", which bounds the wait but does not call it accepted. `R-2N1JJ` accepts
slowness only "as long as the helm never freezes and one slow host never stops it serving the others". `R-S4PS3` accepts
denial of service by "a malicious or arbitrarily broken host"; a host that is merely asleep is an ordinary failure,
though a triager may read it otherwise. `R-32JTB` and `R-V4FJX` accept waits inside Settings on the helm, not on a
remote host. The Near term entry "A slow host still delays ordered desktop actions" in `TODO.md` lists host management
and settings among the ordered work still to review.
