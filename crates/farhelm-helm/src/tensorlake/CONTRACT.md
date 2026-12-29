+++
summary = "The Tensorlake provider: write-only account and API client, Farhelm's own SSH key, adding Tensorlake hosts (row before billed work, pending-create settle window), per-attempt status, Suspend/Resume, unowned sandbox listing and deletion; and recipe snapshot builds and prepared snapshots (billed-resource bookkeeping, build steps, lineage and staleness)."
depends = ["crates/farhelm-helm/src/client","crates/farhelm-helm/src/credentials","crates/farhelm-helm/src/environment","crates/farhelm-helm/src/manager","crates/farhelm-helm/src/notices","crates/farhelm-helm/src/provisioning","crates/farhelm-helm/src/session_list","crates/farhelm-helm/src/sessions","crates/farhelm-helm/src/store","crates/farhelm-proto","crates/farhelm-proto/src/gui_api","crates/farhelm-proto/src/launch"]
implements = ["tensorlake-hosts","environments-recipes","security","environments-sandbox-sessions","host-operation-waits","environments-credentials","harness-cursor","harness-grok","environments-containers","hosts-connection"]
implements_rules = ["R-CC2S1","R-JPHQX","R-9Z36J","R-3YMM2","R-B0KFE","R-MSEN9","R-VC2HW","R-003Z9","R-J2P84","R-K8ZS0","R-ADE27","R-6Y7V6","R-W070H","R-Q8HQG","R-08DR0"]
mixed = ["crates/farhelm-helm/src/tensorlake"]

[[owns]]
path = "crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs"
tag = "move"
reason = "Tensorlake Add tests"

[[owns]]
path = "crates/farhelm-helm/src/provisioning/tensorlake_add.rs"
tag = "move"
reason = "Tensorlake Add orchestration (plus the shared environment launch task, to split)"

[[owns]]
path = "crates/farhelm-helm/src/tensorlake/accounts.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src/tensorlake"

[[owns]]
path = "crates/farhelm-helm/src/tensorlake/api.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src/tensorlake"

[[owns]]
path = "crates/farhelm-helm/src/tensorlake/build_key_tests.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src/tensorlake"

[[owns]]
path = "crates/farhelm-helm/src/tensorlake/build_script.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src/tensorlake"

[[owns]]
path = "crates/farhelm-helm/src/tensorlake/build_tests.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src/tensorlake"

[[owns]]
path = "crates/farhelm-helm/src/tensorlake/build.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src/tensorlake"

[[owns]]
path = "crates/farhelm-helm/src/tensorlake/config.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src/tensorlake"

[[owns]]
path = "crates/farhelm-helm/src/tensorlake/e2e.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src/tensorlake"

[[owns]]
path = "crates/farhelm-helm/src/tensorlake/hosts_key_tests.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src/tensorlake"

[[owns]]
path = "crates/farhelm-helm/src/tensorlake/hosts_tests.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src/tensorlake"

[[owns]]
path = "crates/farhelm-helm/src/tensorlake/hosts.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src/tensorlake"

[[owns]]
path = "crates/farhelm-helm/src/tensorlake/http.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src/tensorlake"

[[owns]]
path = "crates/farhelm-helm/src/tensorlake/key_check.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src/tensorlake"

[[owns]]
path = "crates/farhelm-helm/src/tensorlake/lifecycle.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src/tensorlake"

[[owns]]
path = "crates/farhelm-helm/src/tensorlake/mod.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src/tensorlake"

[[owns]]
path = "crates/farhelm-helm/src/tensorlake/orphans.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src/tensorlake"

[[owns]]
path = "crates/farhelm-helm/src/tensorlake/prepared_tests.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src/tensorlake"

[[owns]]
path = "crates/farhelm-helm/src/tensorlake/prepared.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src/tensorlake"

[[owns]]
path = "crates/farhelm-helm/src/tensorlake/reach.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src/tensorlake"

[[owns]]
path = "crates/farhelm-helm/src/tensorlake/records.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src/tensorlake"

[[owns]]
path = "crates/farhelm-helm/src/tensorlake/shell.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src/tensorlake"

[[owns]]
path = "crates/farhelm-helm/src/tensorlake/snapshot_cleanup_tests.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src/tensorlake"

[[owns]]
path = "crates/farhelm-helm/src/tensorlake/ssh_key.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src/tensorlake"

[[owns]]
path = "crates/farhelm-helm/src/tensorlake/ssh.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src/tensorlake"

[[owns]]
path = "crates/farhelm-helm/src/tensorlake/tests.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src/tensorlake"

[[allowance]]
file = "CONTRACT.md"
kind = "size"
reason = "about 56 consumer rules across six route surfaces (account, SSH key, Add, Suspend/Resume, recipe builds, leftover sandboxes); splitting needs a module redesign"

[[allowance]]
file = "CONTRACT.md"
kind = "summary"
reason = "56 rule summaries come to 8.7 KB, over the 2.5 KB summary cap for a module CONTRACT; left for summary maintenance"

[[allowance]]
file = "INTERNALS.md"
kind = "size"
reason = "about 95 billed-resource, build and admission rules for one provider; the natural split (builds vs hosts) is a module redesign"

[[allowance]]
file = "INTERNALS.md"
kind = "summary"
reason = "103 rule summaries come to 15.7 KB, over the 3.0 KB summary cap for a module INTERNALS; left for summary maintenance"
+++

# The Tensorlake provider

What the GUI, the helm's routes and the helm's other modules may rely on from Farhelm's Tensorlake provider: the account
and its API key, Farhelm's own SSH key, adding Tensorlake hosts, their Suspend and Resume, recipe snapshot builds and
prepared snapshots, and the list of sandboxes no host or recipe on this helm owns. The product promises live in the
tensorlake-hosts, environments-recipes and security parts; a rule here that starts "Beyond R-..." says only what it adds
to the product rule it names. The host reply bound that several routes answer within is the UI channel's 20-second
bound, counted from the handler's start.

## Summary

**The account and its API key**

- R-ZGAE8: GET/PUT `/api/tensorlake` read and save the `tensorlake_account` singleton (API key and
  create-without-asking), kept outside the queued shared preferences.
- R-RKQ1M: A save names only its control's fields: blank key keeps, non-blank trimmed key (visible ASCII, at most 4096
  bytes) replaces, `clear_api_key` removes, both together are refused.
- R-XYBNE: A save is resolved against the stored row in one database operation, so saves of different fields cannot undo
  each other.
- R-A9HEB: For each recorded Tensorlake sandbox, build and snapshot the helm keeps a one-way fingerprint of a key known
  to reach it, or of the key that sent a creation not yet confirmed, never the key. An entry from before this was
  recorded has none until a key reaches it. The fingerprint stays after that key is replaced or cleared, until the entry
  goes, and appears in no reply, log or configuration export.
- R-BVBT7: Tensorlake account refusals, malformed JSON included, use fixed messages.
- R-Z2Z2D: POST `/api/tensorlake/test` lists all sandbox pages with the stored key and answers the count, 400 without a
  key, or 502; it stops at the 20-second host reply bound (known gap in detail).
- R-E34X2: Tensorlake settings routes answer within the host reply bound from handler start; the key Test answers 502
  when Tensorlake does not answer (in detail).
- R-VT9RJ: The check takes a typed key and answers, within the host reply bound, with the recorded sandboxes, builds and
  snapshots that this key was not confirmed to reach. It saves and returns no key. It records which entries the saved
  key reaches, and nothing about the typed key.
- R-19M02: A production helm that cannot build its HTTPS client (no CA certificates) answers every Tensorlake call with
  a reason saying so.

**Farhelm's SSH key**

- R-0S9GY: Farhelm's Tensorlake SSH key lives in `<state>/tensorlake/ssh-key/` as `id_ed25519` and `id_ed25519.pub`.
- R-DMAPJ: `GET /api/tensorlake` only reports the key's state (ready, not created, unreadable) and never creates it.
- R-6NSQC: An unreadable key is a state in the settings reply, not a failed read; a failed create answers its reason.
- R-C7RGH: Create SSH key runs `ssh-keygen` without a shell into a fresh temporary directory, sets 0600 and renames it
  into place, so a crash leaves no key or a whole one.
- R-31RCP: A key directory without a readable pair is reported, never regenerated, and a create keeps an existing key.
- R-T4BR0: Create SSH key answers within the host reply bound; a still-running `ssh-keygen` replies 504 to select Create
  SSH key again.
- R-KKHBA: A generation still running at Create SSH key's reply finishes on its own, later creates join it, and a late
  failure is only logged, leaving no key.
- R-V15DJ: The registration command carries the public key line as one POSIX-quoted word, not a file path.
- R-M3X3G: Tensorlake access refuses a helm state path containing `%`, `"`, `\` or `${`, naming the path and asking the
  user to move the state directory.

**Adding Tensorlake hosts**

- R-H5QMQ: `POST /api/hosts/probe` accepts `tensorlake` and `tensorlake-host` targets, which refuse remote path
  overrides and `new_entry`.
- R-E9DEE: A Tensorlake probe checks key, recipe and alias locally and freezes recipe, size and sandbox name in a
  bounded one-use plan covering ownership and permitted billed work, with no API call. Recipe edits leave the plan
  usable, but a new host's plan is refused if a configuration import committed after its probe began, or holds recipe
  admission closed when the host is registered (R-DRTZS). The probe may create Farhelm's SSH key when missing, under
  R-XJC7V's condition that the UI says so.
- R-BQNDA: The `tensorlake-provisionable` reply carries the confirmation and the step descriptions later used for
  progress.
- R-DMA03: Confirming writes the host row before any billed work, then uses the host provisioning lock and the
  interactive provisioning run limit (kept separate from background automatic updates).
- R-0YV8G: A rerun's confirmation takes the host lock without waiting and is refused at once, with no busy marker, while
  another operation holds it.
- R-BKJ85: Ordinary Tensorlake setup recovery is an explicit exception to the frozen-inner-plan rule: the inner plan is
  computed after preparation, without a second question.
- R-VH3G7: A rerun probe refuses a suspended, changing or deleting sandbox before touching the key or saving an offer;
  confirmation rechecks under the lock; refusals keep prior state visible.
- R-37D2V: With neither an outstanding create nor a saved ID, a sandbox name collision refuses setup before preparation
  or credential delivery and tells the user to delete this host entry first, or, for a session launch, to launch again.
- R-1435D: A first install refuses setup if a `supervisor.db` already exists at the planned state directory, so copied
  identities never become Duplicate; there is no identity reset.
- R-A55N7: The free probe omits Prepare snapshot when the prepared record is fresh; execution re-inserts it if needed,
  keeping completed steps, without asking again only within the disclosed scope.
- R-38S1R: The helm sends every step's explanation with the live progress. The app's Hosts row shows only the
  `prepare-snapshot` one (R-B2292); its progress hover card shows them all (R-CM77P).

**Tensorlake hosts, Suspend and Resume**

- R-PDTPC: A sandbox host updates like ssh, is remote for links and tunnels, has no panel uninstall or editable
  destination, uses Farhelm's key, and its removal deletes the machine.
- R-V61JM: A host or recipe Delete that ends within the host reply bound because no saved key can confirm it answers 409
  with a helm-only marker header, and only a repeated request that carries the user's consent forgets the entry, after
  trying the deletion again, which the question says. A recipe's consent carries the list that was shown and covers
  nothing else.
- R-Z0ZFC: Tensorlake Suspend and Resume are `POST /api/hosts/{id}/suspend` and `/resume`, run on helm-owned tasks.
- R-4KYSS: Suspend or Resume with neither a saved sandbox ID nor an outstanding create is refused with 409 before
  checking the key or holding the actor.
- R-7N8FT: Suspend holds the actor, releases both shared masters and waits up to 60 s for Tensorlake. Only a confirmed
  transition records a new completion time and cause.
- R-EKMKD: Resume holds the disconnected actor as Resuming, waits up to 120 s for running, clears time and cause and
  releases with a fresh retry; the phase ends at release.
- R-WM8R9: Suspend and Resume on a sandbox already at the target state succeed, Resume on a suspending sandbox is
  refused at once with the reason, and conflicts are reconciled by reading status. A sandbox the helm knows is sealed
  refuses both locally before any of this (R-865W8).
- R-DWY61: A sandbox suspended under a live connection is noticed only when the 30 s refresh timeout (R-F15QJ) drops it,
  up to about a minute on a quiet host (known gap, as R-68S0P).
- R-GF62C: Suspension times and causes are best effort. Races can affect the displayed attribution and how the launcher
  detects a new suspension (detail).

**Recipe builds and prepared snapshots**

- R-327ED: `POST /api/tensorlake/recipes/{name}/build` starts or joins a build and answers 202 with the view; 400
  without API key or ssh key, 409 while deleting, while a configuration import holds recipe admission closed, or when
  one committed while the request was being admitted (R-DRTZS). A build requested only for a missing snapshot may join
  an active build. If the snapshot is already built at admission, return current state without starting another build.
  Explicit Rebuild remains separate.
- R-WNNMX: The recipes GET reports `snapshot`, `build` (idle, building with step, failed with step and message, or
  interrupted) and `cleanup_pending`.
- R-E7GT6: A build reads as interrupted when `build_started_at` is persisted with no live task; nothing reconciles at
  helm start.
- R-WEF8J: A build records the frozen base and packages it used even if the recipe changed meanwhile; the row then warns
  the definition differs.
- R-REK0H: A recipe save that selects any Farhelm-built snapshot (any recipe's current or retired) as its base is
  refused, naming the owning recipe.
- R-F9EQ8: Recipe `POST` and `PUT` answer 409 with an explanation when sandbox cleanup on this helm has claimed the
  chosen base snapshot (deletion in flight, unconfirmed or confirmed) and no recipe records it (R-REK0H refuses those).
  Saves on other bases never wait for deletion.
- R-6982A: A snapshot a builder or preparer took that no recipe records yet can still be chosen as a base. The next
  sweep of that machine spares it if the recipe was saved before the sweep claimed it. A save is refused while a claim
  stands.
- R-4PAYJ: A recipe Delete answers within the host reply bound: local refusals come at once; a running deletion replies
  it carries on, and a failed cleanup leaves the recipe listed until deleted again.
- R-YY269: A name lookup that finds nothing settles a pending builder create only 15 minutes after it was sent and only
  under the key that sent it. Until 15 minutes have passed, recipe delete is refused with "try again in a few minutes";
  after that, a create whose key is another one or unknown needs the user's consent to forget (R-G6YCY).
- R-3DFT8: The recipes view adds defaulted `prepared` and `preparation` fields; `snapshot` and `build` keep their
  meaning.
- R-JKZ38: Preparation reports the phases Creating, Starting, Installing, Snapshotting and Finishing.
- R-X4QRJ: The list uses the activity clock only for displayed ages and labels idle readiness as last checked; the helm
  decides reuse on every call.

**Sandboxes not on this helm**

- R-EE48X: The orphans route lists reserved-prefix sandboxes (host, sess, build, prepare) owned by no host row or saved
  recipe's builder or preparer name.
- R-3YTCW: Listing leftover sandboxes puts key, provider listing and ownership reads under one deadline, reading
  ownership after the listing so a new sandbox is never a leftover.
- R-ZY79T: In-flight and failed leftover cleanups are kept in memory; the list route returns tagged discovery success or
  failure plus the current cleanup snapshot.
- R-BY75T: A leftover's DELETE rechecks the prefix, refuses sandboxes this helm owns and concurrent cleanup of the same
  ID, then terminates it and deletes its snapshots, except any that a recipe on this helm uses as its base, coordinating
  each deletion with recipe saves.
- R-7XK88: Leftover cleanup runs on a helm-owned task and replies within the host reply bound; a cleanup still running
  gets a 504 saying it carries on and to press Refresh to see how it ended.
- R-8FHSN: The sandbox lookup before a leftover cleanup is recorded is cut off after 10 s with its own 502, not a 504.
- R-M4MM3: Settings shows running leftover cleanup and offers Retry cleanup after failure; a retry rechecks ownership;
  only a successful sweep ends it; nothing retries automatically.
- R-X5F51: A retained leftover cleanup records a digest of its admitting API key; a retry under another key is refused
  before any provider mutation.
- R-VZG2Q: A helm restart loses in-memory leftover cleanup state; other unowned sandboxes get no persistent ownership
  ledger and nothing reconciles at startup (accepted).

## Rules

### R-ZGAE8: The account row

Beyond R-RAVMJ (the API key is explicitly saved, shared helm configuration): the protected GET/PUT `/api/tensorlake`
read and save an independent singleton, `tensorlake_account` (schema 70), whose JSON holds the API key and the
create-without-asking choice. Like ntfy's row, it is outside the queued shared preferences.

enforced_by: test:crates/farhelm-helm/src/tensorlake/tests.rs::schema_70_adds_an_empty_account_that_persists,
test:crates/farhelm-helm/src/tensorlake/tests.rs::the_routes_keep_the_key_write_only

### R-RKQ1M: What a save changes

Beyond R-QAZZH (Save stores a trimmed key, a blank field keeps it, Clear removes it): an absent or blank `api_key` keeps
the stored key; a non-blank one is trimmed and replaces it, and must be visible ASCII of at most 4096 bytes;
`clear_api_key` removes it; asking for both a key and clear is refused; an absent `create_without_asking` keeps the
stored choice.

enforced_by: test:crates/farhelm-helm/src/tensorlake/tests.rs::saves_keep_replace_and_clear_the_key_explicitly

### R-XYBNE: Saves cannot undo each other

enforced_by: test:crates/farhelm-helm/src/tensorlake/tests.rs::saves_keep_replace_and_clear_the_key_explicitly

### R-A9HEB: What is remembered about a key

enforced_by:
test:crates/farhelm-helm/src/tensorlake/build_key_tests.rs::a_machine_of_unknown_key_is_settled_by_the_first_answer,
test:crates/farhelm-helm/src/tensorlake/hosts_key_tests.rs::an_unknown_key_is_recorded_by_the_first_answer,
test:crates/farhelm-helm/src/store/config_bundle.rs::a_bundle_without_credentials_carries_no_secret_or_identity_bytes,
test:crates/farhelm-helm/src/store.rs::schema_117_leaves_the_key_of_existing_sandboxes_unknown

### R-BVBT7: Fixed refusal messages

The messages carry no secret data or parser detail.

enforced_by: test:crates/farhelm-helm/src/tensorlake/tests.rs::the_routes_keep_the_key_write_only, review

### R-Z2Z2D: Test

Beyond R-DHQA5 (Test lists the account's sandboxes with the saved key and reports the count or the refusal): POST
`/api/tensorlake/test` lists every page of sandboxes with the stored key and answers the count, a 400 without a key, or
a 502 with the classified failure. It stops listing at the host reply bound, 20 seconds after the request arrived (the
stored key's read counts against it), and a listing cut off there is a transport failure saying Tensorlake did not
answer within that time.

Known gap: nothing bounds the local read of the stored key itself.

enforced_by: test:crates/farhelm-helm/src/tensorlake/tests.rs::test_lists_sandboxes_with_the_saved_key,
test:crates/farhelm-helm/src/tensorlake/tests.rs::test_answers_at_the_reply_bound_while_tensorlake_stalls

### R-E34X2: Settings routes answer within the bound

The Tensorlake settings routes wait on Tensorlake's API rather than on a host, and still answer within the host reply
bound, counted from their handler's start. The API key's Test stops listing and answers 502 when Tensorlake does not
answer. The check before a key save stops at the same bound and names what it could not check with the rest. Sandboxes
not on this helm returns the discovery error and the current cleanup snapshot. A leftover sandbox's Delete, once its
cleanup is recorded as running, replies that the cleanup carries on, which that list then shows.

enforced_by: test:crates/farhelm-helm/src/tensorlake/tests.rs::test_answers_at_the_reply_bound_while_tensorlake_stalls,
test:crates/farhelm-helm/src/tensorlake/tests.rs::the_leftover_list_answers_at_the_reply_bound_and_keeps_unfinished_cleanup,
test:crates/farhelm-helm/src/tensorlake/tests.rs::deleting_a_leftover_answers_at_the_reply_bound_and_the_cleanup_finishes,
test:crates/farhelm-helm/src/tensorlake/build_key_tests.rs::the_key_check_ends_at_the_reply_bound

### R-VT9RJ: The check before a key save

It accepts and refuses keys as a save does. With nothing recorded, or the saved key typed again, it makes no call. The
app asks; the helm does not require the check, since a key saved without it loses no record.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/build_key_tests.rs::the_key_check_lists_what_a_typed_key_does_not_reach,
test:crates/farhelm-helm/src/tensorlake/build_key_tests.rs::the_key_check_asks_nothing_without_a_need,
test:crates/farhelm-helm/src/tensorlake/build_key_tests.rs::the_key_check_settles_old_entries_with_the_saved_key,
test:crates/farhelm-helm/src/tensorlake/build_key_tests.rs::the_key_check_ends_at_the_reply_bound

### R-19M02: No HTTPS client

enforced_by: review

### R-0S9GY: Where the key lives

enforced_by: review

### R-DMAPJ: Reading the settings never creates the key

Beyond R-KXZ37 (opening Settings never creates the key): `GET /api/tensorlake` only reports the key: ready, not created,
or unreadable.

Why: Visiting Credentials can read the Tensorlake account even when the user has never asked to create an SSH key.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/tests.rs::the_ssh_key_is_created_only_on_request_with_private_permissions,
test:crates/farhelm-helm/src/tensorlake/tests.rs::the_routes_keep_the_key_write_only

### R-6NSQC: Unreadable keys and failed creates

enforced_by: test:crates/farhelm-helm/src/tensorlake/tests.rs::a_helm_without_a_key_store_still_reads_its_settings,
test:crates/farhelm-helm/src/tensorlake/tests.rs::a_damaged_key_is_reported_not_replaced

### R-C7RGH: Creating the key

Beyond R-XJC7V (Farhelm's one ed25519 key pair, for Tensorlake alone): POST `/api/tensorlake/ssh-key`, the section's
**Create SSH key**, runs `ssh-keygen -q -t ed25519 -N "" -C farhelm-<tag>` without a shell into a fresh temporary
directory beside the key directory, sets the private key to 0600, and renames the directory into place. Leftover
temporary directories are removed at the next generation.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/tests.rs::the_ssh_key_is_created_only_on_request_with_private_permissions,
test:crates/farhelm-helm/src/tensorlake/tests.rs::a_generation_that_fails_after_the_reply_leaves_no_key_and_create_works_again

### R-31RCP: A damaged key is never replaced

Beyond R-XJC7V (the key is never replaced while it exists): this covers a key directory whose pair cannot be read too.

enforced_by: test:crates/farhelm-helm/src/tensorlake/tests.rs::a_damaged_key_is_reported_not_replaced,
test:crates/farhelm-helm/src/tensorlake/tests.rs::an_unreadable_private_ssh_key_is_unavailable

### R-T4BR0: Create SSH key's reply

Settings' Create SSH key (`POST /api/tensorlake/ssh-key`) answers within the host reply bound, counted from its
handler's start, because every host-waiting route the GUI sends is bounded. `ssh-keygen` may run for up to its own 30
seconds, so a generation still running at the bound replies 504 that the creation carries on and to select Create SSH
key again, which waits for that generation and answers its key.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/tests.rs::creating_the_ssh_key_answers_at_the_reply_bound_and_the_generation_finishes,
review

### R-KKHBA: A generation outlives its reply

A create sent while a generation runs waits for it and answers its key. A generation that fails after the reply is only
logged, leaving no key, so Create SSH key is offered again and generates anew.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/tests.rs::creating_the_ssh_key_answers_at_the_reply_bound_and_the_generation_finishes,
test:crates/farhelm-helm/src/tensorlake/tests.rs::a_generation_that_fails_after_the_reply_leaves_no_key_and_create_works_again

### R-V15DJ: The registration command

Beyond R-DG6BQ (Settings shows the one-time `tl sbx ssh keys add` command): the command carries the public key line,
quoted as one POSIX shell word, rather than the file's path, which would only mean something on the helm's machine.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/tests.rs::the_ssh_key_is_created_only_on_request_with_private_permissions

### R-M3X3G: State paths ssh cannot carry

Paths are quoted for ssh_config. Tensorlake access, for builders and hosts alike, refuses a state directory whose path
contains `%`, `"` or `\`, which older OpenSSH versions cannot carry safely, or `${`, which OpenSSH expands in these
options even inside quotes and has no escape for. The message names the path and asks the user to move the helm's state
directory. The Tensorlake directory both builders and hosts use is computed in one place (`tensorlake::tensorlake_dir`).

enforced_by: test:crates/farhelm-helm/src/tensorlake/ssh.rs::unsupported_state_paths_refuse_host_and_builder_options

### R-H5QMQ: Probe targets

`tensorlake` carries a name and recipe; `tensorlake-host` carries an existing host id, for a rerun.

enforced_by:
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::tensorlake_probe_is_free_and_validates_outer_fields,
review

### R-E9DEE: What a probe does

A probe checks the saved API key, the recipe and the alias locally, and freezes the recipe definition, size and
generated sandbox name in a bounded, one-use outer plan. Consumption checks eligibility against current facts, keeps the
frozen definition despite later edits, and honors the recorded host’s recovery facts. For a new host it is refused when
a configuration import committed after the probe began, or holds recipe admission closed when the host is registered
(R-DRTZS): the recipe now under that name can be another installation's, and the build would be recorded on it. A new
probe offers the current recipe. It makes no Tensorlake API call, so Continue is free of billing.

Beyond R-XJC7V (the key is generated only when the user asks for it): an explicit probe counts as asking, so it ensures
Farhelm's SSH key exists, generating a missing one before any billed work, provided the UI tells the user that it does.
Before Continue or a setup rerun, the UI explains that the probe can generate a missing key, even if the creation
question will be skipped (R-XJC7V). Sandbox session preparation does not generate the key: it refuses first when the key
is missing.

enforced_by:
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::setup_rechecks_the_key_before_registration,
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::recipe_cleanup_excludes_add_registration,
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::tensorlake_probe_is_free_and_validates_outer_fields,
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::an_import_committed_while_an_add_is_offered_refuses_the_answer,
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::an_import_committed_while_an_add_is_probed_refuses_the_skipped_answer

### R-BQNDA: The provisionable reply

enforced_by: review

### R-DMA03: The row comes before billed work

Beyond R-198J4 (a new host appears as soon as its setup run is accepted): confirming goes through the existing provision
route.

enforced_by: review

### R-0YV8G: A rerun on a busy host

A rerun's confirmation (`tensorlake-host`) takes that host's lock without waiting and is refused at once while another
operation (such as a Suspend, Resume or removal) holds it, saying to run setup again once that finishes if it is still
needed. The refusal carries no busy marker, since its plan is already spent.

Why: the confirmation holds the lock every Add host's confirmation shares, and other hosts must not wait on one host's
operation (R-AHFM9).

enforced_by:
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::a_setup_run_again_on_a_busy_sandbox_is_refused_at_once

### R-BKJ85: The inner plan is computed after preparation

Ordinary setup recovery is an explicit exception to provisioning's frozen-inner-plan rule. The confirmation authorizes
creation and ordinary Farhelm setup on that sandbox; the run computes the inner plan after preparation and replaces its
final placeholder with those concrete steps, without a second question. The existing executor runs those actions with a
progress offset.

Why: a sandbox does not exist at confirmation, so its home, architecture and install paths cannot yet be inspected.

enforced_by: review

### R-VH3G7: Reruns on a sandbox that is not running

An existing sandbox's setup probe refuses while the sandbox is suspended, changing state or being deleted, before
touching the host key or saving an offer (a probe that passes may generate the key, R-E9DEE). Confirmation checks the
binding and lifecycle again under the provisioning lock before holding the connection or replacing progress. A refusal
leaves the host state and any earlier failed setup visible.

enforced_by:
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::a_setup_rerun_probe_refuses_before_creating_the_key_or_plan,
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::a_setup_confirmation_refuses_before_replacing_failed_progress

### R-37D2V: A name collision refuses setup

Beyond R-SQ526 (such a row is removed without touching a same-name sandbox): the refusal names the sandbox and tells the
user to delete this host entry first, or, for a session launch, to launch again; that removal leaves the existing
sandbox alone, and it then appears under Sandboxes not on this helm.

enforced_by:
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::an_unrequested_name_collision_refuses_setup_and_delete_leaves_it_alone,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::a_failed_start_advises_by_who_is_running

### R-1435D: Copied supervisor state refuses a first install

Beyond R-DMMTA (a base already holding Farhelm supervisor state is refused): before a first install, an existing
`supervisor.db` at the planned state directory refuses setup. Reruns with recorded install paths keep their own state.
The refusal covers any pre-existing supervisor database, including one whose identity has not yet been minted. Prepared
snapshots satisfy the rule by carrying no state at all.

enforced_by:
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::copied_supervisor_state_refuses_before_installation

### R-A55N7: Prepare snapshot appears when needed

Beyond R-B2292 (Prepare snapshot appears only when needed): the free probe decides from the local prepared record, and
execution rechecks and inserts the step if preparation became necessary, keeping completed common steps.

enforced_by: test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::preparation_checks_the_source_under_exclusion,
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::expired_preparation_uses_the_offered_limits_after_a_recipe_edit,
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::lazy_preparation_explains_its_wait_and_fresh_cache_skips_installation

### R-38S1R: Where step explanations show

enforced_by:
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::lazy_preparation_explains_its_wait_and_fresh_cache_skips_installation,
test:crates/gui/farhelm-gui/src/hosts/progress/card/tests.rs::the_card_shows_the_host_its_count_time_and_every_step,
test:crates/gui/farhelm-gui/src/hosts/tests.rs::the_step_list_explains_snapshot_preparation_and_no_other_step, review

### R-PDTPC: Per-kind decisions for a sandbox host

Beyond R-NA0CR and R-8ZHNE (a sandbox host's destination cannot be corrected, removal does not merely forget it, and
Hosts offers no Uninstall): a Tensorlake sandbox host has a remote install and is updated like an ssh host, is remote
for browser links and tunnels, has no panel uninstall or editable destination, uses Farhelm's SSH key without prompting,
and its removal deletes the machine.

enforced_by: test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::the_kind_predicates_decide_for_sandboxes

### R-V61JM: The offer to forget

One that ends later keeps the entry, and deleting again asks. A host entry that records no sandbox and no pending create
never gets the offer, and a pending create only once its 15 minutes are over.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/hosts_key_tests.rs::hosts_offers_to_forget_a_sandbox_and_does_it_on_consent,
test:crates/farhelm-helm/src/tensorlake/hosts_key_tests.rs::consent_forgets_only_what_is_still_unconfirmed,
test:crates/farhelm-helm/src/tensorlake/build_key_tests.rs::deleting_a_recipe_offers_everything_unconfirmed_at_once,
test:crates/farhelm-helm/src/tensorlake/build_key_tests.rs::consent_covers_only_what_the_question_named

### R-Z0ZFC: Suspend and Resume routes

Why: a closed tab cannot strand a hold.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::lifecycle_suspend_resume_preserves_the_host_and_is_idempotent,
review

### R-4KYSS: No ownership, no lifecycle action

Beyond R-8HXRD (Suspend and Resume need a saved sandbox ID or an outstanding create): the 409 comes before the API key
is checked or a connection hold is taken.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::lifecycle_refuses_a_reserved_name_without_sandbox_ownership

### R-7N8FT: Suspend

Beyond R-6HA0W (Suspending until Tensorlake confirms, then Suspended): Suspend holds the actor in the changing state,
releases both shared SSH masters, asks Tensorlake to suspend and waits at most 60 seconds. The shared lifecycle path
records time and cause and publishes `Suspended` before releasing the hold (R-5KNES).

enforced_by:
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::lifecycle_suspend_resume_preserves_the_host_and_is_idempotent,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::lifecycle_suspend_holds_routing_and_excludes_removal

### R-EKMKD: Resume

Beyond R-8AHAF (Resuming during the Tensorlake call, then Connecting): Resume holds a disconnected actor as Resuming
around the Tensorlake call, waits at most 120 seconds for running, clears both attribution columns and releases the hold
with a fresh retry. The changing phase ends at hold release rather than covering reconnection.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::lifecycle_resume_holds_its_direction_until_the_api_finishes,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::lifecycle_resume_revives_a_retired_actor

### R-WM8R9: Already at the target

enforced_by: test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::sealed_sandbox_refuses_lifecycle_before_lookup,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::lifecycle_suspend_resume_preserves_the_host_and_is_idempotent,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::resume_is_refused_at_once_while_the_sandbox_is_suspending

### R-DWY61: Suspension under a live connection

A sandbox suspended under a live connection is noticed when the 30-second refresh timeout tears the connection down; on
a quiet host, where only the thirty-second backstop poll runs a refresh, that takes up to about a minute.

enforced_by: review

### R-GF62C: Suspend attribution is best effort

A resume and re-pause missed by the helm, a failed lifecycle operation, a failed clear or stale registry read, or
quitting during connection retries or lifecycle completion can leave or restore an older time and cause. A temporary
loss of status can also move the displayed observation time forward during the same pause. A backwards wall-clock step,
a delayed Running answer that arrives after a Suspend's confirming read, or two events in the same millisecond can also
misattribute the pause. During a wake the launcher compares the observation time, saved completion time and cause to
detect a new suspension (R-6J06Y). A change of cause alone counts even when both times match.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/launch/wake_state.rs::a_changed_cause_alone_identifies_another_suspension,
review

### R-327ED: The build route

`crates/farhelm-helm/src/tensorlake/build.rs` builds snapshots only for Tensorlake-capable bases (R-M56KF). A
missing-only request that finds a snapshot answers 200 with the view, since nothing was accepted, and needs neither key.

Known gap: another build can start and finish while a missing-only request is being admitted. The missing-only build
then stops at its first state write, and a Rebuild that arrives before it ends joins it and gets the snapshot just
built, not another build.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::the_build_route_refuses_what_it_cannot_build_and_joins_a_running_build,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_build_of_only_a_missing_snapshot_never_replaces_one,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::an_admitted_build_stops_when_the_missing_snapshot_appeared,
test:crates/gui/farhelm-gui/src/settings/recipe_tests.rs::a_build_pressed_as_another_finishes_never_rebuilds

### R-WNNMX: What the recipes GET reports

enforced_by:
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_build_cut_short_by_a_restart_reads_as_interrupted,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_retired_snapshot_that_cannot_be_deleted_stays_listed_and_is_retried

### R-E7GT6: Interrupted is derived

Beyond R-0JKHE (nothing cleans up at helm start): interrupted is derived from a persisted `build_started_at` with no
live build task, and no reconcile pass runs at helm start.

enforced_by: test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_build_cut_short_by_a_restart_reads_as_interrupted

### R-WEF8J: Builds record what they used

enforced_by:
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::edits_during_build_keep_frozen_provenance_until_rebuilt

### R-REK0H: Farhelm-built snapshots are not bases

Beyond R-9ANMT (a recipe cannot use a snapshot Farhelm built as its base): retired snapshots count too, and the refusal
names the owning recipe.

Why: Farhelm deletes those snapshots when their recipe moves on.

enforced_by: test:crates/farhelm-helm/src/tensorlake/build_tests.rs::reusing_a_snapshot_farhelm_built_is_refused,
test:crates/farhelm-helm/src/environment/recipes_tests.rs::a_claimed_retired_snapshot_still_names_its_owner

### R-F9EQ8: Saves on a claimed snapshot

The explanation tells the three cases apart. The stored recipe is unchanged. Tensorlake rejecting the key or the request
itself (R-BXTG1's auth and refused classes) releases the claim, unless an earlier attempt left it unconfirmed. "Not
found" counts as deleted, since the same key had just listed the snapshot. Any other failure, a conflict included, and a
deletion that was cut off count as unconfirmed. Claims are kept in memory and bounded, so the oldest settled ones are
eventually forgotten (R-0EC3Q).

enforced_by:
test:crates/farhelm-helm/src/tensorlake/snapshot_cleanup_tests.rs::each_snapshot_takes_its_turn_with_recipe_saves,
test:crates/farhelm-helm/src/tensorlake/snapshot_cleanup_tests.rs::interrupted_snapshot_deletions_refuse_saves_as_unconfirmed,
test:crates/farhelm-helm/src/tensorlake/snapshot_cleanup_tests.rs::snapshot_delete_answers_decide_which_bases_can_be_saved,
test:crates/farhelm-helm/src/environment/recipes_tests.rs::a_claimed_retired_snapshot_still_names_its_owner

### R-6982A: An unrecorded builder snapshot

R-REK0H does not catch such a snapshot. One exists while Tensorlake is still completing it, and is left behind when the
helm stops before recording it. Finding its ID takes listing the account's snapshots by hand. Sweeps of builders and
preparers follow R-D6B9J and R-CBBM5. For one that its build records after it was chosen, see R-9ANMT.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::builder_cleanup_keeps_a_base_on_success_and_failure,
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::preparer_cleanup_keeps_a_base_on_success_and_failure,
test:crates/farhelm-helm/src/tensorlake/snapshot_cleanup_tests.rs::each_snapshot_takes_its_turn_with_recipe_saves

### R-4PAYJ: A recipe Delete's reply

Beyond R-KF51V (a deletion still running after 20 seconds says it carries on; a later failure keeps the recipe and logs
the reason): `DELETE /api/tensorlake/recipes/{name}` answers within the host reply bound. An unknown recipe, one a host
uses and one already being deleted are refused at once from local state, before anything is cancelled. Once its cleanup
has started, a deletion still running at the bound replies that it carries on; the recipe leaves the recipe list once it
is deleted, or, if the cleanup fails, stays listed with the reason only in the helm's log until a second Delete runs the
cleanup again and answers it.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_delete_waiting_for_a_create_answers_at_the_reply_bound_and_finishes_after,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_delete_local_state_refuses_answers_at_once_and_cancels_nothing,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_delete_that_fails_after_its_reply_keeps_the_recipe_and_logs_why,
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::a_delete_says_why_a_machine_is_left_within_its_reply_bound

### R-YY269: A pending builder create holds the recipe

Beyond R-G6YCY (a recent build sandbox that may still appear keeps the recipe): the 15 minutes are the client's
ten-minute create bound plus margin.

Why: Tensorlake makes a sandbox durable, and so findable by name, before it waits for capacity.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_pending_create_with_nothing_under_its_name_settles_only_after_the_window,
test:crates/farhelm-helm/src/tensorlake/build_key_tests.rs::a_create_set_aside_is_found_only_by_its_own_key

### R-3DFT8: The recipes view's preparation fields

enforced_by: review

### R-JKZ38: Preparation phases

enforced_by: review

### R-X4QRJ: Ages are display only

Beyond R-B47CD (an idle row says last checked; the helm checks freshness before reuse): the shared activity clock feeds
only displayed ages.

enforced_by: review

### R-EE48X: Which sandboxes are leftovers

Beyond R-HXMHF (Settings lists sandboxes with the reserved prefixes that nothing on this helm owns): the protected
`/api/tensorlake/orphans` recognizes `farhelm-sess-` alongside the host, builder and preparer prefixes, and ownership
means a host row or a saved recipe's deterministic builder or preparer name.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/orphans.rs::list_excludes_local_owners_and_harness_and_marks_other_helms,
test:crates/farhelm-helm/src/tensorlake/orphans.rs::only_product_names_have_creator_tags

### R-3YTCW: Ownership is read after the listing

A sandbox created during the listing, whose name its host recorded first, is never shown as not on this helm.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/tests.rs::the_leftover_list_answers_at_the_reply_bound_when_the_local_key_read_stalls,
review

### R-ZY79T: The leftover list's reply

The retained operations include the canonical sandbox ID, display facts and the failure reason. The list route returns
`OrphanSandboxList` with tagged discovery success or failure and the current cleanup snapshot, including an empty one.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/tests.rs::the_leftover_list_answers_at_the_reply_bound_and_keeps_unfinished_cleanup

### R-BY75T: Deleting a leftover

`/api/tensorlake/orphans/{id}` DELETE rechecks the reserved name prefix and refuses a sandbox whose name belongs to a
current host or recipe on this helm, and concurrent cleanup of the same canonical sandbox ID. That ownership check reads
host rows and recipe names only, and refuses before the sandbox is terminated when it cannot read them. The cleanup then
terminates the sandbox, waits for termination, and deletes its snapshots by source sandbox ID under R-PEHDG's rules,
using the existing bounded removal calls. When the sandbox has snapshots and a recipe's settings cannot be read, it
deletes no further snapshot and stays listed as unfinished. The configuration import gap in R-NEGBF applies here. An
import bypasses these claims.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/snapshot_cleanup_tests.rs::each_snapshot_takes_its_turn_with_recipe_saves,
test:crates/farhelm-helm/src/tensorlake/snapshot_cleanup_tests.rs::cleanup_reads_only_the_recipe_columns_its_snapshots_need,
test:crates/farhelm-helm/src/tensorlake/snapshot_cleanup_tests.rs::unreadable_settings_after_the_first_delete_stop_the_rest,
test:crates/farhelm-helm/src/tensorlake/orphans.rs::deletion_sweeps_only_its_source_and_refuses_non_farhelm_names,
test:crates/farhelm-helm/src/tensorlake/orphans.rs::deletion_keeps_a_recipes_base_and_waits_for_recipes_it_can_read

### R-7XK88: Leftover cleanup outlives its reply

The helm-owned task means closing Settings cannot cancel cleanup. A list read while the cleanup runs shows it as
running. A cleanup that ends after that reply does not itself make Settings read the list again, so its end shows at the
next read (R-PCV5R), such as Refresh.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/tests.rs::deleting_a_leftover_answers_at_the_reply_bound_and_the_cleanup_finishes

### R-8FHSN: A stalled lookup is a 502

Why: a 504 would promise a cleanup that nothing records.

enforced_by: test:crates/farhelm-helm/src/tensorlake/tests.rs::a_delete_whose_lookup_stalls_fails_before_the_reply_bound

### R-M4MM3: Retrying leftover cleanup

Beyond R-JGA4K (unfinished cleanup stays listed with Retry cleanup until it succeeds or the helm restarts): Retry
cleanup is offered after closing and reopening Settings and after the vendor's terminated sandbox record is lost.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/orphans.rs::unfinished_cleanup_is_listed_and_retried_after_the_sandbox_is_gone

### R-X5F51: A retry needs the admitting key

Beyond R-DNXCK (retrying after the key changed needs the key that started it): a retry with another key leaves the
operation intact.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/orphans.rs::unfinished_cleanup_is_listed_and_retried_after_the_sandbox_is_gone

### R-VZG2Q: Leftover cleanup state is in memory

Beyond R-7JSJ7 (Farhelm never cleans up an unowned sandbox automatically): a session-owned leftover still has its
durable host resource record and remains visible in Hosts after a restart.

enforced_by: review
