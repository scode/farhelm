# Sessions that agents start push the user's own recent setups out of New

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The New dialog offers the setups the user recently launched on a host. Sessions started by agents there count toward the
same limit of 100 launches, although they never appear as setups. After enough of them the user's own recent setups are
gone, and the folder New fills in can fall back to the home folder. Folders the agents used are offered as recent
folders.

## Details

Bucket: `other`. Only convenience suggestions are lost, and they come back with use.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `helm-store-3/f3`, `helm-store-1/l6`, `helm-store-4/f1`, `helm-sessions-1/f2`,
`helm-sessions-2/l12`. Source and contract analysis only, unless the text says otherwise.

Coverage check when recorded: Possible cover: R-6AHDZ (crates/farhelm-helm/src/launches/INTERNALS.md) requires the
shared window and says '100 later command launches evict an earlier agent-launch setup'. It speaks of what kind of
program is launched, not who asked, and gives no reason why sessions requested by agents should count. It pulls against
R-0S4WZ, so triage has to choose.

Location: `crates/farhelm-helm/src/store.rs:11190`

An agent-requested create (`farhelm agent create`, `spawn`, `clone`; `crates/farhelm-helm/src/agent_requests.rs:3314`
and :4388) reaches `do_create_session` with `CreateOrigin::Agent`, which leaves `explicit_selection` `None`
(`crates/farhelm-helm/src/sessions.rs:2138-2143`), and then `accept_created_session` and `record_created_history`
(`sessions.rs:2243-2373`). That function returns early only for an agent's create that carries an environment target,
and records nothing for creates inside a session-owned host. Any other agent create is recorded with
`HistoryScope::WithoutRepositorySuggestion` (`sessions.rs:2307-2311`), which holds back only the repository suggestion
(`crates/farhelm-helm/src/store.rs:11098`).

In the store, `record_create_history_with_environment_if_current` (`store.rs`, from about 10905) inserts the session
into `create_history_sessions` whatever `explicit_selection` holds. It then deletes the `launch_history` rows whose
session is no longer among the newest `MAX_LAUNCH_HISTORY` (100, `store.rs:93-95`) admissions of that host installation
(the two deletes at about 11147 and 11181). `record_launch_history` (`store.rs:218`) skips only adding a row. So a
create that may not teach a setup still evicts one. A plain Replace takes the same path without a selection, and so do
command launches. Recent setups for sandboxes and containers sit in a separate table and are not affected.

Consequences:

- After 100 newer creates on one host, all the setups the user saved there by launching are gone from Recent. Before
  that their frequency weight shrinks. An agent that fans out sessions reaches this in ordinary use.
- New's folder default comes from the newest plain-folder recent setup, else `~` (R-FB2G4), so losing the rows changes
  that default when no selected session on that host supplies a directory.
- `upsert_folder_history` (`store.rs:155`, called at 11084-11085) runs for any create with no environment target and no
  repository, with no origin check. The folder dropdown shows at most the newest eight (`recent_folders` in
  `crates/gui/farhelm-gui/src/launcher/view/folder_list.rs`), so agents' folders can crowd out the user's with far fewer
  than 100 launches. This part is weaker: R-0S4WZ's list names only the permission mode and recent setups, R-5QZ93 says
  "used folders" without saying whose, and `a_replayed_keyed_create_records_the_sessions_own_folder`
  (`agent_requests.rs:9582`) expects the folder to be recorded.

The rules:

- R-0S4WZ (`CONTRACT/launcher-flow.md:550`): "Only what the user explicitly selects in the GUI may affect the GUI's
  future defaults and suggestions: the remembered permission mode and the recent setups the New dialog offers." "The
  settings a plain Replace copies from a listed row, and anything an agent creates do not qualify".
- R-6AHDZ (`crates/farhelm-helm/src/launches/INTERNALS.md:538`): each accepted session ID enters the window once, "agent
  or command launch", and "100 later command launches evict an earlier agent-launch setup". The shared window is
  therefore deliberate, and a code comment says "A raw create can therefore evict a structured setup and its frequency
  weight". The rule's text is about launch kinds and does not mention creates an agent requested.
- R-V97RC gives the opposite reasoning for creates inside an environment: "such creates must not age the environment's
  original setup in the history". R-WX9YP says agent-requested launches add no repository suggestions.
- The user docs (`website/src/content/docs/docs/using/start-a-session.md`x, Recent setups) say "Only successful launches
  you started yourself in the launcher update recent setups and remembered defaults."

The ordinary-host scope came with #5035 (ac7568eb6), which addressed repository suggestions only.

Tests: `only_an_explicit_selection_shapes_history_and_remembered_defaults` (`store.rs:13561`) checks that a create
without a selection adds no setup, never that it cannot remove one.
`raw_creates_evict_structured_projections_from_the_shared_window` (`store.rs:15102`) pins the eviction for raw creates.
`an_agent_environment_create_updates_the_cache_without_teaching_history` covers environment launches only.

How to verify: on an ordinary host with an identity, record one user create with a selection and then 100 agent creates,
and read `launch_history` and `folder_history`.

Fix: a decision first. Either do not let creates that are not the user's own launch evict setups (bound `launch_history`
by its own newest 100 rows and keep the admission window for replay refusal, which must keep refusing an evicted setup's
replay), or have R-6AHDZ state that agent-requested creates count and why, and narrow R-0S4WZ's "affect" to recording.
Also decide whether an agent's folder may be suggested.

Confidence: confirmed from source for the eviction and the folder rows; nothing was run. That this breaks R-0S4WZ rests
on reading "affect" to cover eviction as well as adding.
