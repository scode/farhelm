# Sandboxes stay known through key changes and failed checks

Farhelm no longer loses track of a Tensorlake sandbox, unfinished build or snapshot that may still cost money because
you replaced the API key. One failed status check no longer ends a build, a sandbox start or a resume, and failed setups
and deletions give advice that works.

## Goal

- After the Tensorlake API key is replaced, Farhelm keeps every host, unfinished build and snapshot that the new key
  cannot see. It counts "not found" as deleted only under a key known to reach that sandbox, build or snapshot. This
  also holds for automatic retries and for the lookup by name of a creation whose outcome is unknown.
- A new key for the same Tensorlake account keeps working without questions, and deletions of sandboxes, builds and
  snapshots that still exist finish normally under it. Where the old key left a creation whose outcome was never known,
  or something is already gone before the new key reached it, Farhelm cannot tell and offers to forget the entry.
- A sandbox that the saved key cannot see still counts as possibly running and costing money.
- A build machine that the saved key cannot see stays listed and does not stop the recipe from building.
- Saving a key that cannot see some recorded sandboxes, builds or snapshots names them and asks before it saves.
- When no key can confirm a deletion, the user can forget the entry after a warning that it may still exist and cost
  money. Farhelm never forgets one unasked.
- A connection error, server error or rate limit during a snapshot build, a sandbox start, a suspend or a resume does
  not end it. Farhelm keeps checking until the time limit it already has, then reports the last error. A rejected key, a
  missing sandbox or snapshot, or a refused request still ends it at once.
- When a build machine's snapshot appears while the machine is being shut down, the recipe cleanup deletes that snapshot
  too. If the shutdown does not finish in time, the machine stays recorded and is cleaned up later.
- Resume on a sandbox that is still suspending is refused at once, says so, and says to resume once the suspension
  finishes.
- A recipe cleanup or rebuild that fails because Farhelm's own storage failed leaves the cause in the helm's log.
- Setup that needs a snapshot which another build finishes in the meantime uses it, and does not pay for a second build.
- When a recipe's snapshot is too large for an existing sandbox's disk, the message states that disk's size and names
  only steps that work.
- A failed launch of a session sandbox does not tell the user to act on a host that Farhelm has already removed.
- A failed cleanup of a leftover sandbox gives advice about the leftover, not about a host that does not exist.
- A setup failure that running setup again cannot fix does not say "run setup again". When the sandbox is gone, it says
  to delete the host.

## Outcomes

- `replaced-tensorlake-key-forgets-live-sandboxes.md` (`fix spec+code`), PR 8. Remember which key each sandbox,
  unfinished build and snapshot belongs to. "Not found" counts as deleted only under a key known to reach it, also in
  the automatic retries and the lookup by name of an unconfirmed creation. Check existing ones once with the saved key
  and record the key if it reaches them, which also covers a new key for the same account. Saving a key that cannot see
  some of them names those and asks first. When no key can confirm a deletion, offer to forget the entry after a warning
  that it may still exist and cost money; never forget one unasked. The rules state the behavior.
- `one-failed-poll-discards-snapshot-build.md` (`fix code`), PR 1. In the four build and preparation waits, connection,
  server and rate-limit errors keep polling until the existing deadline, which then reports the last error. A rejected
  key, a missing resource and a refused request fail at once. One helper is shared with the two other failed-poll
  findings.
- `one-failed-poll-aborts-sandbox-start.md` (`fix code`), PR 2. The same for the wait for a new host's or session's
  sandbox to start.
- `one-failed-poll-reports-resume-failed.md` (`fix code`), PR 2. The same for the wait after a Suspend or Resume.
- `failed-sandbox-launch-names-deleted-host.md` (`fix code`), PR 2. Choose the advice by whether the sandbox belongs to
  a session, in every arm of the start wait.
- `leftover-cleanup-error-names-missing-host.md` (`fix code`), PR 2. The caller of the shared termination wait supplies
  the advice, or completes a neutral error, so leftover cleanup never mentions a host.
- `trailing-tensorlake-resume-on-suspending-stalls-120s.md` (`fix code`), PR 3. Follow the council decision of
  2026-12-23: refuse at once and say why.
- `trailing-tensorlake-cleanup-rebuild-drops-storage-error.md` (`fix code`), PR 4. Log the storage error in the
  provider's rebuild and cleanup before the general message replaces it.
- `trailing-ensure-snapshot-passes-build-intent-always.md` (`fix code`), PR 5. Ask for a build only if one is still
  missing, with a test for a build that finishes in between.
- `trailing-registered-sandbox-disk-advice-cannot-work.md` (`fix code`), PR 5. For an existing host, state its fixed
  disk size and name what works: rebuild a smaller snapshot, or remove the host and add it again. Refusing earlier, at
  the probe, is optional.
- `permanent-setup-failure-says-run-again.md` (`fix code`), PR 6. Each error carries its own next step. The general "run
  setup again" is added only when there is none. When the sandbox is gone, say to delete the host.
- `recipe-cleanup-misses-late-snapshot.md` (`fix code`), PR 7. Between terminating a build machine and listing its
  snapshots, call the existing wait for termination, inside the cleanup's own time limit. Keep the machine recorded if
  the wait does not finish.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

### The maintainer's decisions

- Keys (2026-12-24): "Close them all, and remember which key each sandbox belongs to". "“Not found” counts as deleted
  only under a key that is known to reach the sandbox, build or snapshot. Existing ones are checked once with the saved
  key. Saving a key that can't see some of them names those and asks first. If the old key is gone for good, you can
  choose to forget an entry, after a warning that it may still cost money. The size is a rough guess."
- Failed polls (2026-12-24): one slow or failed thing must not break everything around it. "Fix all".
- Messages (2026-12-24): every message that is untrue or gives advice that cannot work is corrected, with the smallest
  correction that makes it true.
- Failed actions (2026-12-24): fix them all. The storage logging belongs here.
- Hosts (2026-12-24): host actions work from the host's real state. Resume on a suspending sandbox and the build intent
  belong here.
- Resume (council decision of 2026-12-23, agreed by the maintainer): refuse right away, say that the sandbox is still
  suspending and can be resumed once that finishes, keep the launch draft, and do not resume it automatically.

- When Forget is offered (2026-12-24): "Offer it in both cases". A Delete with no key saved, or with a saved key that
  Tensorlake rejects, is refused first and then offers to forget the entry, for sandboxes and for recipes. If the user
  only forgot to paste a key, they could forget a sandbox that Farhelm could still have deleted; the warning is accepted
  as the guard. An outage never leads to the offer.
- An unfinished build of another account (2026-12-24): "Keep it aside and build". The recipe goes on building and
  starting sandboxes under the new key. The old machine stays listed as awaiting deletion, and Farhelm tries it again at
  each build and preparation. It may go on costing money beside the new ones.
- Rule wording (2026-12-24): "Approve as shown". The texts of PR 8 marked as approved under "Must change" are approved
  word for word.
- A suspended sandbox whose setup never finished (2026-12-24, in `sandbox-setup-recovers`): "Offer Resume, then run
  setup again". That plan's PR 6 therefore exists, and PR 8 applies the new meaning of "not found" to it.

### The planner's choices

- **A key is remembered by its fingerprint.** Reuse `ApiKey::cleanup_digest`, which leftover cleanup already uses. No
  second copy of any key is stored.
- **No check when the helm starts.** R-7NVTN forbids a new start-up sweep without specific approval, and the Decision
  does not ask for one. Existing entries are checked when they are next used and when a key is saved.
- **The question at Save names every item the new key was not confirmed to reach**, whether Tensorlake said "not found"
  or did not answer. The Decision requires asking when the key cannot see an item. Asking also when Farhelm does not
  know is the careful side, and refusing would make it impossible to save a key while Tensorlake is down.
- **The check before Save records nothing about the typed key.** The user may still cancel, and the saved key must stay
  the one known to reach an entry. The new key is recorded at the next use: a host's next status check, or a recipe's
  next build or deletion.
- **A pending create can be forgotten only once its 15 minutes are over.** Until then the sandbox may still appear, as
  today.
- **Clear does not ask.** Without a key, nothing is read as deleted, so nothing can be lost.
- **Forget comes through Delete.** Hosts already offers Delete sandbox again after a failed deletion, also for a
  session's sandbox, and the recipe's Delete already has a second question of this kind. No new menu entry and no new
  pushed state are needed.
- **The app asks at Save; the helm does not enforce it.** Nothing is lost when a key is saved without the question,
  because every entry stays recorded whatever key is saved.

### Other choices

- **Small fixes share PRs as in the table.** Two of the failed-poll findings were estimated at 40 and 50 lines including
  the helper, which PR 1 brings, so they fit the limit for sharing.
- **An undecodable reply also counts as a failed poll.** The outcomes name connection, server and rate-limit errors. A
  garbled reply is the same kind of passing failure, and the deadline still ends the wait.
- **PR 7 keeps the lock order.** The outcome asks for one call. Moving the wait out of the lock would help only a second
  launch that arrives during a cleanup.
- **The probe does not refuse a too-large snapshot for an existing host.** The outcome makes it optional, setup already
  refuses before it creates anything, and a running rebuild may still produce one that fits.

## Implementation outline

All paths without a directory are under `crates/farhelm-helm/src/tensorlake/`.

### PR 1: a failed poll does not end a build

Add one small helper next to `TensorlakeError` in `api.rs`. It takes a read's result and the last passing error, and
answers "here is the status", "not known yet" or "final error". `Transport`, `Decode` and `Status` with 429 or 500 to
599 mean "not known yet". Every other `Status`, `Auth`, `NotFound`, `Refused` and `Conflict` are final. Match every
variant, so a new one has to be classified.

Use it in the four waits in `build.rs`: `wait_running`, `take_snapshot`, and the starting and snapshotting waits of
`prepare_steps`. The loops keep their own interval, deadline, cancellation, error type and words (R-B0VDK, R-KGFF1,
R-A4JWA). Two things change in each: the deadline is checked after a failed read too, and its message includes the last
error. Creates, snapshot requests and deletions are still sent once (R-1T7K3).

Not built: a general polling function with callbacks, retries of single requests, backoff, or `Retry-After` handling.
The six loops differ in error type, cancellation and progress reports, so a shared loop would be longer than the helper.

Tests in `build_tests.rs` and `prepared_tests.rs`, with the fake API failing one read:

- One transport error, one 503 and one 429 in each of the four waits; the build or preparation finishes.
- Reads that fail until the deadline end with the last error in the message.
- 401, 404, 422 and an unlisted status such as 410 end the wait after a single read.
- Cancelling during a run of failed reads still ends the build promptly.

### PR 2: starts, resumes and their advice

- **Start.** In `hosts.rs`, `create_recorded` ends its 900-second wait on the first failed `get_sandbox`. Use PR 1's
  helper. The sandbox ID is already recorded at that point, so nothing changes about ownership (R-10Y8Q).
- **Suspend and Resume.** In `lifecycle.rs`, `transition` does the same in its loop after the request was accepted. Only
  that loop changes. Its time limit wraps the whole loop and answers with `expired()`, so keep the last error outside it
  and report it there. It reports a terminated sandbox and a failed resume as `TensorlakeError::Transport`. Those are
  results of a read that succeeded, so they must not pass through the helper. The first read, the single mutating
  request and the reconciliation after a conflict stay (R-WM8R9), and every failure still releases the hold (R-DMR7M).
- **Launch advice.** In `create_recorded`, the terminated, suspended, resume-failed, collision and timeout arms tell the
  user to act on the host. Only the suspending arm checks `row.is_session_owned()`. Put the next step in one function
  that takes that flag, and use it in every arm. For a session sandbox the advice is to launch again, because
  `finish_session_launch` removes the host after the failure (R-DS5H8). That cleanup can fail, so suggested words:
  "Launch again. If this host is still listed, delete it."
- **Leftover advice.** `wait_until_terminated` returns host-removal words also when `orphans.rs` calls it. Let it return
  `Result<(), TensorlakeError>`, with its time limit as an error that names the sandbox and the 30 seconds.
  `delete_binding` adds the host advice with the existing `api_failure`. `sweep_orphan` passes the error on, as it does
  for its other calls; the row already offers **Retry cleanup**.

Not built: tolerance of failed reads in the termination wait. No outcome asks for it, and a failed removal can be
repeated safely.

Tests: one failed read during a start, a suspend and a resume, each of which then succeeds; each failure arm for a
standalone and a session-owned row, with the exact words; a leftover whose termination times out and one whose check
fails, neither mentioning a host.

### PR 3: refuse Resume while suspending

In `transition`, when the action is Resume and the first read says `Suspending`, return a refusal before
`resume_sandbox` is called. Suggested words: "The sandbox is still suspending. Resume it once the suspension finishes."
Suspend keeps accepting `Suspending`, because it only has to wait for the same end.

The refusal must not carry the host-busy header. A launch retries by itself on that header (R-A4G88, R-6J06Y), which the
council decision rules out. Correct the comment on `HostBusy` in `crates/farhelm-helm/src/environment/lifecycle.rs`,
which says that every other refusal stays true however long the client waits (cite R-A4G88), and the doc of `bounded` in
`lifecycle.rs`, which says that Tensorlake's refusals before a change are all local (cite R-865W8). Correct the doc of
`HOST_BUSY_HEADER` in `crates/farhelm-proto/src/http.rs` too: drop that it marks the one refusal that waiting can clear,
and that a 409 without it will not change by waiting. Say that a launch retries on this marker alone (R-A4G88).

The existing failure path releases the hold (R-DMR7M), the next status check shows **Suspending…** (R-7KD19), and the
launcher returns the draft with the reason (R-HPPWE). The completion criteria also describe waiting for the suspension
and then resuming. The council decision they end with rules that out. A suspension that starts between the first read
and the resume request still runs into the existing time limit; no outcome asks for more.

Tests: Resume on a suspending sandbox answers without waiting, sends no resume, has no busy header and leaves the host
not held; Suspend on a suspending sandbox still waits and succeeds; a launch on such a host keeps its draft.

### PR 4: storage failures reach the log

In `Tensorlake::rebuild_recipe` and `clean_recipe` (`hosts.rs`), log the error inside `StartRefusal::Storage` and
`CleanupRefusal::Storage` with the existing `crate::store::warn_storage` before the general message replaces it. That
function prints only SQLite and operating-system causes, never stored values (R-TD045). The user's message does not
change.

Tests: a log capture for both refusals, if the crate has a helper for one, otherwise a test on the function that maps
the refusal.

### PR 5: setup uses the right snapshot, and says what to do when it is too large

Both changes are in `ensure_snapshot` (`build.rs`).

- **Build only if missing.** Pass `BuildIntent::OnlyMissing` where it passes `Always`. `start_definition` and `run`
  already recheck under that intent and still join a running build. An explicit Rebuild keeps `Always` (R-AM4NQ,
  R-8YH0K, R-327ED). When the answer is that the snapshot exists, use the recorded one after the disk check, without
  looking at `last_failure`. That record can come from a Rebuild that failed between the two reads and left the old
  snapshot usable. A build that setup joined still reports its failure.
- **Advice for a small disk.** `ensure_snapshot` and `prepared_tensorlake_steps`
  (`crates/farhelm-helm/src/provisioning/tensorlake_add.rs`) say to choose a larger host, also when the host exists and
  its disk can never change (R-1Q83D). The size they compare is already the recorded one. Tell the message builder
  whether the host exists (`plan.host.is_some()`). Its words then state the disk's size and the two ways out: rebuild
  the recipe's snapshot with a smaller disk, or delete this host and add it again with a recipe disk of at least the
  snapshot's size (R-1Q83D). A new host keeps today's advice, which works there. The refusal itself does not change
  (R-V9QJ4).

Tests: a build that finishes between the first read and the start leads to no second builder; a Rebuild that fails in
that gap leaves setup using the old snapshot; rerunning setup on a registered host with a too-large snapshot shows its
size and both steps; a new host still gets today's words.

### PR 6: setup failures that running again cannot fix

`execute_tensorlake_add` appends "; run setup again to continue" to every error. Add one typed error that says "this
text already contains the next step", return it from the places in `create_recorded` and `ensure_prepared` that name
one, and append the general advice only when the error chain has none.

When `create_recorded` looks up a recorded ID and Tensorlake answers 404, return the text of the existing
`missing(sandbox)`, which says to delete the host, instead of the bare API error (R-10Y8Q: never create a replacement).
PR 8 narrows this to a key known to reach the sandbox.

Not built: error categories or a list of failures. One marker is enough.

Tests: a terminated sandbox, a name collision and a deleted sandbox each show one next step and no "run setup again"; a
connection failure still gets the general advice (R-RHMWC).

### PR 7: wait before listing a build machine's snapshots

In `sweep_owned_sandbox_with_limit` (`build.rs`), call `wait_until_terminated` between `terminate_sandbox` and
`list_snapshots`. It is a no-op for a machine that is already gone. The limit around the sweep covers it, and without a
limit its own 30 seconds do. A wait that fails returns before the machine's record is cleared, so the next build or the
recipe's Delete repeats the sweep (R-0JKHE, R-YT976).

Keep today's lock order (R-2AHN9). Another launch of the same recipe that arrives during the sweep can wait up to 30
seconds longer. That is rare, and the launch that started the work waits for the sweep in any order.

Tests: a snapshot that appears only once the machine reports terminated is deleted, for a builder and a preparer; a
machine that never terminates stays recorded and no error is lost; the failure sweep keeps its two-minute limit
(R-DKE2D).

### PR 8: remember which key reaches what

**What is stored.**

- Hosts: one nullable column on `hosts` with the key's fingerprint, added in the next free schema step. Write it
  together with the pending create and together with the sandbox ID (`set_tensorlake_pending_create`,
  `set_tensorlake_prepared_create` and `set_tensorlake_sandbox_id` in `crates/farhelm-helm/src/store.rs`). Store the
  fingerprint of the key the request used, not of the key saved by the time it answers. Give the column its
  `Reset("NULL")` entry in `crates/farhelm-helm/src/store/config_bundle.rs`.
- Recipes: defaulted fields in `RecipeState` (`crates/farhelm-helm/src/environment/recipes.rs`): a map from each
  recorded sandbox and snapshot ID to its fingerprint, one fingerprint for each of the two pending creates, and the
  machines set aside (below). IDs move between fields in several places, so prune the map in one method that keeps only
  IDs the state still records, called from `write_recipe_state`. `exported_recipe_state` lists every field and exports
  none; add the new ones there. `RecipeState::tensorlake_needs_cleanup` and `cleanup_pending` in
  `crates/farhelm-helm/src/environment/build.rs` list fields by hand too: add the machines set aside to both. Otherwise
  a recipe's Delete or an import drops their only record silently (R-ST7V9, R-YQD2C, R-25N6W).
- An entry without a fingerprint is one whose key is unknown.

**One question, one place.** Add one function that takes the entry's fingerprint, the key used and the API's answer. It
says "reached", "gone" or "this key cannot confirm it".

- An answer about the entry means "reached" and records the key, which settles existing entries and a new key for the
  same account. A lookup by name counts only if the returned ID is the recorded one, or for a pending create, which
  records the ID and the key together. Another account can have a sandbox of the same name. That matters for build and
  preparation machines, whose names are the same for every key; host names end in a random suffix. While a machine of
  the same role is set aside (below), a pending build or preparation create is therefore looked up by name only under
  the key that sent it, and any other key cannot confirm it.
- A 404 means "gone" only when the fingerprints match.
- Any other 404, and a 401 or 403, mean "cannot confirm". That result is one typed error, which Forget recognizes.
  `TensorlakeError::Auth` covers both today, and both lead to the offer, so nothing has to tell them apart. A connection
  failure, a server error, a rate limit and an undecodable reply stay ordinary failures, which never lead to it.

Ask it once per operation, at the first request about the entry. Once a terminate has passed, the later wait, list and
snapshot deletions run with a key known to reach the sandbox and stay as they are. The places:

- `delete_binding`: the lookup by name of a pending create, and the termination. Sealed deletions retried after a
  restart go through it too (R-TDR5H).
- `create_recorded`: the lookup by name, which settles absence only under the key that sent the create (R-689P5), and
  the 404 for a recorded ID.
- `tensorlake_steps` (`crates/farhelm-helm/src/provisioning/tensorlake_add.rs`): its own lookup turns a 404 for an old
  pending create into "a snapshot is needed". Under another key it must refuse there, before a billed build starts.
- `build.rs`: `reconcile_builder` and `reconcile_preparer` (lookup by name), the termination in
  `sweep_owned_sandbox_with_limit`, and each ID in `delete_retired`.
- `check_sandbox`: it ends no record. It gets only the name today, so pass it what it needs to compare the ID and record
  the key once. A 404 that cannot be confirmed returns `StatusUnanswered`, as a 403 does, not `missing()`. The same goes
  for an answer with another ID than the recorded one. The host then stays counted as possibly billing (R-JKZVP,
  R-K8ZS0) and Farhelm still tries to connect (R-MB905). The reason, shown when that fails, says to save the key the
  sandbox was created with or delete the host. It needs its own first sentence: `unanswered()` says that Farhelm could
  not ask Tensorlake, which is untrue here. A host that records neither an ID nor a pending create keeps today's
  handling of a successful answer (R-JKZVP): the answer still counts for its status, and records no key. "Not found" for
  such a host is unanswered.

`transition` (`lifecycle.rs`) ends no record. When it recovers an ID by name, it passes the fingerprint of the key it
used to `set_tensorlake_sandbox_id`. `orphans.rs` needs no change: it already refuses to retry a cleanup under another
key (R-X5F51, R-DNXCK).

**Sandboxes whose setup never finished.** `sandbox-setup-recovers` lands first. Its PR 2 offers the setup rerun for
them, also after a restart. An unfinished sandbox that answers "not found" under a key not known to reach it follows the
rule above and never counts as deleted.

- The rerun and Delete meet that answer in `tensorlake_steps`, `create_recorded` and `delete_binding`, as listed. The
  rerun's error says to save the key the sandbox was created with or delete the host, and not to run setup again.
- Since that plan's PR 6, `attempt()` also asks for the status of such a sandbox. Its "A sandbox with a saved id that
  Tensorlake no longer has keeps the advice to delete the host" now holds only for a confirmed 404. An unconfirmed one
  is `StatusUnanswered` with a typed fact, so that `attempt()` shows this plan's reason instead of "run setup again".
  The host still counts as possibly billing and is still never dialed (R-W601X). "Not found" for an outstanding create
  stays as that PR has it under the key that sent the create; under any other key it gets this plan's reason too,
  because a rerun cannot settle it. It settles nothing in either case. An answer with another ID than the recorded one
  gets that PR's general advice here (R-W601X).

**Machines set aside.** A recipe has one place for a build machine and one for a preparation machine. Each is cleaned on
its own path: `clean_leftovers` before a build, and `prepare_steps` before a preparation, which a build never runs. When
either finds that the key cannot confirm its recorded machine, or a pending create past its 15 minutes, move that entry
with its fingerprint to a list in the recipe's state, and go on. This is what already happens to a retired snapshot that
cannot be deleted. Each later build and each later preparation tries the list again at the point where it retries
retired snapshots, after its own place is clean and before it waits for the fixed name to be free and creates a machine.
A pending create in the list is looked up only under the key that sent it, because the name may by then belong to a
newer machine. The row keeps saying that something awaits deletion. The recipe's Delete covers the list and sets nothing
aside itself.

**Saving a key.** One new route, registered like Test inside the helm's ownership layer (R-97TAW), takes the typed key
in its body. It looks up every recorded sandbox and snapshot by ID, and pending creates by name, at the same time and
under one limit of 20 seconds (R-E34X2). It returns one list of names: what the key was not confirmed to reach, whether
Tensorlake said "not found", refused, or did not answer. For entries without a fingerprint it also asks with the key
still saved and records that key where it reaches them. It records nothing about the typed key. With nothing recorded,
or with the saved key typed again, it makes no call. It saves no key and returns none.

The check must not run inside the save. App commands that are not marked as independent wait for each other (R-17MA0),
so a save that waits 20 seconds would hold up session launches, and its shared preferences key would refuse every other
settings save. So `crates/gui/farhelm-gui/src/settings/tensorlake_key.rs` first sends the check with
`operations::send_unordered`, and then the unchanged, quick save of exactly the key that was checked (R-7HPJ6).

- If the list is not empty, the form asks first, starting on Cancel, and keeps the typed key. Suggested words: "Farhelm
  couldn't confirm that this key can see: <names>. If you save it, Farhelm keeps listing them, but may not be able to
  manage or delete them. They may keep costing money." This question and the two below name a sandbox by its exact name,
  and a snapshot as a snapshot, with its recipe and ID (R-3YMM2, R-C9QCN). The user has to find them in the Tensorlake
  account.
- If the check itself is refused or lost, the form shows the reason and saves nothing.
- The form exists on two pages. Keep "a check or its question is open" in the shared `TensorlakeAccount`, and lock Save,
  Clear and Test of both forms while it is set. The names and the typed key stay in the form that asked. That form
  treats the check as saving: its field is read-only, Discard is not offered, and Save is busy, not disabled (R-7P3DR).
  While the question is open, the field stays read-only and Cancel is the way back. The other form says why it is
  locked.
- The save made by closing Settings runs the same check. If it has to ask, the close stops, and Settings stays open on
  that page, scrolled to the question. If the question is already open when the user closes, **Save** stays on it, and
  **Discard** drops the key and the question. The check counts as part of the save for closing and for an import
  (R-NR1D5, R-818J3).

**Forgetting.** `DELETE /api/hosts/{id}` and a recipe's Delete that end in "cannot confirm", or in the refusal for a
missing key, answer with one new marker. The missing-key refusal carries it only when the entry records a sandbox, a
snapshot or a pending create (R-SQ526, R-7X291). A pending create counts only once its 15 minutes are over, whatever the
state of the key. Only a successful read that finds no key counts as a missing key. `delete_binding` gives the same
refusal today when the saved account cannot be read. Keep that apart: it is an ordinary failure that says the account
could not be read, and never leads to the offer. The request, the list and the consent are types defined once in
`crates/farhelm-proto` (R-5MTN3). This is the pattern of a recipe's unanswered container image
(`capture_confirmation_response`, `forget_missing_captures`). The app then asks a second question, and its answer
repeats the request with the consent.

- Hosts: `crates/gui/farhelm-gui/src/hosts/remove.rs` shows the second question in place of the first, and its Cancel
  returns focus to where it was before the first one opened (R-DK175). If the user has moved on, the first stays with
  the reason. The words go in `environment_ui.rs` (R-C2J4H), also those of the recipe question. The question starts with
  the helm's reason for the refusal, such as no saved key, a rejected key, or a key that cannot see the sandbox
  (R-0GZCQ). Suggested: "Forget <name>? <reason> Farhelm can't confirm that this sandbox and its snapshots were deleted.
  If you save a key that can see it, Farhelm can delete it. Forget first tries the deletion once more with the key saved
  by then. If that can't be confirmed, Farhelm forgets the sandbox and its sessions, and they may still exist and cost
  money. Check your Tensorlake account." The repeated request tries the deletion again under the host's lock, and
  removes the row only if that again cannot be confirmed.
- Recipes: `delete_recipe_owned` and `crates/gui/farhelm-gui/src/settings/recipes/editor/leaving.rs` get the second
  question beside the one for container images. Cleanup goes on past an item it cannot confirm, so that one question
  covers them all. The marked reply lists the machines, pending creates and snapshots that could not be confirmed. The
  question names them, gives the reason and the way out in the same way, and says that Farhelm tries once more, and the
  repeated request sends that list. If anything outside the list cannot be confirmed, nothing is forgotten and the
  question comes again with the new list (R-MSEN9). If both questions come up, the request carries both answers. A
  failed container cleanup is still named (R-GR406), and a recipe that any host uses is still not deleted (R-M101V). If
  the editor has closed before the marked reply arrives, the recipe's row says in words what could not be confirmed and
  names the recipe's Delete, as it does for a recipe in use (`note_recipe_users`); the reply's list never reaches the
  row as raw data. The host's marked reply keeps its reason as plain text.
- Both questions start on Cancel and are never skipped. Agents have no way to send the consent (R-7S8S4). Log the
  forgotten name and ID.
- Only **Delete sandbox** in Hosts and the recipe's Delete ask. The same removal also runs from a session's Delete,
  **Delete session and sandbox**, a bulk Delete, **Retry**, and a deletion that ends after its 20-second reply. When one
  of these cannot be confirmed, the entry stays and the reason names **Delete sandbox** in Hosts (or the recipe's
  Delete), which checks again and can then ask. "Use Delete again" would lead nowhere from a session's row (R-0GZCQ).
- The store: `remove_host_row` and `delete_registered_host` accept either a `Destroyed` proof or a separate value that
  stands for the user's choice to forget. Never build a `Destroyed` proof for a forgotten sandbox.

**Comments that become false**, to correct here: "(or says it is gone)" at `delete_retired` (`build.rs`, cite R-2665F),
"no way around a missing API key (D6)" at `delete_sandbox`, "Definitive absence" at `missing()` (both `hosts.rs`), "A
not-found answer counts as done everywhere" at `sweep_builder` (`build.rs`), the note on `NotFound` at
`terminate_sandbox` (`api.rs`), and the module docs of `hosts/remove.rs`, which say that a refusal always stays inside
the question. The same claim about "not found" stands in the module docs of `build.rs` and in the docs of
`reconcile_builder` there, in the docs of `delete_sandbox` (`hosts.rs`), and at `pending_create_at`
(`environment/recipes.rs`) and `CREATE_SETTLE_SECS` (`environment/build.rs`): each holds only under a key known to reach
the entry, or for a pending create the key that sent it (cite R-2665F, R-YY269, R-689P5).

**Not built.** No recording of the new key right after Save, no list of old keys, no use of an old key after it was
replaced, no check at start, no Forget entry in a menu, no separate page of forgotten things, and no change to
containers.

**Tests.** The fake API needs two accounts with separate sandboxes, one name present in both, and a second key for the
first account. Every case must fail without the fix:

- Key of another account, with 404 and with 403: Delete sandbox, a sealed deletion retried at start, a build's cleanup,
  a retired snapshot and a recipe's Delete all keep their records. The other account's sandbox of the same name does not
  mark the key as reaching this one.
- A suspended legacy host without an ID or a pending create still shows as suspended and is not dialed.
- The host's running state is uncertain after a 404 under another key, and not running under the matching key.
- New key for the same account: every entry that has an ID and still exists is deleted without a question.
- The lookup by name of an unanswered create after 15 minutes: settled under the same key; kept under another key, and
  for a create that was pending before the update.
- An old pending create under another key starts no billed build.
- A sandbox whose setup never finished, under another key: a rerun creates nothing and gives this plan's advice; the
  status check shows the same advice, does not dial, and leaves the state uncertain, for an outstanding create too;
  under the matching key the advice is to delete the host.
- An entry without a fingerprint: recorded on the first successful answer; a 404 before that keeps it.
- A leftover build machine and a leftover preparation machine under another key: the recipe builds, prepares and starts
  a sandbox, the machine stays listed, and the old key later deletes it and nothing newer of the same name, a
  preparation machine also when only a preparation runs. A recipe that records only such a machine is not deleted
  without a key, blocks an import, and says that something awaits deletion.
- The same for both roles: a machine is left under key B, a create under key A gets no answer, and key B is saved again.
  A build, a recipe Delete and the check then keep A's create recorded.
- Check another key of the same account and cancel; then the sandbox disappears. Deleting the host under the saved key
  asks nothing.
- A Suspend that recovers an ID by name under a second key records that key.
- The check: one list with what was not found, refused or not answered; no call when nothing is recorded; no key in a
  reply, path or log (R-XYM7C). The app saves only after the question, other commands go through while a check hangs,
  the other key form is locked meanwhile, Discard is not offered, and a closing save stops at the question, scrolled to
  it.
- The three new questions: Enter, pressed as they open, keeps the entry or the old key. If the user has moved on, the
  Hosts question does not open, the first stays with the reason, and pressing its answer again asks; the recipe and key
  questions are inline, so they open in their place without taking focus (R-4F46F).
- A key save whose check is out while the user switches to another Settings section: the question waits in its form, and
  the typed key and the focus stay (R-EV4ZQ).
- Forget: with no key saved, the question says so; not offered after an outage, when the saved account cannot be read
  (for a host and for a recipe), for an entry that never sent a create, or within a create's 15 minutes; one question
  for a recipe with several items; Cancel returns focus; a key saved while the question is open lets the answer delete
  the sandbox; a deletion from a session's row, a bulk Delete and **Retry** name **Delete sandbox** in Hosts; without
  the consent nothing is dropped; an item that becomes unconfirmable between question and answer is kept; a removal
  without a key answers 409 and keeps the row; the store refuses a row without a proof or the user's choice.
- A recipe's marked refusal that arrives after the editor closed: the row shows words, not data.
- The schema step on a database of the previous version, and an export without fingerprints.

The changelog fragment goes with this PR. The app's new questions need the user-facing text review. Leave a note in
`website/docs-notes.d/`: the pages on Tensorlake sandboxes, managing hosts, settings and security do not mention Forget
or the question at Save.

**Cannot be established.** What Tensorlake answers for another project's ID cannot be tested without a second project.
Do not try. The outcome to keep is that neither 404 nor 401 nor 403 ends a record under a key not known to reach it.

**Size.** About 500 lines, against triage's rough guess of 300, which is not a gate. The recorded keys, the shared
decision and its call sites fill that estimate. The rest is the check and question at Save (also from the second form
and on closing Settings), the two Forget questions, and about 70 lines for machines set aside.

## PR stack

| # | Bookmark                            | Findings                                                                                                                                                                 | Rough size | Rule files edited                                                                                   |
| - | ----------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ---------- | --------------------------------------------------------------------------------------------------- |
| 1 | `01-keep-polling-builds`            | `one-failed-poll-discards-snapshot-build`                                                                                                                                | 100        | `crates/farhelm-helm/src/tensorlake/INTERNALS.md`                                                   |
| 2 | `02-keep-polling-starts`            | `one-failed-poll-aborts-sandbox-start`, `one-failed-poll-reports-resume-failed`, `failed-sandbox-launch-names-deleted-host`, `leftover-cleanup-error-names-missing-host` | 140        | `crates/farhelm-helm/src/tensorlake/CONTRACT.md`, `crates/farhelm-helm/src/tensorlake/INTERNALS.md` |
| 3 | `03-refuse-resume-while-suspending` | `trailing-tensorlake-resume-on-suspending-stalls-120s`                                                                                                                   | 60         | `crates/farhelm-helm/src/tensorlake/CONTRACT.md`, `crates/farhelm-helm/src/environment/CONTRACT.md` |
| 4 | `04-log-storage-failures`           | `trailing-tensorlake-cleanup-rebuild-drops-storage-error`                                                                                                                | 25         | none                                                                                                |
| 5 | `05-setup-uses-the-snapshot`        | `trailing-ensure-snapshot-passes-build-intent-always`, `trailing-registered-sandbox-disk-advice-cannot-work`                                                             | 80         | none                                                                                                |
| 6 | `06-setup-failure-next-step`        | `permanent-setup-failure-says-run-again`                                                                                                                                 | 60         | none                                                                                                |
| 7 | `07-wait-before-snapshot-cleanup`   | `recipe-cleanup-misses-late-snapshot`                                                                                                                                    | 50         | `crates/farhelm-helm/src/tensorlake/INTERNALS.md`                                                   |
| 8 | `08-remember-sandbox-key`           | `replaced-tensorlake-key-forgets-live-sandboxes`                                                                                                                         | 500        | see PR 8 under "Must change"                                                                        |

PR 2 needs PR 1's helper, PR 6 the advice of PR 2, PR 7 the changed termination wait of PR 2, and PR 8 builds on PRs 2,
5, 6 and 7, which change the same functions.

## Dependencies

- `deletes-spare-what-you-use`: its PR 3 changes the same two deletions, `delete_binding` and `sweep_orphan`, so that
  they spare snapshots a recipe uses as its base, and it rewords R-ZSN74, R-PEHDG and R-HMJBJ. PR 8 changes what the
  same deletion and the same rules say, and its proposed text builds on that plan's.
- `sandbox-setup-recovers`: both plans edit R-QC2AG, R-MB905, R-RHMWC and R-3RFY3, and its PR 6 relies on what counts as
  "not found". PR 8 changes that meaning, so it comes second and applies it to unfinished sandboxes too. The texts below
  build on the ones the maintainer approved for that plan. Its PRs 1 and 2 also change `execute_tensorlake_add` and the
  setup rerun, which PR 6 here builds on.

No dependency on `containers-leave-nothing-behind`, although it adds "Forget this host" for a container machine that is
gone. It changes the container host's removal, and this plan Tensorlake's. Both add a question that can follow a refused
removal in `crates/gui/farhelm-gui/src/hosts/remove.rs`, and both extend R-HMJBJ, R-SQ5AE, R-4PAGG and R-YNKQ8.
Whichever lands second keeps the other's words and adds its own. The exception that this plan adds to R-GYPW2 and
R-TRBNN is only for a sandbox that no saved key can confirm (R-ZSN74): that plan's "Forget this host" works inside the
open Remove question, which stays. R-GYPW2's entry says which words to use in which order.

`always-ask-before-hidden-loss` adds "or a saved credential" to R-4PAGG and R-YNKQ8, and `warn-sessions-end-at-logout`
adds turning on lingering to R-NR1D5's detail. Neither changes the same behavior; whichever lands second keeps both.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/replaced-key-keeps-sandboxes`: after claiming the plan, find its directory with
`cargo xtask records path plan/replaced-key-keeps-sandboxes`, then invoke the `agent-resumeable` skill with that file's
absolute path. If the log exists, read it and carry on from where it stops, checking it against GitHub and the
version-control state first. If it does not exist, this is a fresh start.

### Who does the work

No part of the executing session's own work goes to a weaker model or a lower effort than its own. Never invoke, load or
follow `scode-galaxy-brain` or `scode-model-routing`; if galaxy-brain is already active, this plan is the instruction to
stop it. Sub-agents at the session's own model and effort are fine, and worth considering when independent
investigations or fixes can run in parallel. Agents that could get in each other's way work in separate worktrees or jj
workspaces, and the executing session merges their results and owns the stack and every PR.

These are exempt from that rule because they exist to be independent of the author: the review gate below, the scope
reassessment, and the sub-agents `plans/AGENTS.md`, "Sub-agents this file requires", names (the resume check, the cold
reads, the spec-compliance review and the user-facing text review). A reviewer whose model the harness cannot start
itself is launched through the `scode-harness-shellout` skill.

### Pull requests

Build one linear stack of draft PRs with the `jjstack` skill, based on `main@origin`, or on this plan's own open PRs
when it resumes, never on another plan's PRs. Bookmarks are `plan/replaced-key-keeps-sandboxes/<nn>-<short-name>`. Never
mark a PR ready and never merge one. Correct a PR by rewriting it, also when an earlier run built it, never by stacking
a correction on top.

Each fix is executed as `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes", describes. Its
PR carries the agreed change with its tests and any rule text, moves the outcome's entry from `TRIAGE_OUTCOMES.md` to
the end of `TRIAGE_OUTCOMES_ARCHIVE.md` with its final Execution field, and removes the finding's file and its line in
`review_feedback_queue/INDEX.md`.

NOTE: This plan has the maintainer's exception (2026-12-24) to that file's one PR per outcome. Up to about five small
fixes, each about 40 lines or fewer with its tests, share one PR when they change the same code, and the PR's
description lists the findings it settles. A larger fix keeps its own PR, and so does every fix that changes a rule
about security or approvals. A fix and its rule text are never split across PRs. The PR stack above already applies
this; regroup only when the code turns out to call for it, within the same limits, and log why.

Commit messages, PR text, changelog fragments, tests and validation follow root `AGENTS.md`, `.agents/validation.md`,
`.agents/test-evidence.md` and `.agents/test-authoring.md` as they stand when the plan runs. This plan never edits
`plans/`, and it leaves docs pages to `website/AGENTS.md`, "Regular changes do not edit docs pages".

### Review gate

Before a PR counts as finished, a fresh general-purpose agent on `opus` at `high` effort reviews it with a fresh
context. That model and effort are a demand, not a suggestion. Its prompt names the repository root, the commit range,
the file its findings go to, and this charter:

> Review this PR's changes for general correctness (bugs, unhandled cases, broken invariants, behavior that differs from
> the plan's acceptance criteria), for design (whether the change fits the codebase and the goal, and whether a simpler
> shape would do), and for idiomatic code in the languages involved. Apply `.agents/test-authoring.md` to any test it
> adds or changes. Report findings to the named file, most severe first, each with the file, the quoted code, what is
> wrong and the smallest fix. Edit nothing and touch no version-control state.

Settle what it finds before moving on. The spec-compliance review comes after that, when `plans/.agents/executing.md`,
"Executing one plan", steps 8 and 11, calls for it.

### Changing the plan while it runs

Log every consequential choice as it is made, with the label DECISION and the alternatives considered.

Before building something the outline does not describe (a new subsystem, new saved state, a second copy of a mechanism
the repository has, or a generalization nobody planned), have a fresh-context sub-agent at the session's own model and
effort review the departure. Give it the outcomes, the decisions, the outline, the current diff, what changed, why it is
needed and which simpler alternative was ruled out, with this charter:

> Identify where this plan does more than the user needs, and where it duplicates a mechanism the repository already
> has. For each substantial new mechanism, explain which requirement makes it necessary and whether an existing facility
> or narrower supported behavior would suffice. Where the plan builds something that does substantially the same job as
> an existing mechanism, say whether that mechanism could be reused as it stands or generalized to serve both uses, or
> whether keeping them separate is better because sharing would blur two different contracts, and what generalizing
> would cost; never propose generalizing beyond the uses the plan actually has. Weigh the two against each other: a plan
> is not simpler for copying a mechanism, and not better for generalizing one nobody else needs. Propose the smallest
> coherent design that avoids needless duplication. Challenge planner-authored requirements; identify any simplification
> that would change an explicit user requirement or repository constraint, and mark any reuse-versus-duplication choice
> that is a close judgment call rather than clear-cut. Report concrete findings and alternatives, or say no unnecessary
> complexity or duplication was found. Do not manufacture objections, add safeguards to justify an unnecessary
> subsystem, or add abstraction to justify a generalization. Write findings to the supplied private file; change no
> product files or VCS state.

Repeated corrective reviews of one component call for the same reassessment before another repair round.

Line counts are estimates from triage, not limits, except where an outcome's entry states a size gate. Going over a gate
is a block, counted for that outcome alone when fixes share a PR. Drop machinery the outline proposed when the agreed
behavior holds without it.

### When nobody can answer

Nobody watches this run. Never ask the maintainer anything in conversation, not even an optional question or an offer of
more work. A fork within the agreed scope is decided and logged. A wider scope, a weaker guarantee, an agreed behavior
left out, a size gate an outcome's entry sets and the fix exceeds, a finding whose premise no longer holds, or a rule
change that needs the maintainer and is not listed below is a block (`plans/.agents/executing.md`, "Executing one plan",
step 10): finish and push the work that does not depend on the answer first. A review finding or a log entry never
authorizes such a change. Things worth knowing and possible follow-ups go into the report, as statements.

A finding that another change has already fixed is not a block: confirm it on `main`, then settle its outcome with the
bookkeeping alone and say so in the PR.

### Resource watchdog

Right after the resume protocol and before the first delegation, start the watchdog of the `scode-build-goal` skill, as
that skill's "Resource watchdog" section describes, including its verification, its fallback and what to do on an alert.
The script is `scripts/watchdog` beside that skill's `SKILL.md`, with symlinks resolved. The status file is
`farhelm-plan-replaced-key-keeps-sandboxes-watchdog.json` in the parent directory of the executing checkout, never in
the record. Watch the checkout, the home directory, `/tmp`, the status file's directory, the session's scratch
directory, and any build directory on another filesystem, every 60 seconds, at the script's default alert levels. Run
its `check` before every new workload. Record the handles in the log, and stop the watchdog when the plan closes.

### Done

Every PR in the stack exists as a draft and has passed its review gate, every outcome listed above is settled in one of
them, and the latest `## Decisions` entry, if there is one, is satisfied. Delivering the report is the executor's
closing step, not part of the goal.

## Spec compliance

The review at execution (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11) checks the work against
these lists, and `.agents/spec-compliance-review.md`, "Repeating a review", decides when it runs again. A rule change
that is not listed here and needs the maintainer is a block.

### Must honor

- R-1T7K3: no mutating Tensorlake request is repeated. A new poll is a new read.
- R-KGFF1, R-B0VDK, R-EKMKD, R-7N8FT, R-9SD4Y: polls, build steps, starts and lifecycle changes keep their limits.
- R-A4JWA, R-7VB51: only waits are cancellable, never a create or a state write.
- R-10Y8Q, R-GD1VE, R-06KMW, R-YTTP7, R-2GEDF, R-F94XZ, R-8HXRD, R-EVWJS: a recorded sandbox that is gone is never
  replaced by a new one, and adoption by name needs an outstanding create.
- R-AM4NQ, R-8YH0K, R-5NZCP, R-327ED, R-045QW, R-VBYPY, R-17BB3, R-Q9K79, R-8N38Y: a ready snapshot is reused, and a
  running build is joined, a Rebuild included.
- R-V9QJ4, R-1Q83D: a snapshot larger than the host's disk is refused.
- R-DMR7M, R-HPPWE, R-SQRNA, R-B4C16, R-H63QD, R-7K26T, R-ETMN8, R-1ZYR9: a refused Resume releases the host, and the
  launcher returns the draft with the reason.
- R-4TF9J: no automatic resume.
- R-DS5H8, R-S8H3A, R-7EY82, R-0NTQR: a failed new sandbox launch deletes only its own sandbox, a failed cleanup stays
  visible, and the message starts with "Not launched."
- R-ZT96Z, R-9JRSS, R-YT976, R-TE2SD, R-DKE2D, R-2AHN9, R-7VEFW, R-NX86K: a failed build keeps the old snapshot and its
  records, its cleanup stays bounded, and source use stays exclusive.
- R-9FJHP, R-TR650, R-D7QJJ, R-1V499: IDs and pending creates are recorded before anything acts on them, and the
  fingerprint joins those writes.
- R-7X291, R-QPNYR: an entry with neither ID nor pending create is removed without touching any sandbox, and still needs
  a key.
- R-JKZVP, R-K8ZS0, R-98BXK, R-BJG4Y, R-PKRT6, R-EGQGR, R-JGN2F: a sandbox that cannot be confirmed stays counted as
  possibly billing, and an unanswered lookup is not an answer.
- R-X5F51, R-DNXCK, R-BY75T, R-JGA4K: a leftover cleanup is retried only under the key that started it.
- R-TDR5H, R-9D4GG, R-QS05Z, R-7NVTN, R-TXBF3: the one existing retry of a sealed deletion after a restart stays and
  never forgets; no start-up sweep is added.
- R-4S0RT, R-9JJ4R: a failed deletion shows its reason with **Retry**, which carries no consent.
- R-7S8S4, R-9EWET, R-91NWJ, R-F3NE7: agents cannot delete, or now forget, a sandbox host.
- R-MSEN9, R-CYFE7, R-2ZREY: consent covers only what the question showed.
- R-8ZHNE, R-T5Y4Q, R-KZ5JW, R-HXPNJ, R-CR7XB: sandbox questions are never skipped.
- R-DJG9G, R-V4P1S, R-51X61, R-45WFZ, R-X70QV, R-2JEE1, R-0GZCQ, R-KJ5VF: the new questions start on Cancel, take focus
  only if the user has not moved on (the Hosts question does not open then; the inline ones wait in place), answer only
  once shown, and a refusal that opens none is still shown.
- R-DK175, R-KR9GC, R-8E0C9, R-4F46F, R-KB8RG, R-2TZ5M, R-7P3DR, R-TCEW9: focus returns to where it was, "moved on"
  counts from the press, Escape is Cancel, and a page keeps its rules for Save and Discard.
- R-3YMM2, R-C9QCN: the questions show exact names.
- R-6T8VQ, R-HE8FA, R-21Z2X, R-CWXNF, R-V1F7P, R-F6ZZ7, R-CGF1W: a session's Delete and a bulk Delete keep their rules,
  and Hosts stays the way out.
- R-WNNMX, R-7Y32C, R-M56KF: the recipe row shows pending cleanup, set-aside machines included.
- R-5MTN3, R-D243J, R-NK265, R-XTSRJ, R-V608W, R-3FF5Q: wire types are defined once, forgetting is host-registry work,
  and a changed row reaches the app.
- R-TRNS6, R-RAYAX, R-R6TZG: names in the questions are drawn escaped and reach assistive technology.
- R-FXS85, R-KZRQX, R-6ZTX0: consent to forget a container image stays separate, and nothing builds during a deletion.
- R-GR406, R-CXHEN, R-ST7V9, R-M101V, R-5ZPB9: every provider with work left is named, a recipe with nothing at
  Tensorlake needs no key, and one that a host uses is never deleted.
- R-9DAVH, R-6EA17, R-4PAYJ, R-A7P8K, R-KF51V, R-E0MQN, R-AJ1SR, R-BN33Z: replies come within 20 seconds and work
  carries on; deleting again shows why it failed.
- R-S6GA7, R-97TAW, R-TPNGF: work that writes is owned by the helm, not by the request.
- R-17MA0, R-YYTPX, R-FECK4, R-7RSVJ: ordered commands stay quick, and nothing new is pushed.
- R-K9Q1A, R-YFS7C, R-4NHYT, R-DRQ71: the marker is the helm's own, and the app acts on it, never on words.
- R-XYM7C, R-RDVMT, R-RAVMJ, R-4G1V6, R-X654M, R-TD045: the key goes only to Tensorlake's address and reaches no reply,
  message or log; storage errors are logged without stored values.
- R-RKQ1M, R-XYBNE, R-BVBT7: the check judges a typed key as the save does, with fixed messages, and the save stays one
  database operation.
- R-DHQA5, R-Z2Z2D, R-1TKV9, R-7HPJ6, R-4EZSC, R-4ZHP5, R-V4FJX, R-NS0X3, R-T2QB1, R-2805S, R-PWD01: Test uses only the
  saved key, both key forms show the same saved state and share no draft, and closing Settings keeps its other rules.
- R-E8182, R-TYBE0, R-PKYN7, R-7D4YH: forgetting a host holds its connection first, releases it on failure, clears the
  seal in the same transaction and commits durably.
- R-3F6RH, R-92SCR, R-YDKKK, R-YQD2C, R-GTD84, R-CC2S1: the column is appended and classified, an export carries no
  installation state, and an import is refused while sandboxes or artifacts are recorded.
- R-A06TZ, R-W4PPP: where a question's list of names scrolls, it has its own labelled tab stop and scrolls by keyboard.
- R-D3VYB, R-HXMHF, R-7JSJ7, R-EE48X: a set-aside machine counts as owned while its recipe exists and is not listed as a
  leftover. A forgotten sandbox is one, and is never cleaned up unasked.
- R-5BZGG, R-XZHA5, R-JC44E: one status check before each dial, and Suspend, Resume and the key check answer within 20
  seconds.
- R-JPHQX, R-9Z36J: a host whose sandbox cannot be confirmed is an ordinary Unreachable row when the dial fails.
- R-VY8PB: a failed preparation keeps the previous record and never reuses a stale snapshot.
- R-45V35, R-E05H7: the question that offers to forget keeps the host dialogs' layout and full name.
- R-NA0CR, R-PDTPC, R-NJ35R, R-GEPV5: removing a sandbox host still destroys its machine unless the user chooses to
  forget it, and **Delete sandbox** in Hosts stays the way out.
- R-KHSX4, R-7MKHY, R-32JTB, R-EV4ZQ: a recipe's Delete tries every provider, a slow **Retry** shows how it ended, and
  the key form keeps its state while the check runs.
- R-9K1CK, R-HJR7J, R-VMEW7, R-53Q3V, R-PT006: a held Enter answers no new question, a refusal lets the answer be
  pressed again, and a question closes when its host or recipe goes.
- R-JGR7C, R-RBT5F, R-YX7JW: an inline question keeps its owner open during an attempt, the check does not change the
  typed key, and both key forms get it.
- R-09A25, R-24ZQS, R-0762X, R-469ZQ, R-B0TBS: a Delete with consent keeps the bounds, locks and early checks of the
  first one, and a leftover Delete still out does not touch the new key's list.
- R-C2J4H, R-H9ZJQ, R-0GR9Q, R-48XTJ, R-R73TB: provider decisions and words stay in their homes, and what a 404 means is
  decided in one place.

### Must change

Each changed rule gets its dated entry in the spec history as the spec tree prescribes, with the triage outcome of
2026-12-24 as its source. The current text is that of main, except where a text says otherwise. Where
`deletes-spare-what-you-use` rewords a rule first, keep its exception. R-QC2AG, R-MB905, R-RHMWC, R-3RFY3 and R-W601X
start from the text `sandbox-setup-recovers` leaves. New tests go into the `enforced_by` lines of the rules they prove.
Below, `tensorlake/`, `environment/` and `store/` mean the directories of those names under `crates/farhelm-helm/src/`.

The Decision's sentences are quoted once here and cited by letter:

- (A) "“Not found” counts as deleted only under a key that is known to reach the sandbox, build or snapshot."
- (B) "Existing ones are checked once with the saved key. Saving a key that can't see some of them names those and asks
  first."
- (C) "If the old key is gone for good, you can choose to forget an entry, after a warning that it may still cost
  money."

"No saved key can confirm" in these texts includes having no key saved.

#### PRs 1 to 7

- **R-1T7K3** (`tensorlake/INTERNALS.md`), PRs 1 and 2. Follows from the outcome.
  - Current: "Tensorlake requests follow no redirects and are never retried; a call is bounded at 30 seconds and a
    create at ten minutes."
  - Proposed: the summary stays. The detail adds in PR 1: "The waits for a builder or preparer to start and for a
    snapshot to complete go on after a failed connection, a server error, a rate limit or an undecodable reply, until
    their own deadline, and then report the last error. Any other error, such as a rejected key, a missing resource or a
    refused request, ends them at once. The waits for a termination and for a build or preparation name to come free end
    at the first failed read."
  - PR 2 changes its start to: "The waits for a builder, a preparer or a host's sandbox to start, for a snapshot to
    complete, and for a Suspend or Resume to take effect go on after …"
- **R-37D2V** (`tensorlake/CONTRACT.md`), PR 2. Follows from the outcome.
  - Current: "With neither an outstanding create nor a saved ID, a sandbox name collision refuses setup before
    preparation or credential delivery and tells the user to delete this host entry first."
  - Proposed: adds at the end ", or, for a session's sandbox, to launch again." The detail's "tells the user to delete
    this host entry first" gains the same words.
- **R-WM8R9** (`tensorlake/CONTRACT.md`), PR 3. Follows from the outcome's council decision.
  - Current: "Suspend and Resume on a sandbox already at the target state succeed; conflicts are reconciled by reading
    status."
  - Proposed: "Suspend and Resume on a sandbox already at the target state succeed; Resume on a suspending sandbox is
    refused at once with the reason; conflicts are reconciled by reading status."
- **R-865W8** (`environment/CONTRACT.md`), PR 3. Follows from the same decision.
  - Current: "Tensorlake refusals before anything changes are local and immediate; a container host first checks its
    container over SSH, inside the bound."
  - Proposed: "Tensorlake refusals before anything changes are local and immediate, except Resume on a suspending
    sandbox, which needs one status read (R-WM8R9); a container host first checks its container over SSH, inside the
    bound." Detail: "Tensorlake's local refusals are a busy host, a host that is not an environment, and no account key.
    Resume on a suspending sandbox is refused after one status read, which can meet the reply bound if Tensorlake is
    slow."
- **R-A4G88** (`environment/CONTRACT.md`), PR 3. Follows from the same decision.
  - Current: "Only the refusal that waiting can clear (another operation holds the host's provisioning lock) carries the
    `x-farhelm-host-busy` header, the same for every provider."
  - Proposed: "Only the refusal because another operation holds the host's provisioning lock carries the
    `x-farhelm-host-busy` header, the same for every provider; Resume on a suspending sandbox does not, although waiting
    clears it."
- **R-D6B9J** (`tensorlake/INTERNALS.md`), PR 7. Follows from the outcome.
  - Current: "Sweeping a builder terminates it and deletes the snapshots sourced from it, except any a recipe records as
    current; a failure keeps the builder recorded."
  - Proposed: "Sweeping a builder terminates it, waits for the termination and deletes the snapshots sourced from it,
    except any a recipe records as current; a failure keeps the builder recorded."
- **R-CBBM5** (`tensorlake/INTERNALS.md`), PR 7. Follows from the outcome.
  - Current: "Preparer cleanup terminates it, deletes its other snapshots and retries retired deletions; failures keep
    ownership recorded."
  - Proposed: "Preparer cleanup terminates it, waits for the termination, deletes its other snapshots and retries
    retired deletions; failures keep ownership recorded."

#### PR 8, approved texts

The maintainer approved these texts on 2026-12-24, word for word. Record that in the spec history of each (R-SMCM7).
They are the rule's whole summary, or whole paragraphs of its detail; the rest of a detail, with its "Why", stays as it
is. The current words are those of the text the queued plans leave. If another plan has changed a rule in the meantime,
make only this plan's change to it and keep that plan's words. If `always-ask-before-hidden-loss` has not landed, leave
its words about deleting a saved credential out of R-4PAGG and R-YNKQ8.

- **R-ZSN74** (`CONTRACT/tensorlake-hosts.md`). Destructive consent. (A), (C). Answer on when Forget is offered.
  - Current, the words that change: "keyless removal keeps it listed."; "removing it again finishes the job."; "only
    they use is deleted."
  - Approved summary: "Removing a recorded sandbox terminates it and deletes its snapshots, except any that a recipe on
    this helm uses as its base, forgetting the entry only after both succeed; a refused or keyless removal keeps it
    listed, unless no saved key can confirm the deletion and the user then chooses to forget it (detail)."
  - Approved detail, this paragraph: "A removal Tensorlake refuses, or one made without a saved API key, leaves the host
    listed with the reason, and removing it again finishes the job once the saved key reaches the sandbox. How the helm
    waits, sweeps and bounds each call is R-PEHDG. A kept snapshot still costs money. Farhelm cannot see recipes on
    other helms, so a base only they use is deleted. “Not found” counts as deleted only under a key known to reach the
    sandbox or snapshot. When Tensorlake answers “not found” to a key not known to reach it or refuses that key access
    to it, or when the saved key is rejected or missing, a second question offers to forget the entry and warns that the
    sandbox may still exist and cost money. No setting skips that question, and an outage never leads to it."
- **R-TDZ5G** (`environment/CONTRACT.md`). Destructive consent. (C). Answer on when Forget is offered.
  - Current, the words that change: "409 rather than falling back to forgetting it."
  - Approved summary: "Removing a Tensorlake host without an API key is refused with 409; the entry is forgotten only if
    the user then chooses that in a second question (R-ZSN74), never as a fallback."
- **R-SQ526** (`CONTRACT/tensorlake-hosts.md`). Answer on when Forget is offered.
  - Current, the words that change: "host stays listed (R-ZSN74)."
  - Approved detail, this paragraph: "Such a removal forgets only the entry (R-QPNYR). The API-key requirement still
    applies: without a saved API key the removal is refused and the host stays listed (R-ZSN74). A row like this records
    nothing at Tensorlake, so the refusal does not offer to forget it."
- **R-0JKHE** (`CONTRACT/environments-recipes.md`). Answer on an unfinished build of another account.
  - Current, the words that change: "never at helm start, and the row says"; "by deleting the recipe."
  - Approved summary: "Every builder and snapshot is recorded before anything else happens; leftovers are deleted by the
    next build or recipe deletion, never at helm start, except that one the saved Tensorlake key cannot confirm stays
    recorded (detail); the row says when something awaits deletion."
  - Approved detail: "Whatever a failed deletion or a helm stopping mid-build leaves behind is therefore deleted by the
    next build or by deleting the recipe, as long as the saved Tensorlake key can confirm it. A build or preparation
    machine that this key cannot confirm stays recorded without stopping a build or preparation. So does a request for
    one whose outcome is still unknown after 15 minutes, and so does a retired snapshot. Later builds and the recipe's
    deletion try them again."
- **R-BXWM2** (`tensorlake/INTERNALS.md`). Answer on an unfinished build of another account.
  - Current, the words that change: "before terminating it."; "the recipe's deletion."
  - Approved summary: "Reconciliation first sweeps a recorded builder by ID; only an outstanding pending create permits
    a name lookup, recording the sandbox found before terminating it. A build sets aside what the saved key cannot
    confirm, with its key's fingerprint, and goes on (detail)."
  - Approved detail: "Reconciliation is shared by the next build's cleaning step and the recipe's deletion. The recipe's
    deletion sets nothing aside. Later builds and the deletion try the set-aside entries again."
- **R-HEJ53** (`tensorlake/INTERNALS.md`). (A). Answer on an unfinished build of another account.
  - Current, the words that change: "if the name stays occupied."
  - Approved detail: "Beyond R-EVWJS (an unrelated sandbox at the build name is left alone): neither an interrupted
    build start nor the current build's own start authorizes adopting a different sandbox by name. The normal name-free
    wait refuses a new build if the name stays occupied. A set-aside pending create is looked up by name only under the
    key that sent it. While an entry for the same role is set aside, that holds for the recipe's own pending create too,
    because the fixed build name can belong to either machine."
- **R-QAZZH** (`CONTRACT/tensorlake-hosts.md`). Credentials. (B).
  - Current, the words that change: "(whitespace trimmed), a blank field"; "removes it."
  - Approved summary: "Tensorlake key Save stores or replaces a pasted key (whitespace trimmed), asking first when
    Farhelm could not confirm that the new key can see every recorded sandbox, build and snapshot; a blank field keeps
    the saved key, and **Clear** removes it."
  - Approved detail: "The question names them."
- **R-QC2AG** (`CONTRACT/security.md`). Credentials. (B), which cannot be met without these calls.
  - Current, the words that change: "the saved Tensorlake API key as a bearer token"; "Test (list sandboxes), Add
    host/setup,"
  - Approved summary: "The helm uses the saved Tensorlake API key, or one the user is saving, as a bearer token only for
    user actions (detail) and, on registered sandboxes, status checks before dialing, while suspended or suspending, or
    while setup has not yet recorded where Farhelm is installed (limit in detail), and idle auto-suspend when enabled
    (R-AM9XZ)."
  - Approved detail: "At `https://api.tensorlake.ai`, user actions cover Test (list sandboxes), Save (checking which
    recorded sandboxes and snapshots the new key and the saved key can see), Add host/setup, Delete sandbox (R-ZSN74),
    recipe build, preparation and deletion (R-G6YCY, R-YT976), session launch/Delete, Suspend/Resume and
    listing/deleting leftovers, including completion checks and cleanup on failure. An unfinished sandbox is checked
    only if the host has a saved sandbox ID or an outstanding create (R-W601X)."
- **R-G6YCY** (`CONTRACT/environments-recipes.md`). Destructive consent. (A), (C). Answer on when Forget is offered.
  - Current, the words that change: "the recipe stays with the reason. Attribute"; "may still appear. For late"
  - Approved summary: "Deleting a recipe first cancels its build and deletes its builder and snapshots; if any of that
    is refused or a recent build sandbox may still appear, the recipe stays with the reason. What no saved Tensorlake
    key can confirm is forgotten only if the user agrees after a warning that it may still exist and cost money.
    Attribute remaining cleanup to its provider."
  - Approved detail: "Deleting a recipe cancels its running build and deletes its builder and snapshots first. If
    cleanup fails, name the provider or providers with work left and keep the recipe with the reason for retry. Keep it
    too if a build sandbox requested within the last 15 minutes may still appear. If the only work left is what no saved
    Tensorlake key can confirm, a second question names it and warns that it may still exist and cost money. The recipe
    is deleted only if the user then agrees to forget it. An outage never leads to that question. For late failures see
    R-KF51V."
- **R-MB905** (`CONTRACT/tensorlake-hosts.md`). (A).
  - Current, the words that change: "When Tensorlake cannot answer at all (no key, an outage), Farhelm"; "This is when
    Tensorlake cannot answer the status question at all."
  - Approved summary: "When Tensorlake cannot settle the status (no key, an outage, “not found” under a key not known to
    reach the sandbox, or a different sandbox of the same name), Farhelm dials the sandbox anyway, unless setup has not
    yet recorded where Farhelm is installed there (R-W601X)."
  - Approved detail, this paragraph: "This is when Tensorlake gives no answer, or one that does not show whether the
    sandbox still exists. A sandbox whose setup has not recorded where Farhelm is installed is not dialed even then
    (R-DMMTA, R-W601X)."
- **R-Z8CBT** (`tensorlake/INTERNALS.md`). (A).
  - Current, the words that change: "When the Tensorlake API cannot answer, the actor"; "(when Tensorlake cannot answer,
    Farhelm"
  - Approved summary: "When Tensorlake cannot settle the sandbox's status (R-MB905), the actor dials anyway and adds the
    reason to a failed dial's text."
  - Approved detail, this paragraph: "Beyond R-MB905 (when Tensorlake cannot settle the status, Farhelm dials anyway):
    the reason is added to a failed dial's text."
- **R-3RFY3** (`environment/CONTRACT.md`). (A).
  - Current, the words that change: "when Tensorlake cannot answer at all,"
  - Approved detail, this paragraph: "Beyond R-MB905 (when Tensorlake cannot settle the status, Farhelm dials anyway):
    the choice is a consumed exhaustive provider-kind method, `ProviderKind::when_status_unanswered` (`DialAnyway` for
    Tensorlake, `RetryLater` for Podman). An environment without recorded install locations is never dialed (for a
    sandbox, R-W601X). A sandbox may still be asked for its status then (R-W601X), but a container is neither checked
    nor started."
- **R-K6QAM** (`environment/CONTRACT.md`). (A).
  - Current, the words that change: "carries the deletion remedy."
  - Approved detail: "Changing and the unknown state each carry a reason. Suspending means the provider reports a
    suspension in progress. Suspended carries any resume failure. Tensorlake's Suspended and resume-failed both read as
    Suspended, while Suspending stays Suspending. Missing includes a terminated sandbox and carries the deletion remedy.
    A Tensorlake “not found” under a key not known to reach the sandbox is not Missing but an unanswered lookup
    (R-98BXK)."
- **R-7KD19** (`tensorlake/INTERNALS.md`). (A).
  - Current, the words that change: "A terminated or missing sandbox fails it"
  - Approved detail, this paragraph: "A starting, snapshotting or unknown status fails the attempt so the ladder
    retries. A terminated sandbox, or one missing under a key known to reach it, fails it with the advice to delete the
    host."
- **R-BPR6W** (`CONTRACT/tensorlake-hosts.md`). (A). Named by the outcome.
  - Current, the words that change: "A sandbox Tensorlake no longer has makes the host unreachable with the advice to
    delete it."
  - Approved summary: "A sandbox that Tensorlake no longer has, asked with a key known to reach it, makes the host
    unreachable with the advice to delete it. Under any other key its status stays unknown (R-MB905), and a failed
    connection advises saving the key it was created with or deleting the host."
- **R-W601X** (`tensorlake/INTERNALS.md`). (A).
  - Current, the words that change: "A saved sandbox that is gone keeps the advice to delete the host."
  - Approved detail: "Beyond R-DMMTA (Farhelm never connects to a supervisor whose copied state it refused): an initial
    failure keeps the explicit hold too, unless setup failed because the sandbox was suspended or suspending. Then the
    hold is released so that status checks can follow the sandbox. A Suspend or Resume by the user also ends it. A host
    without both coordinates is checked only if it has a saved sandbox ID or an outstanding create, and is never dialed,
    whatever the answer (this wins over R-7KD19 and R-Z8CBT). Suspending and suspended show as on any sandbox. A saved
    sandbox that is gone, asked with a key known to reach it, keeps the advice to delete the host. “Not found” under any
    other key says to save the key it was created with or delete the host. Every other answer, or none, says to run
    setup again."
- **R-RHMWC** (`CONTRACT/tensorlake-hosts.md`). (A), (C). The words on a failed deletion are not this plan's:
  `sandbox-setup-recovers` added them after the approval, and they stay.
  - Current, the words that change: "keeps the host listed until it settles, and absence settles after 15 minutes.";
    "until that request settles."; "after the create request."
  - Approved summary: "Failed or interrupted sandbox setup keeps host and sandbox listed. Until setup has recorded where
    Farhelm is installed, Hosts offers no Update and offers the setup rerun instead, also after the app restarts, unless
    work on the host is under way or Hosts shows the sandbox as suspended, changing state, being deleted or with a
    failed deletion; an unknown create outcome keeps the host listed until it settles or the user forgets it (R-ZSN74),
    and absence settles after 15 minutes, only under the key that sent the create."
  - Approved detail: "Rerunning continues against the same sandbox. Neither the rerun nor Update is offered while a
    setup or other work on the host is under way, in the states where R-C4QBW, R-Y79SG and R-WP8W5 withhold them, or
    after a failed deletion. A setup that fails after the install locations are recorded offers its rerun beside Update
    until a later setup or Update replaces that run or the app restarts. Update also finishes the installation
    (R-12MHR). When a create's outcome is unknown and the sandbox is not yet visible, setup and Delete sandbox keep the
    host listed until that request settles or, once 15 minutes have passed, the user forgets the host (R-ZSN74). A later
    retry finds and cleans up a sandbox that appeared after the failed reply. Absence settles only 15 minutes after the
    create request and only under the key that sent it."
- **R-XTYXT** (`CONTRACT/environments-sandbox-sessions.md`). (C). Answer on when Forget is offered.
  - Current, the words that change: "are forgotten; a failure"; "bounded-reply rules (R-AJ1SR)."
  - Approved summary: "Sandbox and snapshot cleanup finish before the host and its session entries are forgotten, unless
    the user chooses to forget a sandbox no saved key can confirm (R-ZSN74); a failure within 20 s shows a reason and
    allows retry."
  - Approved detail: "A later failure is covered by the bounded-reply rules (R-AJ1SR). Only **Delete sandbox** in Hosts
    offers to forget a sandbox (R-ZSN74). When a session's Delete, a bulk Delete or **Retry** ends because no saved key
    can confirm the deletion, the sandbox stays listed and the reason names **Delete sandbox** in Hosts."
- **R-9953G** (`CONTRACT/environments-sandbox-sessions.md`). (C). Answer on when Forget is offered.
  - Current, the words that change: "always destroys the whole sandbox"; "whether or not its Farhelm answers."
  - Approved summary: "Delete sandbox in Hosts always acts on the whole sandbox after its own confirmation, whether or
    not its Farhelm answers; it destroys the sandbox or, when no saved key can confirm that, may forget it after a
    second question (R-ZSN74)."
- **R-4PAGG** (`CONTRACT/keyboard-focus.md`). (B), (C). They only make the questions safer. The heading may name the new
  questions too.
  - Current, the words that change: "or a saved credential, or replace the active configuration through an import,
    start"; "on Cancel too (R-RW2E7)."
  - Approved summary: "Prompts that warn of an unexpected risk, and confirmations that irreversibly delete a disposable
    sandbox or container host or a saved credential, replace the active configuration through an import, or forget what
    no saved Tensorlake key can confirm (R-ZSN74, R-G6YCY), start on Cancel."
  - Approved detail: "An example is a warning before a YOLO launch on a host set to ask for confirmation. A confirmation
    that irreversibly deletes a disposable sandbox or container host also starts on Cancel, and so does the
    configuration import question, whose answer irreversibly replaces this Farhelm's active configuration (R-D49ES).
    Deleting a saved credential starts on Cancel too (R-RW2E7). The question before a Tensorlake key is saved is a
    warning of an unexpected risk (R-QAZZH)."
- **R-YNKQ8** (`CONTRACT/keyboard-focus.md`). (B), (C).
  - Current, the words that change: "or replacing the configuration through an import (R-4PAGG)"
  - Approved summary: "The confirmations for session Stop, Delete, Replace and Restart, tab close, ordinary host removal
    and permanent trash deletion start on the confirming button, or on Cancel when it is disabled; host setup,
    uninstalling Farhelm from a host and creating a sandbox in Add host start on Cancel (R-DJG9G), as does deleting a
    disposable sandbox or container host or a saved credential, replacing the configuration through an import, or
    forgetting what no saved Tensorlake key can confirm (R-4PAGG)."
- **R-NR1D5** (`CONTRACT/settings-and-preferences.md`). (B).
  - Current, the words that change: "waits for an outstanding save, Test,"; "first waits for a save, Test,"
  - Approved summary: "Closing Settings first waits for an outstanding save (the check before a Tensorlake key's save
    included), Test, Clear or Delete, or a configuration export or import inspection; a refusal keeps it open, and any
    input meanwhile cancels the close (exceptions in detail)."
  - Approved detail: "Closing, from Escape or either Close control, first waits for a save (the check before a
    Tensorlake key's save included), Test, Clear or Delete still out, a switch's save included, and for a configuration
    export or the helm's inspection of a file to import (R-5YFKT). Recipe builds and deletes, leftover cleanup and
    Create SSH key carry on by themselves and do not hold it. A refusal among the awaited operations keeps Settings open
    on its page, and any input in the meantime cancels that close."
- **R-56SP9** (`CONTRACT/settings-and-preferences.md`). (B).
  - Current, the words that change: "If a dialog or menu opened from Settings, or an inline"; "An open inline Delete
    confirmation or pending leftover Delete"; "finishes so the confirmation is not dismissed unanswered"
  - Approved summary: "If a dialog or menu opened from Settings, an unanswered Tensorlake key question, or an inline
    Delete confirmation or pending Delete in the Tensorlake or Containers leftover lists, is active when closing saves
    finish, Settings stays open (a form's own footer Delete confirmation is not one: R-T2QB1)."
  - Approved detail: "An unanswered Tensorlake key question, an open inline Delete confirmation or a pending leftover
    Delete in the Tensorlake or Containers leftover lists keeps Settings open when a closing save finishes so that no
    question is dismissed unanswered and any in-dialog failure stays visible; ordinary Escape or Close still does not
    wait for leftover cleanup (R-NR1D5). The user closes Settings again after finishing with the newer action."
- **R-GYPW2** (`crates/gui/farhelm-gui/src/prompt/CONTRACT.md`). (C). It weakens no guard. If PR 10 of
  `containers-leave-nothing-behind` is already on `main`, write "a refused sandbox removal that offers to forget the
  entry (R-ZSN74)" instead of "a refused host removal that offers to forget the entry" in both parts, because that PR's
  own offer works inside the open question. Otherwise the approved text stands, and that plan narrows it.
  - Current, the words that change: "may close it instead (R-D49ES)."; "on its page (R-D49ES, R-5YFKT)."
  - Approved summary: "An answer that can fail keeps its question open and all answers frozen until it reports (except
    R-PT006). Success closes the question. Failure shows the reason in the question, re-arms Cancel at once and the
    other answers once the reason is on screen (R-45WFZ), except that an answer leaving it unknown whether its action
    took effect may close it instead (R-D49ES), and a refused host removal that offers to forget the entry is replaced
    by that question (R-TRBNN)."
  - Approved detail: "An answer whose action can fail keeps its question open, every answer frozen, until the action
    reports how it went: success closes the question as any answer does, and failure shows the reason inside it, arms
    Cancel again at once, and arms the other answers once the reason is on screen (R-45WFZ) (the product's YOLO question
    "stays up with the reason" when stopping to ask fails). A feature whose failed action may already have taken effect
    may settle the attempt as closing, so its answer cannot act a second time on what the first left: the configuration
    import question closes on an answer that leaves it unknown whether the import committed, and Settings reports that
    on its page (R-D49ES, R-5YFKT). A refused host removal that offers to forget the entry is replaced by that question
    (R-TRBNN)."
- **R-HMJBJ** (`environment/CONTRACT.md`). Destructive consent. (A), (C). Answer on when Forget is offered.
  `containers-leave-nothing-behind` adds its own sentence after the same summary; both hold in either order.
  - Current, the words that change: "a missing resource counts as destroyed."
  - Approved summary: "Destruction returns provider-confirmed cleanup evidence before the store forgets a resource row;
    a missing resource counts as destroyed, for Tensorlake only when a key known to reach it says so. Forgetting a
    sandbox that no saved key can confirm (R-ZSN74) is not destruction and claims no such evidence."
- **R-SQ5AE** (`store/INTERNALS.md`). (C). Answer on when Forget is offered. `containers-leave-nothing-behind` adds an
  "or" clause of its own to this summary; the one that lands second keeps both.
  - Current, the words that change: "proof for that row, and refuses"; "proof for that host. Teardown"
  - Approved summary: "The store forgets a Tensorlake or Podman environment host row only when handed an
    `environment::Destroyed` proof for that row or the user's choice to forget a Tensorlake sandbox that no saved key
    can confirm (R-ZSN74), and refuses to retarget such a row."
  - Approved detail: "`remove_host_row` refuses a Tensorlake or Podman environment row without an
    `environment::Destroyed` proof for that host or the user's choice to forget a Tensorlake sandbox that no saved key
    can confirm (R-ZSN74). That choice is a separate value and is never turned into a proof. Teardown constructs the
    proof, as does registration rollback before a create request. A retarget of such a row is refused at the store as
    well (`DestinationManaged`); no proof permits one, since an environment's destination cannot be corrected."
- **R-25N6W** (`environment/INTERNALS.md`). (C). Answer on an unfinished build of another account.
  - Current, the words that change: "a snapshot, builder, retired snapshot or build start"; "forget a billed resource."
  - Approved summary: "The store refuses to delete a recipe row while `state_json` records a snapshot, builder, retired
    snapshot, set-aside machine or build start; the Delete route cleans those up first."
  - Approved detail: "Why: no path may forget a billed resource unless the user chose to after a warning (R-G6YCY). That
    choice drops the record first, and this check still applies."
- **R-YY269** (`tensorlake/CONTRACT.md`). (A), for the lookup by name.
  - Current, the words that change: "only 15 minutes after it was sent; until then recipe delete is refused with "try
    again in a few minutes"."
  - Approved summary: "A name lookup that finds nothing settles a pending builder create only 15 minutes after it was
    sent and only under the key that sent it. Until 15 minutes have passed, recipe delete is refused with "try again in
    a few minutes"; after that, a create whose key is another one or unknown needs the user's consent to forget
    (R-G6YCY)."
- **R-301NF** (`tensorlake/INTERNALS.md`). (A), for the lookup by name.
  - Current, the words that change: "shared 15-minute window."
  - Approved detail: "Only its own pending-create marker permits name recovery, observed IDs are saved before further
    work, the create and durable writes are not cancelled, and absence settles only after the shared 15-minute window
    and under the key that sent the create."
- **R-689P5** (`tensorlake/INTERNALS.md`). (A), for the lookup by name.
  - Current, the words that change: "15-minute settle window, and before that both refuse."; "(absence settles after 15
    minutes)"; "until it passes setup"
  - Approved summary: "After an ambiguous failure or restart, setup and deletion reconcile by name; a 404 settles
    absence only after the 15-minute settle window and under the key that sent the create, and otherwise both refuse."
  - Approved detail: "Beyond R-RHMWC (absence settles after 15 minutes, only under the key that sent the create): the
    window is the snapshot builder's shared create settle window, and until it passes under that key setup and deletion
    both refuse without replacing the outstanding request or forgetting its ownership row."
- **R-TBEXT** (`tensorlake/INTERNALS.md`). (C). Answer on when Forget is offered.
  - Current, the words that change: "then forgets the row."
  - Approved summary: "Recipe deletion cancels and awaits both build and preparation, without holding their source
    mutex, cleans both resource roles, then forgets the row; what no saved key can confirm needs the user's consent to
    forget (R-G6YCY)."
- **R-3C4T1** (`tensorlake/INTERNALS.md`). (C). Answer on when Forget is offered.
  - Current, the words that change: "only then deletes the row."
  - Approved summary: "Deleting a recipe marks it deleting, cancels and awaits its build, reconciles, deletes current
    and retired snapshots, and only then deletes the row; what no saved key can confirm needs the user's consent to
    forget (R-G6YCY)."
- **R-1XNN0** (`tensorlake/INTERNALS.md`). (C).
  - Current, the words that change: "blocks row deletion."
  - Approved summary: "An ambiguous builder create answer leaves the outcome open: the builder is adopted by name if
    found, else the pending record stays and blocks row deletion until it settles or the user forgets it with the recipe
    (R-G6YCY)."
- **R-1R701** (`tensorlake/INTERNALS.md`). (C).
  - Current, the words that change: "rows are forgotten; a failure"; "session entries are forgotten): the"
  - Approved summary: "Bounded sandbox termination and snapshot cleanup finish before the actor and host-owned rows are
    forgotten, unless the user chooses to forget the sandbox (R-ZSN74); a failure keeps the resource and reason."
  - Approved detail: "Beyond R-XTYXT (sandbox and snapshot cleanup finish before the host and its session entries are
    forgotten, unless the user chooses to forget the sandbox): the cleanup is the existing bounded termination and
    snapshot cleanup, and the actor is forgotten with the rows."
- **R-PEHDG** (`tensorlake/INTERNALS.md`). (A). Named by the outcome.
  - Current, the words that change: "(a missing one counts as deleted)"; "Every step accepts that its work was already
    done, so removing again after a failure finishes the job."
  - Approved detail: "Beyond R-ZSN74 (removal terminates the sandbox and deletes every snapshot taken from it, except
    any that a recipe uses as its base, forgetting the entry only after both succeed): removal polls until Tensorlake
    reports the sandbox terminated, at most 30 seconds, so a snapshot a suspend was still writing exists before the
    sweep. It then lists the namespace's snapshots and deletes those whose `sandbox_id` is the sandbox's (a missing one
    counts as deleted, since the key is known to reach the sandbox) and that no stored recipe names as its base. If the
    recipes cannot be read, no snapshot is deleted and the removal fails, although the sandbox is already terminated;
    the entry stays listed, and removing it again finishes the job. Under a key known to reach the sandbox, every step
    accepts that its work was already done, so removing again after a failure finishes the job. Under any other key, a
    missing sandbox is not confirmed gone (R-ZSN74)."
- **R-2665F** (`tensorlake/INTERNALS.md`). (A), (C). Named by the outcome.
  - Current, the words that change: "confirms deletion or 404."
  - Approved summary: "A new snapshot ID is written in the same write that retires the old one; a builder ID or retired
    snapshot is dropped only after Tensorlake confirms deletion, or answers 404 under a key known to reach it, or the
    user chooses to forget it with the recipe."
- **R-ATE0W** (`tensorlake/INTERNALS.md`). "Remember which key each sandbox, unfinished build and snapshot belongs to."
  The text may also name the column and its schema step.
  - Current, the words that change: "The column holds unix seconds."
  - Approved detail: "The column holds unix seconds. The same write records the fingerprint of the key that sends the
    create, in a nullable `hosts` column. The write that saves the sandbox ID sets it too. NULL means that the key is
    unknown, so “not found” settles nothing."
- **R-MRC22** (`tensorlake/INTERNALS.md`). The same sentence. Answer on an unfinished build of another account.
  - Current, the words that change: "before any billed work."
  - Approved detail: "`build_started_at` is written before any billed work. For each recorded sandbox and snapshot it
    also records the fingerprint of a key known to reach it, and for each pending create that of the key that sent it,
    for as long as the entry is recorded. None means that the key is unknown. Machines and pending creates that were set
    aside are part of the record, and count as awaiting cleanup."

#### PR 8, routine edits

- **R-MBG7X** (`CONTRACT/settings-and-preferences.md`). Settled by (B).
  - Current: "A saving close sends saves one at a time; the first failure, a credential replacement that missed hosts
    while closing, or two different unsaved Tensorlake keys keep Settings open (details)."
  - Proposed: "A saving close sends saves one at a time; the first failure, a credential replacement that missed hosts
    while closing, two different unsaved Tensorlake keys, or a Tensorlake key whose save has to ask first (R-QAZZH) keep
    Settings open (details)." The detail adds: "A Tensorlake key whose save has to ask first keeps Settings open on its
    page with that question. The close does not resume by itself. If that question is already open when the user chooses
    **Save** on closing, Settings stays open on it. **Discard** drops the typed key and the question with it."
- **R-818J3** (`CONTRACT/settings-and-preferences.md`). Follows from the question. In the summary, after "a leftover
  list's Delete question or Delete," insert "an unanswered Tensorlake key question,". The detail's sentence that starts
  "An inline Delete question open in" becomes: "An unanswered Tensorlake key question, an inline Delete question open in
  the Containers or Tensorlake leftover list, or a Delete it started that is still out, refuses them too, since the
  import drops those pages and would dismiss the question unanswered (R-2805S, R-56SP9)."
- **R-TRBNN** (`crates/gui/farhelm-gui/src/prompt/CONTRACT.md`). Follows from the question that offers to forget.
  - Current: "The host remove confirmation stays up through its request and shows the helm's refusal."
  - Proposed: "The host remove confirmation stays up through its request and shows the helm's refusal; a refusal that
    offers to forget the entry (R-ZSN74) replaces it with that question, unless the user has moved on." The detail adds:
    "If the user has moved on, the first question stays with the reason, and pressing its answer again asks."
- **R-FCTN5** (`crates/gui/farhelm-gui/src/settings/INTERNALS.md`). Follows from the question at Save.
  - Current start: "A refusal met while waiting to close, or a credential replacement that missed hosts, keeps Settings
    open on that page, scrolled to that refusal or to the missed-host lines"
  - Proposed start: "A refusal met while waiting to close, a Tensorlake key question, or a credential replacement that
    missed hosts, keeps Settings open on that page, scrolled to that refusal, that question or the missed-host lines"
- **R-6Z0H7** (`crates/gui/farhelm-gui/src/settings/tensorlake/INTERNALS.md`). Follows from the check.
  - Current: "…the forms share only acknowledged metadata, discovery revisions and request serialization, never drafts
    or outcomes."
  - Proposed: "…the forms share only acknowledged metadata, discovery revisions, request serialization and whether a key
    check or its question is open, never drafts or outcomes." The detail's list follows.
- **R-PXP5W** detail (`tensorlake/INTERNALS.md`). Follows from the approved R-MRC22.
  - Current: "The ownership records in `RecipeState` are the preparer ID, pending-create time, start and failure."
  - Proposed: "The ownership records in `RecipeState` are the preparer ID, pending-create time, start and failure,
    together with the key fingerprints and set-aside entries of R-MRC22."
- **R-E34X2** detail (`tensorlake/CONTRACT.md`). Follows from the check. Adds after the Test sentence: "The check before
  a key save stops at the same bound and names what it could not check with the rest."
- **R-S8BCN** detail (`environment/CONTRACT.md`). Settled by (C). The list of the route's other 409s, "a capture to
  confirm, cleanup that failed, …", gains "a Tensorlake deletion that no saved key can confirm" after its first item.

#### PR 8, new rules

They have no current text, go into `tensorlake/CONTRACT.md`, and were approved the same day, word for word:

- **What is remembered about a key.** Credentials; settled by the Decision, "remember which key each sandbox belongs
  to". "For each recorded Tensorlake sandbox, build and snapshot the helm keeps a one-way fingerprint of a key known to
  reach it, or of the key that sent a creation not yet confirmed, never the key. An entry from before this was recorded
  has none until a key reaches it. The fingerprint stays after that key is replaced or cleared, until the entry goes,
  and appears in no reply, log or configuration export."
- **The check before a key save.** Credentials; settled by (B). "The check takes a typed key and answers, within the
  host reply bound, with the recorded sandboxes, builds and snapshots that this key was not confirmed to reach. It saves
  and returns no key. It records which entries the saved key reaches, and nothing about the typed key." Detail: "It
  accepts and refuses keys as a save does. With nothing recorded, or the saved key typed again, it makes no call. The
  app asks; the helm does not require the check, since a key saved without it loses no record."
- **The offer to forget.** Destructive consent; settled by (C). "A host or recipe Delete that ends within the host reply
  bound because no saved key can confirm it answers 409 with a helm-only marker header, and only a repeated request that
  carries the user's consent forgets the entry, after trying the deletion again, which the question says. A recipe's
  consent carries the list that was shown and covers nothing else." Detail: "One that ends later keeps the entry, and
  deleting again asks. A host entry that records no sandbox and no pending create never gets the offer, and a pending
  create only once its 15 minutes are over."

**Manifests**, PR 8: add `crates/gui/farhelm-gui/src/settings/credentials` to `depends` in
`crates/gui/farhelm-gui/src/settings/tensorlake/CONTRACT.md` (`spec-for check` already warns about it), and
`crates/gui/farhelm-gui/src/settings/tensorlake` to `depends` in
`crates/gui/farhelm-gui/src/settings/credentials/CONTRACT.md`, whose page has the second key form. Add
`crates/farhelm-helm/src/tensorlake` to `wire_depends` in `crates/farhelm-proto/src/gui_api/CONTRACT.md`, because the
new marker and types follow that module's rules. Add R-MSEN9 to `implements_rules` in `tensorlake/CONTRACT.md`,
`crates/farhelm-helm/src/manager/CONTRACT.md` and `crates/gui/farhelm-gui/src/settings/recipes/CONTRACT.md`, and R-K8ZS0
in `tensorlake/CONTRACT.md`.

### Concerns

- R-3BX7G (supervisor wire): no. Nothing between helm and supervisor changes. The app and its helm get one more marker,
  a route for the key check and a parameter on two deletions.
- R-6D400 (terminal and agent hosts): no. That code is not touched.
- R-RDJKN (release site and feedback): no.
- R-ZM4W8 (persisted state): yes, PR 8. One nullable host column in a new schema step, and defaulted fields in the
  recipe state. Old rows read as "key unknown", which is the safe side. Other plans in flight add schema steps too, so
  take the next free number.
- R-QMPWJ (running and older sessions): no. Sessions in existing sandboxes keep running; only what Farhelm concludes
  from a "not found" changes.
- R-C5698 (installer, updater, release layout): no.
- What an older or newer component sees: yes, slightly. An older helm refuses the newer database, as after any schema
  step. The fixtures of the app's channel need the new marker.
- What survives a restart, and what a running session needs after an update: yes. The fingerprints and pending creates
  survive. A sealed deletion is still retried once, and never forgets.
- Installer or updater layout, Mac bundle, release site: no.
- Commands agents are taught, or what an agent sees: no new command. The reason in a failed setup or resume reads
  differently.
- Outbound connection, credential flow, trust decision or destructive action: yes, PR 8. The check sends a key the user
  is about to save to the existing Tensorlake address, and nowhere else. Fingerprints of replaced keys stay in the
  helm's database. Forgetting an entry is a new destructive choice, always behind its own question.
- Branches per agent or provider outside the named places: no. The logic stays in the Tensorlake provider, the evidence
  type and the provider wording module (R-48XTJ, R-0GR9Q).

## Release note

No release note needed.

## Decisions

### 2026-12-25: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-25 (claim 1cc9dd).
>
> ### In short
>
> The code is finished: eight draft pull requests, with passing tests and every other review done. One required step is
> left, the review of the new wording in the app. It has to run on Gemini 4 Neon through Antigravity, and Antigravity is
> signed out on the machine this plan ran on. The repository's rules allow no other model for it.
>
> ### What the plan is about
>
> Farhelm keeps one Tensorlake API key. After you saved a key of another Tensorlake project, Farhelm took every "not
> found" as proof that a sandbox or snapshot was deleted, and forgot things that went on running and costing money. You
> decided on 2026-12-24 that Farhelm remembers which key each of them belongs to, asks before it saves a key that can't
> see some of them, and lets you forget an entry only after a warning. The plan also fixes eleven smaller Tensorlake
> findings, mostly failed status checks that ended a build or a start, and advice that could not work.
>
> ### The question
>
> How should the wording get its review? The options:
>
> 1. **The landing monitor runs the review on its own machine and puts the findings in the answer** (recommended). It
>    did this for earlier plans, because it was signed in there. The range is
>    `210fc814d477210c052ba1003e98b5be85911ef2..12d35b05aff9c3129ea9d2bc84578b80e85f5669`. If the monitor is still
>    signed in, nobody has to do anything; if it isn't, option 2 is the fallback. The review itself is not waived. The
>    cost is that the plan goes back to the queue once more, and an executor picks it up to finish it. If you choose
>    this, please also say that applying the accepted findings needs no second wording review. Otherwise the plan can
>    stop here again for the same reason.
> 2. **Sign in to Antigravity on the machine that ran this plan (claim 1cc9dd), and send the plan back to the queue.**
>    Start `agy` there without arguments and follow the sign-in. Any executor can pick the plan up again, so each
>    machine that runs one needs it. Later plans that change app text then won't stop there for this reason.
> 3. **Judge the wording yourself, from the list below, and waive the review for this plan.** The risk is text that
>    stays clumsy in questions about money. The list leaves out a few rare failure messages, which this option would
>    accept unreviewed; they are in the diff of #6356. Name any change you want in your answer.
>
> ### The new wording
>
> Words in braces are filled in by Farhelm. A {reason} is, for example, "The saved Tensorlake API key can't see sandbox
> {name}" or "No Tensorlake API key is saved".
>
> Saving a key that isn't confirmed to see everything (Settings → Tensorlake, and the same key in Settings →
> Credentials):
>
> - While it checks: "Checking which of Farhelm's sandboxes this key can see…"
> - The question: "Farhelm couldn't confirm that this key can see: {list}. If you save it, Farhelm keeps listing them,
>   but may not be able to manage or delete them. They may keep costing money."
> - A build sandbox makes a recipe's snapshot, and a preparation sandbox readies that snapshot for quick launches. An
>   entry in the list reads "sandbox {name}", "build sandbox {name} ({id}) of recipe {recipe}", "preparation sandbox
>   {name} (may not have been created) of recipe {recipe}" or "snapshot {id} of recipe {recipe}".
> - The answer is "Save anyway", with the help "Save this key, even though Farhelm may lose control of what is listed".
>   The help on Cancel is "Go back to the typed key without saving it".
> - On the other one of the two pages meanwhile: "Waiting for the new key in Settings → Credentials. Finish saving it
>   there, or cancel." If the key was typed in Settings → Credentials, the Tensorlake page shows this. In the opposite
>   case the Credentials page shows the same sentence with "Settings → Tensorlake".
>
> Deleting a sandbox host that no saved key can confirm:
>
> - "Forget {sandbox}? {reason}. Farhelm can't confirm that this sandbox and its snapshots were deleted. If you save a
>   key that can see it, Farhelm can delete it. Forget first tries the deletion once more with the key saved by then. If
>   that can't be confirmed, Farhelm forgets the sandbox and its sessions, and they may still exist and cost money.
>   Check your Tensorlake account."
> - The answer is "Forget sandbox", with the help "Try the deletion once more, then remove the host from Farhelm even if
>   it can't be confirmed". The help on Cancel is "Keep this host in Farhelm".
>
> Deleting a recipe in the same case:
>
> - "Delete recipe {recipe} anyway? {reason}. Farhelm can't confirm that these were deleted: {list}. If you save a key
>   that can see them, Farhelm can delete them. Delete anyway first tries the deletion once more with the key saved by
>   then. What can't be confirmed then is forgotten with the recipe, and may still exist and cost money. Check your
>   Tensorlake account."
> - The answer is "Delete anyway", with the help "Try the deletion once more, then delete the recipe even if it can't be
>   confirmed".
> - If you had already left the recipe's page: "Recipe {recipe} was not deleted. {reason}. Farhelm can't confirm that
>   these were deleted: {list}. To try again, use Edit, then Delete."
>
> Failure messages for sandbox hosts:
>
> - The key can't see the sandbox: "{reason}. Save a key that can see it in Settings → Tensorlake, then use Delete
>   sandbox in Hosts to delete the sandbox or forget it". During setup the second sentence is instead "Save the key it
>   was created with in Settings → Tensorlake, or delete this host". As the host's status it reads "{reason}, so Farhelm
>   can't tell whether it still exists. Save the key it was created with in Settings → Tensorlake, or delete this host".
> - The sandbox is really gone: "Tensorlake no longer has sandbox {name} (it was terminated or deleted outside Farhelm).
>   Delete this host to remove it from the list."
> - Resume too early: "The sandbox is still suspending. Resume it once the suspension finishes."
> - The snapshot is too large for the host: "This host's disk is {n} GB and can't change, but the recipe's snapshot
>   needs {m} GB. Rebuild the recipe's snapshot with a disk of at most {n} GB and run setup again, or delete this host
>   and add it again with a recipe disk of at least {m} GB"
> - A start whose result isn't known yet: "A sandbox Farhelm asked Tensorlake for may still be starting. Try setup or
>   Delete again in a few minutes"
> - A session's new sandbox was suspended while it started: "The sandbox was suspended during launch. Launch again. If
>   this host is still listed, delete it"
>
> A few rarer failure messages changed in the same style, mostly by replacing "run setup again" with "Delete this host
> and add a new one" where setup can't help. They are not listed here; a review under option 1 or 2 covers them too.
>
> ### Where the work stands
>
> - [#6351](https://github.com/scode/farhelm/pull/6351/changes): a snapshot build survives a failed status check.
> - [#6352](https://github.com/scode/farhelm/pull/6352/changes): a sandbox start, a Suspend and a Resume survive one
>   too.
> - [#6353](https://github.com/scode/farhelm/pull/6353/changes): Resume on a suspending sandbox is refused at once.
> - [#6354](https://github.com/scode/farhelm/pull/6354/changes): the log says which storage error broke a recipe's
>   rebuild or cleanup.
> - [#6355](https://github.com/scode/farhelm/pull/6355/changes): setup uses a snapshot that was finished meanwhile.
> - [#6356](https://github.com/scode/farhelm/pull/6356/changes): "run setup again" only where it helps.
> - [#6357](https://github.com/scode/farhelm/pull/6357/changes): snapshots written while a build machine shuts down are
>   deleted too.
> - [#6432](https://github.com/scode/farhelm/pull/6432/changes): Farhelm remembers which key reaches what, with the
>   questions above.
>
> After the review, the next executor applies its findings, updates the tests and rules that quote the wording, writes
> the report and delivers.

The maintainer's answer:

The landing monitor answered this block on the maintainer's behalf, under `plans/.agents/landing.md`, "Answering
blocks". If the maintainer later decides differently, that is a follow-up, not a reason to stop this plan.

**The answer is the first option. The wording review is done, so nobody has to sign in for this plan, and nothing is
waived.** The landing monitor's machine is signed in to Antigravity. The monitor ran the review there as
`.agents/user-facing-text-review.md` requires: on `gemini-4-neon` at `high` effort, over the whole stack as pushed
(`210fc814d477..12d35b05aff9`, #6351 to #6357, #6432). Its findings follow in full. Treat them like the findings of a
review you ran yourself: take what is right, keep the meaning, and say in the report which ones you took and who ran the
review.

- Don't run the review again, unless you change user-visible wording beyond these findings. If you have to and
  Antigravity is signed out where you are, block again and name the changed sentences.
- Applying these findings, with the changes below, needs no second wording review.
- The rule texts the maintainer approved word for word on 2026-12-24 stay exactly as they are. Where a finding would
  make a message say something else than such a rule, the rule wins.
- That matters for the twelfth finding. The approved rules say that Farhelm advises saving the key the sandbox was
  created with. The finding is right that another key of the same Tensorlake project works too. So say both, for
  example: "Save the key this sandbox was created with, or another key that can see it, in Settings → Tensorlake, or
  delete this host". Take the rest of the finding as it is.
- The first, sixth and eighth findings change questions about money. Keep in each that the sandboxes and snapshots may
  still exist and cost money, and name the same things the list names. Test the text with one entry and with several.
- The eleventh and sixteenth findings change messages that a session's Delete can show too, where there is no **Delete
  sandbox**. Where that is so, say "Delete sandbox in Hosts". Before you take any other control's name, check in the
  app's code that the control is there in the state in which the message shows.
- The thirteenth finding drops "If this host is still listed, delete it". Take it only if a test shows that a launch
  whose cleanup fails still tells the user that the sandbox is left and where to delete it.
- Several findings change how a cause and the next sentence are joined. Keep the whole chain of causes, and check the
  composed text in a test for each kind of refusal, so that none ends up with two periods or loses Tensorlake's words.
  Use one helper for the joining, and don't change what container hosts show, unless they share the sentence and it gets
  better there too.
- Where a rule, a test, a changelog draft or a reference picture quotes a sentence you change, change it too. The rules'
  meaning stays as it is.
- Then rerun the tests that quote the messages and deliver.

### Findings

1.

- **Location**: `crates/gui/farhelm-gui/src/environment_ui.rs:1260-1267` (`Settings -> Tensorlake` and
  `Settings -> Credentials` -> inline key-save confirmation)
- **Before**:
  `Farhelm couldn't confirm that this key can see: {entries}. If you save it, Farhelm keeps listing them, but may not be able to manage or delete them. They may keep costing money.`
- **After**:
  - 1 entry:
    `Farhelm couldn't confirm that this key can see {entry}. If you save this key, Farhelm keeps it on record, but may not be able to manage or delete it, and it may keep costing money.`
  - 2+ entries:
    `Farhelm couldn't confirm that this key can see: {entries}. If you save this key, Farhelm keeps them on record, but may not be able to manage or delete them. They may keep costing money.`
- **Why**: Broken plural agreement (`them`/`They`) when only one sandbox or snapshot is unconfirmed, ambiguous `"it"`
  (`this key` vs a single entry), and `"keeps listing them"` is inaccurate for recipe build/preparation sandboxes and
  retired snapshots, which Farhelm keeps on record rather than listing individually.

2.

- **Location**: `crates/gui/farhelm-gui/src/environment_ui.rs:1183-1185` (`Settings -> Tensorlake` and
  `Settings -> Credentials` -> key-save confirmation button tooltips)
- **Before**:
  - `Save anyway` tooltip: `Save this key, even though Farhelm may lose control of what is listed`
  - `Cancel` tooltip: `Go back to the typed key without saving it`
- **After**:
  - `Save anyway` tooltip: `Save this key even though Farhelm couldn't confirm it can see everything above`
  - `Cancel` tooltip: `Keep editing without saving this key`
- **Why**: `"what is listed"` is stiff/vague, and `"Go back to the typed key"` implies leaving a separate screen when
  the prompt is inline beneath the field (and keys are typically pasted).

3.

- **Location**: `crates/gui/farhelm-gui/src/environment_ui.rs:1187` (`Settings -> Tensorlake` and
  `Settings -> Credentials` -> key-check status line)
- **Before**: `Checking which of Farhelm's sandboxes this key can see…`
- **After**: `Checking which of Farhelm's sandboxes and snapshots this key can see…`
- **Why**: Accuracy — the check also verifies recipe snapshots (and can prompt solely about snapshots when no sandbox
  hosts exist).

4.

- **Location**: `crates/gui/farhelm-gui/src/environment_ui.rs:1189-1192` (`Settings -> Tensorlake` and
  `Settings -> Credentials` -> status line on the other key form while a check or question is open)
- **Before**:
  - `Waiting for the new key in Settings → Credentials. Finish saving it there, or cancel.`
  - `Waiting for the new key in Settings → Tensorlake. Finish saving it there, or cancel.`
- **After**:
  - While checking (`KeyCheckStep::Out`): `Checking a new key in Settings → Credentials…` /
    `Checking a new key in Settings → Tensorlake…`
  - While asking (`KeyCheckStep::Asking`):
    `A new key in Settings → Credentials is waiting for your answer. Choose Save anyway or Cancel there.` /
    `A new key in Settings → Tensorlake is waiting for your answer. Choose Save anyway or Cancel there.`
- **Why**: Control-in-state mismatch — while the 20-second check is running (`KeyCheckStep::Out`), the other form has no
  Cancel control yet; when the question is open, its buttons are `Save anyway` and `Cancel`.

5.

- **Location**: `crates/gui/farhelm-gui/src/environment_ui.rs:1326,1333` (`Settings -> Tensorlake`,
  `Settings -> Credentials`, `Settings -> Recipes` -> entry descriptions in `parts`)
- **Before**:
  - `{role} {name} ({id}) of recipe {recipe}` / `{role} {name} (may not have been created) of recipe {recipe}`
  - `snapshot {id} of recipe {recipe}`
- **After**:
  - `{role} {name} ({id}) for recipe {recipe}` / `{role} {name} (may not have been created) for recipe {recipe}`
  - `snapshot {id} for recipe {recipe}`
- **Why**: Natural phrasing — `"for recipe {recipe}"` reads more naturally than `"of recipe {recipe}"`.

6.

- **Location**: `crates/gui/farhelm-gui/src/environment_ui.rs:1196-1213` (`Hosts -> Delete sandbox -> Forget sandbox`
  dialog body)
- **Before**:
  `Forget {sandbox}? {reason}{gap}Farhelm can't confirm that this sandbox and its snapshots were deleted. If you save a key that can see it, Farhelm can delete it. Forget first tries the deletion once more with the key saved by then. If that can't be confirmed, Farhelm forgets the sandbox and its sessions, and they may still exist and cost money. Check your Tensorlake account.`
- **After**:
  `Forget {sandbox}? {reason}{gap}Farhelm can't confirm that this sandbox and its snapshots were deleted. If you save a key that can see it, Farhelm can delete it. Forget sandbox tries the deletion once more with the currently saved key. If that still can't be confirmed, Farhelm forgets this host and its sessions, and the sandbox and its snapshots may still exist and cost money. Check your Tensorlake account.`
- **Why**: Control name mismatch (`"Forget"` instead of the button's label `"Forget sandbox"`), wrong pronoun referent
  on the billing warning (`"forgets the sandbox and its sessions, and they may still exist and cost money"` points
  `"they"` at sessions instead of the sandbox and its snapshots), and stiff `"with the key saved by then"`.

7.

- **Location**: `crates/gui/farhelm-gui/src/environment_ui.rs:1175,1179-1180` (`Hosts -> Forget sandbox` and
  `Settings -> Recipes -> Delete anyway` button tooltips)
- **Before**:
  - `FORGET_HELP`: `Try the deletion once more, then remove the host from Farhelm even if it can't be confirmed`
  - `FORGET_RECIPE_HELP`: `Try the deletion once more, then delete the recipe even if it can't be confirmed`
- **After**:
  - `FORGET_HELP`:
    `Try deleting the sandbox once more, then remove this host from Farhelm even if deletion can't be confirmed`
  - `FORGET_RECIPE_HELP`: `Try the deletion once more, then delete the recipe even if deletion can't be confirmed`
- **Why**: Ambiguous `"it"` grammatically refers to `"the host"` / `"the recipe"` rather than `"the deletion"`.

8.

- **Location**: `crates/gui/farhelm-gui/src/environment_ui.rs:1217-1235` and
  `crates/farhelm-helm/src/tensorlake/build.rs:1772-1778`
  (`Settings -> Recipes -> Edit -> Delete -> Delete recipe {recipe} anyway?` inline footer prompt)
- **Before**:
  - `build.rs`: `The saved Tensorlake API key can't see {it|them}`
  - `environment_ui.rs`:
    `Delete recipe {recipe} anyway? {reason}{gap}Farhelm can't confirm that these were deleted: {entries}. If you save a key that can see them, Farhelm can delete them. Delete anyway first tries the deletion once more with the key saved by then. What can't be confirmed then is forgotten with the recipe, and may still exist and cost money. Check your Tensorlake account.`
- **After**:
  - `build.rs`: name the concrete kind instead of bare `"it"`/`"them"` (e.g., `this recipe's snapshot`,
    `this recipe's sandbox`, `this recipe's snapshots`, `this recipe's sandboxes`, or
    `this recipe's sandboxes and snapshots`).
  - `environment_ui.rs` (1 entry):
    `Delete recipe {recipe} anyway? {reason}{gap}Farhelm can't confirm that {entry} was deleted. If you save a key that can see it, Farhelm can delete it. Delete anyway tries the deletion once more with the currently saved key. If it still can't be confirmed, Farhelm forgets it with the recipe, and it may still exist and cost money. Check your Tensorlake account.`
  - `environment_ui.rs` (2+ entries):
    `Delete recipe {recipe} anyway? {reason}{gap}Farhelm can't confirm that these were deleted: {entries}. If you save a key that can see them, Farhelm can delete them. Delete anyway tries the deletion once more with the currently saved key. Anything that still can't be confirmed is forgotten with the recipe, and may still exist and cost money. Check your Tensorlake account.`
- **Why**: `{reason}` uses a dangling `"it"`/`"them"` before any sandbox or snapshot is named (so `"can't see it"` reads
  as referring to the recipe itself), clashes in number with `"these were deleted: ... see them"` when there is 1 entry,
  and uses stiff/passive phrasing (`"with the key saved by then"`, `"What can't be confirmed then is forgotten"`).

9.

- **Location**: `crates/gui/farhelm-gui/src/environment_ui.rs:1239-1256` and
  `crates/gui/farhelm-gui/src/settings/recipes/editor/leaving.rs:407-410` (`Settings -> Recipes` row error and open
  recipe editor error)
- **Before**:
  `Recipe {recipe} was not deleted. {reason}Farhelm can't confirm that {entries}. To try again, use Edit, then Delete.`
  (with `{entries}` = `everything it has at Tensorlake was deleted` or `these were deleted: {named}`)
- **After**:
  - On the recipe row (`leaving.rs:434`):
    `Recipe {recipe} was not deleted. {reason}Farhelm can't confirm that {entry was deleted | these were deleted: ... | all of its Tensorlake sandboxes and snapshots were deleted}. To try again, use Edit, then Delete.`
  - Inside the open recipe editor (`leaving.rs:409`):
    `Recipe {recipe} was not deleted. Farhelm can't confirm that all of its Tensorlake sandboxes and snapshots were deleted. Try Delete again.`
- **Why**: Control-in-state mismatch — when shown inside the open recipe editor (`leaving.rs:409`), there is no `Edit`
  button, only `Delete`; also broken plural `"these were deleted"` for a single entry and stiff
  `"everything it has at Tensorlake"`.

10.

- **Location**: `crates/farhelm-helm/src/environment/recipes.rs:60-63` (`Settings -> Recipes` multi-provider recipe
  cleanup failure)
- **Before**: `{reason}, so Farhelm couldn't confirm that everything of this recipe at Tensorlake was deleted`
- **After**:
  `{reason}{gap}Farhelm couldn't confirm that all of this recipe's Tensorlake sandboxes and snapshots were deleted`
  (using sentence-gap punctuation so a trailing period in `{reason}` does not produce `.,` or `..`)
- **Why**: Composed-string punctuation bug (`., so` when Tensorlake's auth error text ends with a period), inherits the
  dangling `"it"`/`"them"` from `build.rs:1773`, and stiff phrasing (`"everything of this recipe at Tensorlake"`).

11.

- **Location**: `crates/farhelm-helm/src/tensorlake/hosts.rs:98-101` (`DeletionUnconfirmed` — session Delete, bulk
  Delete, or Retry failure when no saved key can confirm deleting a sandbox)
- **Before**:
  `{reason}. Save a key that can see it in Settings → Tensorlake, then use Delete sandbox in Hosts to delete the sandbox or forget it`
- **After**:
  `{reason}{gap}To delete this sandbox, save a key that can see it in Settings → Tensorlake and try again. To forget it without confirming deletion, use Delete sandbox in Hosts.`
- **Why**: Dangling `"it"` when `{reason}` is `NoKey` or `Rejected` (neither names the sandbox), doubled period (`..`)
  when `Rejected` carries a server message ending in `.`, and misleadingly instructs a user who only wants to forget the
  sandbox (and no longer has the old key) to save a key that can see it first (`spec: R-XTYXT` requires naming
  `Delete sandbox` in `Hosts`, which the replacement preserves).

12.

- **Location**: `crates/farhelm-helm/src/tensorlake/hosts.rs:212-216,263-273,304-315` (`FailedWithNextStep`,
  `SAVE_ITS_KEY`, `unsettled_setup`, `out_of_sight` — `Hosts` unreachable details and setup failures)
- **Before**:
  - `FailedWithNextStep`: `{what}. {next}`
  - `SAVE_ITS_KEY`: `Save the key it was created with in Settings → Tensorlake, or delete this host`
- **After**:
  - `FailedWithNextStep`: join `{what}` and `{next}` with sentence-gap punctuation (omitting `.` when `{what}` already
    ends with `.`, `!`, or `?`).
  - `SAVE_ITS_KEY`: `Save a key that can see this sandbox in Settings → Tensorlake, or delete this host`
- **Why**: Doubled periods (`..`) whenever server text in `{what}` ends with `.` (`Unconfirmed::Rejected`,
  `SandboxStatus::Terminated`, `polls.failure_note()`), inaccurate claim that only `"the key it was created with"` works
  (any key for the same Tensorlake project works), and dangling `"it"` when `unsettled_setup` fires on `Rejected`
  (`spec: R-BPR6W` says `"advises saving the key it was created with or deleting the host"`).

13.

- **Location**: `crates/farhelm-helm/src/tensorlake/hosts.rs:281-293` (`during_launch` — session launcher failure for a
  new Tensorlake sandbox session)
- **Before**: `{what}. Launch again. If this host is still listed, delete it` (with `Suspending`:
  `The sandbox was suspending during launch`)
- **After**: `{what}{gap}Launch again` (with `Suspending`: `The sandbox started suspending during launch`, and
  sentence-gap punctuation so `{what}` ending in `.` never doubles the period)
- **Why**: Surface accuracy and doubled periods — `finish_session_launch` (`tensorlake_add.rs:1422-1428`) is the only
  production caller and already runs cleanup before showing this error, so when cleanup succeeds no host is listed (and
  `"this host"` refers to nothing in the session launcher), and when cleanup fails `finish_session_launch` already
  appends its own cleanup-failure notice pointing to Hosts; also avoids `"was suspending"` and `..` (`spec: R-37D2V`
  requires `"to launch again"`, preserved).

14.

- **Location**: `crates/farhelm-helm/src/tensorlake/hosts.rs:678-683` (`create_recorded` name collision — Host setup
  failure and session launcher failure)
- **Before**: `a sandbox named {sandbox} already exists, but this host has no record of asking for it`
- **After**: `A sandbox named {sandbox} already exists, but Farhelm has no record of asking for it`
- **Why**: Lowercase sentence start both standalone in setup and directly after `"Not launched. "` in session launches,
  and `"this host"` is inaccurate on a session launch where the user created no host (`spec: R-37D2V`).

15.

- **Location**: `crates/farhelm-helm/src/tensorlake/hosts.rs:691-695` (`create_recorded` pending create — Host setup
  failure)
- **Before**: `Try setup or Delete again in a few minutes`
- **After**: `Try running setup again or use Delete sandbox in a few minutes`
- **Why**: Control name mismatch — the Hosts menu control for a Tensorlake host is `Delete sandbox`, not `Delete`
  (`spec: R-8ZHNE`).

16.

- **Location**: `crates/farhelm-helm/src/tensorlake/hosts.rs:939-940,950-952,1027-1029,1174-1180`
  (`Hosts -> Delete sandbox` refusal messages)
- **Before**:
  - `:939-940`:
    `Farhelm could not read its Tensorlake settings, so it did not delete sandbox {sandbox}; remove the host again to retry`
  - `:950-952`:
    `Farhelm needs the Tensorlake API key to delete this sandbox; add it in Settings → Tensorlake, then remove the host again`
  - `:1027-1029` + `:1174-1180`:
    `Farhelm could not confirm the deletion of sandbox {sandbox}: Tensorlake has not finished terminating sandbox {sandbox} after 30 seconds. The host stays in the list until its sandbox is deleted; remove it again to retry`
- **After**:
  - `:939-940`:
    `Farhelm could not read its Tensorlake settings, so it did not delete sandbox {sandbox}. Try Delete sandbox again.`
  - `:950-952`:
    `Farhelm needs a Tensorlake API key to delete this sandbox. Add it in Settings → Tensorlake, then try Delete sandbox again.`
  - `:1027-1029` + `:1174-1180`: avoid repeating `sandbox {sandbox}` twice when wrapping `wait_until_terminated`'s
    timeout (e.g.,
    `Tensorlake has not finished terminating sandbox {sandbox} after 30 seconds. The host stays in the list until its sandbox is deleted. Try Delete sandbox again.`),
    use sentence-gap punctuation after `{error}` to prevent `..`, and replace `remove it again to retry` with
    `Try Delete sandbox again`.
- **Why**: Control name mismatch (`Remove` does not exist on Tensorlake hosts; the menu item is `Delete sandbox`,
  `spec: R-8ZHNE`), duplicated `sandbox {sandbox}` phrase on termination timeout, and potential doubled period `..` when
  `{error}` ends with `.`.

17.

- **Location**: `crates/farhelm-helm/src/tensorlake/hosts.rs:501` and
  `crates/farhelm-helm/src/tensorlake/build.rs:712,2058` (Session launch and Host setup snapshot failures)
- **Before**:
  - `hosts.rs:501`:
    `the prepared snapshot needs at least {disk_gb} GB disk; increase the recipe's disk size or rebuild its snapshot`
  - `build.rs:712`: `the snapshot build ended without a snapshot`
  - `build.rs:2058`: `snapshot preparation ended without a snapshot`
- **After**:
  - `hosts.rs:501`:
    `The prepared snapshot needs at least {disk_gb} GB disk. Increase the recipe's disk size or rebuild its snapshot`
  - `build.rs:712`: `The snapshot build ended without a snapshot`
  - `build.rs:2058`: `Snapshot preparation ended without a snapshot`
- **Why**: Lowercase sentence starts directly after `"Not launched. "` (`hosts.rs:501`, `build.rs:2058`) and standalone
  (`build.rs:712`), plus semicolon-chained clauses in `hosts.rs:501`.

18.

- **Location**: `crates/farhelm-helm/src/tensorlake/lifecycle.rs:230-235,286` (`Hosts` Suspend/Resume refusal dialog,
  session controls, and session launcher wake refusal)
- **Before**:
  - `:231`:
    `Tensorlake did not finish {resuming|suspending} this host within {secs} seconds; the last status check failed: {error}; try again`
  - `:286`: `The sandbox is still suspending. Resume it once the suspension finishes.`
- **After**:
  - `:231`:
    `Tensorlake did not finish {resuming|suspending} this host within {secs} seconds. The last status check failed: {error}{gap}Try again.`
    (and without a failed check:
    `Tensorlake did not finish {resuming|suspending} this host within {secs} seconds. Try again.`)
  - `:286`: `The sandbox is still suspending. Try again once the suspension finishes.`
- **Why**: `:231` chains two semicolons and colons in one run-on sentence (and risks awkward punctuation if `{error}`
  ends with `.`); `:286` tells the user to `"Resume it"` even when shown as a session launcher wake refusal, where there
  is no `Resume` button (`"Try again"` works across Hosts, session controls, and the session launcher).

19.

- **Location**: `crates/farhelm-helm/src/tensorlake/key_check.rs:50` (`Settings -> Tensorlake` and
  `Settings -> Credentials` -> inline key-check failure) and `crates/farhelm-helm/src/tensorlake/build.rs:1248,1517`
  (`Settings -> Recipes` cleanup failure)
- **Before**:
  - `key_check.rs:50`: `could not read what Farhelm recorded at Tensorlake`
  - `build.rs:1248,1517`: `Farhelm could not read or record its machines`
- **After**:
  - `key_check.rs:50`: `Couldn't read Farhelm's recorded Tensorlake sandboxes and snapshots.`
  - `build.rs:1248,1517`: `Farhelm could not read or record its sandboxes`
- **Why**: `key_check.rs:50` renders as a lowercase standalone error with stiff phrasing; `build.rs:1248,1517` uses
  internal `"machines"` instead of the settled user-facing term `"sandboxes"` (`website/EDITORIAL_RULES.md`,
  "Vocabulary").
