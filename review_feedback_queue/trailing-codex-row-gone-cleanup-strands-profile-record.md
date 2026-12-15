# Row-gone cleanup paths call remove_profile_best_effort, permanently stranding .codex-profile records in state_dir/launch on transient unlink errors

Reviewed commit: 8b75450e0542233f3e2eccc0ea2461444dfa6e4b

## TLDR

When a relaunch or create races with Delete (or a failed create abandons its session row) and removing the temporary
Codex profile file hits a transient I/O error, Farhelm keeps the internal `.codex-profile` record file under its state
directory "for Delete" even though the session row is already gone; because startup sweeps never remove `.codex-profile`
records, the orphaned record remains on disk forever.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Row-gone cleanup paths call remove_profile_best_effort, permanently stranding .codex-profile records in state_dir/launch on transient unlink errors

Reviewer record `codex-profile-service-and-cutover/f4` (finding, log line 11); location:
`crates/farhelm-supervisor/src/service/launch_artifacts.rs:520-537`.

Reviewed commit: 8b75450e0542233f3e2eccc0ea2461444dfa6e4b Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: none TLDR: When a relaunch or create races with Delete (or a failed create abandons its session
row) and removing the temporary Codex profile file hits a transient I/O error, Farhelm keeps the internal
`.codex-profile` record file under its state directory "for Delete" even though the session row is already gone; because
startup sweeps never remove `.codex-profile` records, the orphaned record remains on disk forever. Details: At
`eb65f30ac97ace103892d916d4adaabb1ef9858b`:

1. `R-1C96D` (`crates/farhelm-supervisor/src/launch/INTERNALS.md:136-138`) states: "A file that fails to unlink keeps
   its record for a later attempt, except on Delete, which removes the record regardless because nothing comes back
   after it." `remove_for_session_fail_closed` (`crates/farhelm-supervisor/src/service/launch_artifacts.rs:727-746`)
   implements that rule for normal Delete by attempting `unlink_recorded_profile` best-effort and then removing the
   `.codex-profile` record unconditionally.
2. However, three other cleanup paths where the session row is already deleted (or deleted immediately after) call
   `remove_profile_best_effort()` (`launch_artifacts.rs:484-504`), which keeps the `.codex-profile` record on
   `Ok(Err(_))` and logs `"keeping its record for Delete"`:
   - `remove_deleted_relaunch_fail_closed` (`launch_artifacts.rs:520-537`, called from
     `tear_down_relaunch_deleted_meanwhile` at `crates/farhelm-supervisor/src/service/core/host_restart.rs:911-913`):
     Delete has already removed the session row.
   - Create-raced-Delete (`crates/farhelm-supervisor/src/service/core.rs:12746-12752`): Delete has already removed the
     session row (`confirmed == Ok(None)`).
   - Failed create without an allocated checkout (`core.rs:12609` -> `remove_failed_create_fail_closed` at
     `launch_artifacts.rs:453`, immediately followed by `abandon_launching_record` at `core.rs:12622`, which deletes the
     session row at `core.rs:16432`). (Note: when `allocated_checkout.is_some()` at `core.rs:12616`, the row IS
     retained, so keeping the record for Delete makes sense only in that branch.)
3. Meanwhile, `sweep_dir` (`launch_artifacts.rs:953-957`) unconditionally returns `false` for every `.codex-profile`
   record, even when `sessions.get(id)` is `None` (no session row exists). Thus any `.codex-profile` record left behind
   by those row-gone paths (or by a crash between Delete's row removal and artifact cleanup) can never be cleaned up by
   any later Restart, Delete, or startup sweep.
4. Note: `R-1C96D` / `R-T7RS3` accept leaving the _profile file in `$CODEX_HOME`_ behind once its session row is gone
   (because startup never sweeps `$CODEX_HOME`), not leaking unreachable `.codex-profile` records inside
   `<state_dir>/launch/`. How to verify: trace `remove_profile_best_effort` (`launch_artifacts.rs:484-504`) from
   `launch_artifacts.rs:536`, `core.rs:12751`, and `launch_artifacts.rs:453` + `core.rs:12622`, and check `sweep_dir`
   (`launch_artifacts.rs:953-957`). Fix: on paths where the session row is gone (`remove_deleted_relaunch_fail_closed`,
   create-raced-Delete, and abandoned failed create), unlink the profile file best-effort and remove the
   `.codex-profile` record unconditionally (matching `remove_for_session_fail_closed`), and/or let `sweep_dir` remove
   `.codex-profile` records whose session ID is absent from `sessions` (noting `R-1C96D` would need a matching update if
   `sweep_dir` changes, without touching `$CODEX_HOME`).

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `codex-profile-service-and-cutover/f4` (finding), group `codex-profile-service-and-cutover`, findings log line 11
