# Host credentials Outcome::Done reloads from the reply body without catching up to a newer store push

Reviewed commit: 0cf5d5161784af7b541c92608363b00f4c75f8cc

## TLDR

If another client updates an SSH host's credentials right as your Save credentials request finishes, your Host settings
form can reset to your older saved choices instead of the newer ones stored on the helm, leaving Save credentials ready
to overwrite the newer choices.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Host credentials Outcome::Done reloads from the reply body without catching up to a newer store push

Reviewer record `host-creds-and-regression-tests/f2` (finding, log line 6); location:
`crates/gui/farhelm-gui/src/hosts/settings/credentials.rs:591`.

Reviewed commit: 0cf5d5161784af7b541c92608363b00f4c75f8cc Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: none TLDR: If another client updates an SSH host's credentials right as your Save credentials
request finishes, your Host settings form can reset to your older saved choices instead of the newer ones stored on the
helm, leaving Save credentials ready to overwrite the newer choices. Details: Commit
`0cf5d5161784af7b541c92608363b00f4c75f8cc` added `HostCredentialsSection::catch_up`
(`crates/gui/farhelm-gui/src/hosts/settings/credentials.rs:413-417`) to let untouched drafts catch up with store pushes
held back while `self.saving == true`, and called it from `Outcome::Refused` and `Outcome::Accepted` (lines 612-618),
assuming `Outcome::Done` did not need it because `Outcome::Done` calls `self.reload(&stored, window, cx)` from the reply
body (lines 591-603).

However, on the helm (`crates/farhelm-helm/src/hosts.rs:829-836`), `put_host_credentials` releases `host_write_lock`
before awaiting `push.await`, then reads `host_view(&state, host).await` (`S1`) to build `SavedHostCredentials`. In
`crates/farhelm-helm/src/ui_channel.rs:1097-1115`, `finish_command` (`R-6XCCZ`) then runs `channel.changes().await`
(re-reading `/api/hosts`) and sends `CollectionChanges` immediately before `ServerMessage::Reply(reply)`. If a
concurrent credential save (`S2`) or identity adoption commits between `hosts.rs:831` and `ui_channel.rs:1105`, the GUI
receives:

1. `CollectionChanges` with `S2`: `HelmStore` updates to `S2`, and `HostCredentialsSection::pushed` (lines 387-389)
   returns early because `self.saving == true`.
2. `Reply` (`Outcome::Done`) carrying `reply.host.credentials == S1`: `HostCredentialsSection::settled` sets
   `self.saving = false` and calls `self.reload(&S1, window, cx)` without calling `self.catch_up(window, cx)`.

Consequence: All drafts are reset to stale `S1` (untouched) while `HelmStore` holds `S2`. Because `self.drafted()`
(`S1`) != `self.stored(cx)` (`S2`), `can_save` (lines 508-518) returns `true`, leaving **Save credentials** enabled on
an untouched form right after a save, displaying stale choices until an unrelated later host push arrives, and silently
overwriting `S2` back to `S1` if the user clicks Save (or edits another field and clicks Save). (Note: catalog secrets
themselves are not lost, only the concurrent host credential selection.)

How to verify: In `crates/gui/farhelm-gui/src/hosts/settings/tests.rs`, start a credential save for `S1`, push `S2` to
`build_box` while the save is in flight, then reply `200` with `SavedHostCredentials` whose `host.credentials` is `S1`.
After `settle(cx)`, `drafted(cx)` is `S1` instead of `S2` and `save_state(cx)` is `SAVE_READY` instead of `SAVE_BUSY`.

What a fix looks like: In `Outcome::Done` (`credentials.rs:591-611`), after `self.reload(&stored, window, cx)` (which
marks all drafts untouched), reconcile against `self.stored(cx)` whenever a push arrived while saving (or call
`self.catch_up(window, cx)`, ensuring any FakeHelm unit test that replies 200 also pushes the saved host as `R-6XCCZ`
guarantees in production).

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `host-creds-and-regression-tests/f2` (finding), group `host-creds-and-regression-tests`, findings log line 6
