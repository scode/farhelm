# Report late failures of Stop, Restart, Rename, session creation and terminal tabs in Notifications

NOTE: These are instructions for an unattended run that builds the work as a stack of draft PRs. They are not a spec.
The module spec tree stays authoritative, and this plan changes a rule only through the edits listed under "Spec
compliance".

- **Plan:** `late-action-bell-notifications`
- **Runs after:** `delete-trash-and-bell-notices.md`. That plan's work must be on main first. Both plans rewrite the
  helm's late-report code and edit R-068V0, R-T383X and R-FYHV7, and this one relies on that plan's version of R-P529B.
- **Size:** 3 PRs, roughly 500-800 lines without tests and specs. That is an estimate from reading the code, not a
  target.

## Goal

When Stop, Restart, Rename, starting a session, or opening or closing a terminal tab takes longer than 20 seconds,
Farhelm today says that the request is still being carried out. If the action then fails, only the helm's log says so,
and the red line on the session can stay for good. After this plan:

- A late failure, or a late outcome that Farhelm cannot confirm, appears in Notifications. The entry names the action,
  the host, the session and the reason, and says whether the action failed or could not be confirmed.
- The 20-second message says that Farhelm is still waiting for the host's answer and points to Notifications. It is
  drawn in neutral ink, not as a failure.
- The message goes away once the action settles, whether it worked or not, apart from the three accepted gaps under
  "Waiting lines in the app".

### Acceptance criteria

1. A plain Stop, Restart, Restart with…, Rename, New, Clone or quick launch on an existing host, New terminal, or
   terminal-tab close that fails or loses its answer after the 20-second bound leaves exactly one Notifications entry,
   also when the window disconnected before the bound. The entry names the action, host, intended session and reason,
   and tells a known failure from an unconfirmed outcome.
2. An outcome that arrives within the bound adds no such entry. It is reported where the user acted, as today.
3. The 20-second message never claims that the host is doing the work, and names Notifications as the place where a
   failure will show.
4. The waiting line is neutral and has no "failed" prefix. It clears on late success, including a Restart of a session
   that is live before and after, and on a late failure or unconfirmed outcome.
5. A Rename dialog never closes on a failed or unsettled rename.
6. A timeout that the supervisor itself reported stays a red failure, and Restart with… keeps "Restart error." for it.
7. Everything `delete-trash-and-bell-notices` landed about cleanup notices, environment Deletes and reading a notice
   still holds.
8. The covered `TODO.md` entry and the three review-queue items below are gone.

### Out of scope

- Late failures of a whole-environment Delete (R-3575J), which the prerequisite plan handles.
- Stop and suspend, Suspend, Resume, trash, recipes and the host-management routes.
- An environment session's Delete and its own handling of the timeout (R-P529B, R-1CJK0).
- `review_feedback_queue/slow-launch-warning-outlives-success.md`. This plan does not follow a late launch that
  succeeds, so that item stays queued.
- `crates/terminal-host/` and `SHARED/running-sessions.md`.

## Where the requirements come from

Keep these four sources apart. A reviewer may challenge the planner's choices. The first three bind.

### 1. The covered TODO entry, verbatim

From `TODO.md`, "Plan follow-ups":

> - **Report late failures and unconfirmed outcomes of Stop, Restart, Rename, and session creation in the Notifications
>   bell.** Whenever Stop, Restart, Rename, or session creation (including Clone and **Restart with…**; consider folding
>   in terminal-tab open/close, which shares the same 20-second wait) fails after the 20-second reply bound or cannot be
>   confirmed because the connection dropped, post an entry in the Notifications bell naming the action, host, intended
>   session, and reason, and distinguishing a known failure from an unconfirmed outcome. Update their 20-second timeout
>   messages to point to Notifications and retire stale "still being carried out" lines on the session once settled.
>   Addresses `review_feedback_queue/late-restart-launch-failure-only-logged.md` and
>   `review_feedback_queue/timed-out-action-line-never-settles.md`. From plan `deletes-finish-or-say-why`.

The council record behind it, `product-council/decisions/2026-12-25-deletes-finish-or-say-why-review.md`, question 2,
gives the same scope and adds: "clear any stale 'still being carried out' line on the session once the outcome is
settled". It says of terminal tabs that they "would still log late failures unless also folded into that follow-up
(avoidable and small)". It is a council record, not a maintainer confirmation.

### 2. Maintainer decisions

How the work is run:

- No-workhorse mode, chosen explicitly.
- Each PR is reviewed by one fresh-context agent on `opus` at `high` effort with the general charter.
- No release note is needed for this work.
- Every spec update that follows from this plan is authorized, so the `### Must change` edits need no further approval.

The maintainer accepted all of these behaviors as proposed. Do not silently reverse them:

1. **Terminal tabs are included.** Opening and closing a tab share the same 20-second wait, the TODO invites it, and it
   closes a third review-queue item for one more small PR.
2. **A terminal tab that opens late is listed without switching to it or taking focus.** After 20 seconds the user has
   probably moved on (R-V4P1S). `late-new-terminal-result-not-shown.md` had suggested showing it.
3. **When a timed-out action fails late, the waiting line on the session clears and Notifications holds the reason.** A
   Rename dialog that is still open also shows it. `timed-out-action-line-never-settles.md` had suggested replacing the
   line with the failure.
4. **Only outcomes that arrive after the 20 seconds go to Notifications.** If the host's answer is lost sooner, the
   message appears where the user acted, as today. This settles how to read the TODO's "or cannot be confirmed because
   the connection dropped".
5. **The 20-second message says that Farhelm is still waiting for the host's answer**, because it cannot know that the
   host is still working.
6. **Closing a tab that turns out to be already gone adds nothing to Notifications.**
7. **Each failed launch gets its own entry**, so several on one host do not replace each other.
8. **Known gaps are accepted.** The waiting line can stay until the session's next action if the late notice could not
   be saved, or if the action succeeded while a filter hid the session. If the user repeats an action while the first is
   still outstanding, the line can clear early.

Later `## Decisions` entries, if any, win over anything in this file that they contradict.

### 3. Binding repository constraints

- The rules under "Spec compliance", `### Must honor`.
- The rules `delete-trash-and-bell-notices` landed. **This plan adds to that work and removes none of it.**
- `AGENTS.md` and the files it points to for the paths touched, among them `.agents/validation.md`,
  `.agents/test-evidence.md`, `.agents/test-authoring.md`, `review_feedback_queue/AGENTS.md` and `plans/AGENTS.md`.

### 4. The planner's implementation choices

Everything under "Implementation outline" that is not one of the above. The main ones, with their reasons:

- **One marker for the helm's own expired wait**, replacing the Replace-only one. The app may clear a timed-out action's
  line only while the helm is still waiting, so every such route has to say so the same way.
- **A per-action success value on the session's row.** Pushed session fields cannot show that a Restart of a live
  session succeeded.
- **One late-reporting helper in the helm.** Stop, Delete and Replace already repeat the same steps, and this plan would
  add up to five more copies.
- **Capture and recording inside `Operations`**, which all these actions already go through.
- **A second launcher banner** instead of a field on the existing one. Both can be up at once, and their button IDs come
  from the notice's debug text.

## Implementation outline

NOTE: Line numbers here are the planning baseline's (`b24bb245b`). They are hints for finding the code, not facts to
rely on. Before PR 1, re-read the code and the rules that `delete-trash-and-bell-notices` landed. Where the landed
wording or shape differs from what this file quotes, follow what landed.

### What exists already, to reuse

- The late notice pipeline for Delete and Replace (#6216): `LateProblem`, `LateAction` and `LateOutcome` in
  `crates/farhelm-proto/src/notices.rs`; `record_late_problem` in `crates/farhelm-helm/src/notices.rs`;
  `await_reply_or_expiry`, `retain_late_report` and `outcome_is_unconfirmed` in `crates/farhelm-helm/src/sessions.rs`;
  and `late_entry` in `crates/gui/farhelm-gui/src/rail_notices.rs`.
- A plain Stop's notice of tabs it could not close (#6714), which also moved the Stop route into the helm's ownership
  layer. Stop's late failures are still only logged.
- In the app: `Operations` and `Tone` (`operations.rs`), `outcome::pane_line`, `listing_proves_gone` (`session.rs`), and
  `environment::forget_settled_notices` as the precedent for a neutral line that ends when its work does.
- From the prerequisite: every Delete and Replace cleanup notice, timely replies included, is saved by its own helper
  before the reply. `LateReport::cleanup` is gone and `LateReport::problem` is required. A slow Delete of one session in
  an environment keeps a neutral notice.

### Bell entries

- Reuse `NoticeContent::LateDelete` and `kind = 'late_delete'`. There is no schema migration.
- PR 1 adds `LateAction::Restart`, `Rename` and `Create`. PR 3 adds `OpenTab` and `CloseTab`, so that PR 1 carries no
  variant nothing emits. Restart with… is `Restart`. New, Clone and a quick launch on an existing host are `Create`.
- `LateProblem` gains two optional fields, defaulted and omitted when absent:
  - `session_id` (PR 1): the **full public session reference** captured from the resolved entry, never the bare
    supervisor ID (R-VQKYV, R-C8037). It matches `OpKey::session` directly. `Create` leaves it out.
  - `tab_id` (PR 3): set for `CloseTab`, so that two timed-out closes in one session do not settle each other.
- Condition keys use the **bare** session ID, scoped by the row's host column, exactly as today:
  - session actions: `{action}-problem:{bare id}`;
  - `CloseTab`: `close-tab-problem:{bare id}:{tab_id}`;
  - `Create`: `create-problem:{uuid}`, one per attempt.
- `outcome_is_unconfirmed` stays as it is. It already returns true for `CreateUnanswered`, because
  `mark_unanswered_create` only ever wraps a `SupervisorTransportError`. `create_session` still attaches
  `advise_unanswered`'s advice before it builds the report.
- The intended session's name for a create is worked out before dispatch: a non-empty title, else the managed checkout's
  title, else its repository, else the folder's last component (or the home or root folder's own symbol), else "New
  session".
- A late Delete or a late tab close that answers `NotFound` posts nothing: the thing is gone, which is what the user
  asked for (R-W9PAV, maintainer decision 2026-12-24). **Only those two.** A late Restart, Rename or Stop of a session
  that is gone is a failure and posts one, and so does a Replace whose source was gone before its create (R-068V0).
- If saving the notice itself fails, the helm logs it, as today.

### One marker for "the helm's own 20 seconds ran out"

- **Replace** `HelmMarker::ReplaceReplyBound` with `HelmMarker::HostReplyBound`
  (`x-farhelm-reply-bound: helm-reply-bound`), its constants included, and register it in `HelmMarker::ALL`.
- Attach it only in the helper described next, never inside `await_reply_or_expiry`, which Stop and suspend, Suspend,
  Resume, trash, recipes and the host routes also use. `crates/gui/farhelm-gui/src/launcher/launch/wake.rs` relies on
  Resume's 504 having no markers.

| Route                                                                                                | Marker at the 20-second bound         |
| ---------------------------------------------------------------------------------------------------- | ------------------------------------- |
| Plain Stop, Restart, Restart with…, Rename, ordinary create, ordinary Delete, Replace, Replace with… | `HostReplyBound`                      |
| New terminal, close terminal tab (PR 3)                                                              | `HostReplyBound`                      |
| Environment-session Delete, whole-environment Delete                                                 | none                                  |
| Stop and suspend                                                                                     | `StopAndSuspendReplyBound`, unchanged |
| Suspend, Resume, trash, recipes, host routes                                                         | none                                  |
| A timely supervisor timeout, or a create whose answer was lost                                       | none (still 504)                      |

### One late-reporting helper in the helm

`stop_session`, `delete_session` and `replace_session` repeat the same oneshot, spawn, wait and retain steps. Factor
them into one helper in `sessions.rs`, and move Restart, Rename, create and (PR 3) both tab routes onto it. The helper:

1. runs the work on one helm-owned task, so that it outlasts a reply at the bound, and waits at most `HOST_REPLY_BOUND`
   (R-448M9 is edited to say so);
2. attaches `HostReplyBound` when the wait expires, unless the caller is an environment-session Delete;
3. when the work ends late, saves any `LateReport`, then records a late success (next section), then bumps the fleet
   feed.

Step 3 runs after the action's own cache update (R-86HKJ, R-TD4PH). `record_late_problem` bumps the feed itself. A
second bump is harmless, because a failure never touches the success value. The prerequisite's cleanup-notice save stays
inside the Delete and Replace work, before the reply, so moving those routes cannot lose a timely notice.

Remove `within_host_reply_bound`, which then has no production caller, and point its test in `ui_channel_tests.rs` at
the new helper. The shared `do_*` functions do not change, so agent requests keep their behavior (R-VZZNA, R-1QASV).

PR 3 moves `POST /api/sessions/{id}/tabs` and `DELETE /api/sessions/{id}/tabs/{tab_id}` into the router's ownership
layer. Without that, a window that disconnects before 20 seconds would drop the report.

**Message text.** `still_running_text` must not claim that the host is doing the work, since the link may be dead. The
shape is: the host did not answer within 20 seconds; Farhelm is still waiting for its answer; the session list will show
the result; if the action fails or can't be confirmed, Notifications will say why. The tab routes name the session's
tabs instead of the session list. Delete and Replace keep their sentence about a left-behind checkout, and Stop keeps
its sentence about tabs. The user-facing text review settles the exact words.

### How the app learns that a late action succeeded

Pushed session fields are not enough. A Restart of a live session can look identical before and after, and so can a
Rename to the same title or a Stop of an ended session. So the helm adds one signal:

- `SessionRow.late_successes: BTreeMap<LateAction, u64>`, defaulted and omitted when empty. It is held in helm memory
  only, keyed by host entry and session (R-MXQDN). The app reads it from the list, which also carries the open session
  outside the filter (R-4J40Y, `row_of` in `aggregate.rs`). `sessions::get_session` builds the same type and fills it in
  for consistency.
- It is **per action**, and set **only when the action succeeded late**. It covers Stop, Restart and Rename, plus
  `OpenTab` in PR 3.
- The value comes from one helm-wide increasing sequence, not a count per session. A value is therefore always higher
  than any the app saw before, even if the session's entry was dropped in between.
- A Stop that succeeds late but leaves tabs open records its success and also posts its existing notice.
- It is not used for Delete and Replace (the row goes away, which `listing_proves_gone` already detects), for a create
  (there is no session to hang it on), or for `CloseTab` (the tab leaving the row's tab list is exact, and tab work has
  its own key, R-RY5HT).

Failures and unconfirmed outcomes settle only through the pushed `LateProblem`. The helm pushes `Collection::Sessions`
before `Collection::Notices`, as separate frames. A signal on the row that also moved on failure would reach the Rename
dialog first and close it as if the rename had worked (R-0GZCQ, R-68T9A).

**Cleanup** (R-SDPP7, R-1A2AX, R-7GK73). Entries are dropped:

- in `forget_deleted_session`, the single tail of every confirmed Delete and Replace;
- for a whole host, at its two removal points in `manager.rs`, beside `ntfy.cancel_host`;
- for a whole host when `ConnectionManager::adopt` commits, since adoption purges that host's cached sessions;
- when a new value is recorded, for that host's **other** sessions which the helm no longer lists: neither in the
  session cache nor, on a host without an identity, in the connection manager's live list (R-2K9Y4, R-9X5HR, R-61YQM).
  With no listing recorded, nothing is dropped. **The value being recorded is never dropped.** This covers a session
  that some other client deleted, and bounds the map by the listed sessions.

A host without an identity has no cache, so checking the cache alone would drop each value as it was recorded.

One case is knowingly left out: a success that lands just after its host was removed or adopted can leave one small
entry in memory until the helm restarts. A check for it is not worth its code.

### Waiting lines in the app

Capture and recording live in `Operations`. No feature module repeats them. This makes the store itself read one marker,
which R-4NHYT is edited to say.

- `Tone::ReplyBound { action, seen, newest_notice }` stays `Copy`, with `seen: Option<u64>`. The action comes from one
  exhaustive method on `Work`.
- `Operations::start` samples the row's current value for that action and the newest notice ID before the request is
  sent. That covers an action that finishes just after 20 seconds, whose push can arrive before the 504 is handled.
  - A row that is present without a value counts as 0.
  - **If the store holds no row, `seen` is unknown.** A bulk action is still sent for a row that a filter has hidden
    (R-M9ES0, R-7VQSH), and that row may already carry an older value. The first value seen afterwards becomes the
    baseline and does not clear the line.
- `Operations::settle` records the tone only for a 504 that has `HostReplyBound`. Any other 504 stays a red failure.
- `Operations::skipped` treats `Tone::ReplyBound` like `Tone::Notice`: a bulk action that skips the session started
  nothing, so the waiting line stays and the reason appears beside it.
- The line uses neutral ink with no "failed" prefix, on the row, the header and the interrupted-session card, through
  `outcome::pane_line` (R-KJ5VF).
- `outcome::forget_settled`, called from `SessionList::settle` beside `environment::forget_settled_notices`, clears it
  when any of these holds:
  1. the row's value for that action is higher than a known `seen`;
  2. for Delete and Replace, `listing_proves_gone`;
  3. for `CloseTab`, the tab is no longer in the row's tab list;
  4. a `LateProblem` for the same session and action (and tab, for `CloseTab`) has an ID above `newest_notice`.
- A late failure **clears** the line, and Notifications holds the reason. The same goes for bulk rows and tab lines.
- `stop.rs`, `restart.rs` and `delete.rs` need no code for this. `replace.rs` only changes the marker's name.
  `delete::timed_out` is separate state and keeps working (R-6B2BH).

**Accepted gaps**, all stated in the rules and all narrower than today, when the line always stays:

- If the helm could not save the late notice, the line stays until the session's next operation or a reset.
- If the action succeeded while the window did not hold the session's row, the same.
- If the user repeats an action while the first is still outstanding, the first one's late result can clear the second
  one's line early. The second's own failure still reaches Notifications. Rename is protected from closing wrongly by
  its title check, below.

### Rename dialog

- On a 504 with `HostReplyBound` the dialog stays open with the draft and the waiting message in neutral ink. It
  remembers the submitted title, its baselines (with the unknown case above) and `DraftInput::edit_revision()`.
- The rename counts as succeeded only when its own value moved **and** the row's title equals the submitted title. The
  dialog then closes if the draft is unedited since the save. Otherwise only the waiting message goes.
- If the value moved but the title differs, only the waiting message goes. An earlier overlapping rename, or a later one
  from elsewhere, explains that.
- A matching late failure or unconfirmed outcome replaces the waiting message with the reason. The dialog never closes
  on one.
- A title that already matched, or some other action settling, therefore never closes it.

### Launcher

- **Restart with…:** `may_still_start` becomes `refusal.has(HostReplyBound)`. A timely supervisor timeout has no marker,
  has already ended, and must keep "Restart error." (R-Q8HQG). This is the plan's reading, following the 2026-12-24
  decision that every message is true, and PR 2 makes the rule say it.
- **New, Clone, Replace with…:** marked and unmarked 504s both still mean "may still start".
- **The banner for a user who moved on:** `Notice::LaunchMayStillStart` stays as it is, for an answer lost in time. A
  second kind without data, `Notice::LaunchStillWaiting`, serves a 504 with `HostReplyBound`, and only it points to
  Notifications. Its words must also be true for a restart. A create whose answer was lost in time has ended and will
  never post there.
- The new kind joins every exhaustive match and the fixed lists: `withdraw_idle_notices`, `main_view.rs` (`is_banner`
  and the Open launcher banner), and the hand-written lists in `main_view_tests.rs` and `environment_launch_tests.rs`.
  Each banner then opens the newest form behind it and goes when none is left (R-G2CDR).
- Both banners can be up together. Two kinds get two button IDs from the existing code, and
  `notice-open-launcher-LaunchMayStillStart` keeps its name.
- Restart with… and Replace with… get the source row's neutral line from `Operations`, with no launcher code.

### Terminal tabs

- **New terminal** files under the session's key. Its line clears on `OpenTab`'s value or its notice, or on the
  session's next operation like any other. A tab that opens late is listed without switching to it or taking focus.
  `pointer_open_unresolved` stays (R-Z8SP5).
- **Close tab** at the bound shows a neutral line under the strip (R-GJ3JZ). `close_tab` skips `remember_refused_close`
  and `Notice::TabCloseRefused` when the refusal has `HostReplyBound`, since the close is still going. Timely refusals
  keep today's behavior.

### Overlaps with other plans

`shell-tab-numbers-guard-and-wording` also touches the tab strip's refusal lines, and
`menu-escape-focus-and-waiting-forms` also touches the app's `notices.rs`. Neither is a dependency. The landing
monitor's rebase deals with them.

## PR stack

Use the `jjstack` skill for one linear stack of three PRs, per "PR discipline" below. Each PR carries its own spec
edits, manifest entries, history lines, comment repairs and tests.

### PR 1: `fix(sessions): report late session-action failures in Notifications`

Bookmark `plan/late-action-bell-notifications/01-late-failure-notices`.

- Proto: the new `LateAction` variants, `LateProblem.session_id`, `HostReplyBound` in place of `ReplaceReplyBound`, and
  `SessionRow.late_successes`.
- Helm: the shared helper, with Restart, Rename and create plus Stop, Delete and Replace on it; the success values and
  their cleanup; the message text.
- App: bell titles for the new actions, and the marker's new name in `replace.rs`.
- Create this plan's one changelog fragment.
- Narrow `review_feedback_queue/late-restart-launch-failure-only-logged.md` and its `INDEX.md` line to terminal tabs,
  which are what remains of it.

On its own this PR leaves the 20-second line red and lasting, as today, but its words are true.

Expected files: `crates/farhelm-proto/src/notices.rs`, `http.rs` and `ui_channel.rs`;
`crates/farhelm-helm/src/sessions.rs`, `sessions_tests.rs`, `notices.rs`, `aggregate.rs`, `manager.rs`, `lib.rs`,
`ui_channel_tests.rs` and `http_contract_tests.rs`; `crates/gui/farhelm-gui/src/rail_notices.rs`,
`session_list/replace.rs`, `session_list/lifecycle_tests.rs` and `launcher/launch_tests.rs`; the test and helper code
that builds a `SessionRow` field by field (`crates/farhelm-helm-client/src/collections.rs` among it); and the spec files
listed for PR 1.

### PR 2: `fix(gui): clear timed-out session action lines once they settle`

Bookmark `plan/late-action-bell-notifications/02-waiting-lines`.

- `Tone::ReplyBound`, `skipped`, `forget_settled`, the Rename dialog, and the launcher's prefix and second banner.
- Edit PR 1's changelog fragment to cover it.
- Remove `review_feedback_queue/timed-out-action-line-never-settles.md` and its `INDEX.md` line.

Expected files: `crates/gui/farhelm-gui/src/operations.rs`, `operations_tests.rs`, `notices.rs`, `main_view.rs`,
`main_view_tests.rs`, `session_list.rs`, `session_list/outcome.rs`, `session_list/rename.rs`,
`session_list/rename/tests.rs`, `session_list/lifecycle_tests.rs`, `session_list/bulk_tests.rs`, `launcher/launch.rs`,
`launcher/launch_tests.rs`, `launcher/restart_with_tests.rs`, `launcher/replace_with_tests.rs` and
`launcher/environment_launch_tests.rs`; and the spec files listed for PR 2.

### PR 3: `fix: report late terminal-tab failures in Notifications`

Bookmark `plan/late-action-bell-notifications/03-terminal-tabs`.

- Both tab routes in the ownership layer and on the helper, `OpenTab`, `CloseTab`, `tab_id`, and the tab strip.
- Edit PR 1's changelog fragment to cover it.
- **As the last code PR, remove the covered entry from `TODO.md`** ("Report late failures and unconfirmed outcomes of
  Stop, Restart, Rename, and session creation in the Notifications bell").
- Remove `review_feedback_queue/late-restart-launch-failure-only-logged.md` (narrowed in PR 1) and
  `review_feedback_queue/late-new-terminal-result-not-shown.md`, with their `INDEX.md` lines.

Expected files: `crates/farhelm-proto/src/notices.rs`; `crates/farhelm-helm/src/lib.rs`, `sessions.rs`,
`sessions_tests.rs` and `ui_channel_tests.rs`; `crates/gui/farhelm-gui/src/rail_notices.rs`, `operations.rs`,
`session_list/outcome.rs`, `terminal/set.rs` and `terminal/set/tests.rs`; `TODO.md`; `review_feedback_queue/`; and the
spec files listed for PR 3.

None of the three queue items had a `TRIAGE_OUTCOMES.md` entry at planning. If one has appeared, graduate it as
`review_feedback_queue/AGENTS.md`, "Lifecycle", says. Three other queued files cite the removed ones
(`slow-launch-warning-outlives-success.md`, `action-error-line-cannot-be-dismissed.md` and
`failed-restart-hides-stopped-agent.md`). When a PR removes a cited file, repair the pointer and leave the finding as it
is.

### Comments that become untrue, fixed in the same PR

Cite the owning rule IDs (R-JEEEJ, R-068V0, R-WCVME, R-4NHYT) rather than restating them.

| PR | Where                                                                                                                                                                       | Problem                                                                       |
| -- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------- |
| 1  | `sessions.rs`: `HOST_REPLY_BOUND`, `log_late_failure`, `stop_session`, `create_session`, `still_running_text`, `LateReport`, `outcome_is_unconfirmed`, `retain_late_report` | Name only Delete, Replace and plain Stop, or say what happens only on success |
| 1  | `sessions.rs`: `within_host_reply_bound_saying`                                                                                                                             | Links to the removed `within_host_reply_bound`                                |
| 1  | helm `notices.rs`: `record_late_problem`                                                                                                                                    | "Each action on a session has one such notice" is false for creates           |
| 1  | proto `notices.rs`: `LateProblem`, `LateAction`, `LateDelete`                                                                                                               | Name only the old actions                                                     |
| 1  | proto `http.rs` (about 166-170) and `ui_channel.rs` (about 308-311)                                                                                                         | Replace-only constants and marker docs                                        |
| 1  | `ui_channel_tests.rs` (about 1360)                                                                                                                                          | Describes the removed helper                                                  |
| 1  | GUI `launcher/launch_tests.rs` (about 731-736)                                                                                                                              | `TIMED_OUT` cites the removed helper and copies its old words                 |
| 1  | GUI `rail_notices.rs` (about 701-705 and 724-726)                                                                                                                           | Name only the old actions                                                     |
| 2  | GUI `session_list/outcome.rs`, module docs                                                                                                                                  | When a line goes, what is neutral, which lines a skip keeps                   |
| 2  | GUI `operations.rs`: module docs, `Tone`, `start`, `skipped`, `bulk_skip`                                                                                                   | The completion attaches all metadata; when a failure goes                     |
| 3  | GUI `terminal/set.rs` (about 3167)                                                                                                                                          | Close's refusals                                                              |
| 3  | helm `lib.rs` (about 1031); `sessions.rs`: `await_host_reply`                                                                                                               | Tabs have no follow-through and stay cancellable                              |

### Tests

Helm, in PR 1 (the tab cases in PR 3):

- For each action, a late failure and a late lost answer each post one entry with the right outcome, host, session and
  reason. A timely failure posts none, and neither does a timely lost answer (a create and a Restart).
- A late Restart of a session that is gone posts a failure.
- A window that disconnects before 20 seconds still gets exactly one entry.
- A timely Delete that leaves a checkout still saves its cleanup notice once Delete is on the shared helper. Keep the
  prerequisite's test for this.
- The marker is present or absent as every row of the marker table says, including environment-session Delete and
  Resume.
- `LateProblem.session_id` is the full reference.
- Two late failed creates on one host leave two entries. Cover the name fallback order.
- A success value moves on late success only, for that action only, and shows in both the list and the single-session
  read. It is dropped on Delete, Replace, host removal, adoption, and when the session has left the listing.
- **A late success on a host without an identity reaches its row.**
- A late close of a tab that is already gone posts nothing. A tab open whose caller leaves early still finishes and
  reports.

App, in PR 2 (the tab cases in PR 3):

- A marked 504 is neutral without a prefix. An unmarked 504 is red.
- The line clears on late success, including a live-to-live Restart, and on a late failure or unconfirmed notice. It
  clears when the push arrives before the 504.
- An older notice, another action's value and another session's notice do not clear it.
- **A queued bulk Stop of a hidden session with an older Stop value keeps its line when the row returns.** Its late
  notice, or a later value, then clears it.
- **A bulk Stop that skips a session with a waiting line keeps the line and shows the reason beside it.**
- A timed-out bulk Stop row clears once its failure is in Notifications.
- Rename stays open when the row is pushed before the failure notice, when an unrelated Stop settles, and on an
  unrelated push after a same-title save. It shows a late failure's reason, closes on success when unedited, and keeps
  an edited draft.
- Restart with…: an unmarked 504 keeps "Restart error." and a marked one drops it.
- The banner names Notifications only for a marked 504. With both banners up, each opens its own form, and each is
  withdrawn when no form is left behind it.
- Two timed-out tab closes, and a tab close beside a session action, settle independently. A marked close posts no
  window notice. A close whose window was reset before the bound and which then fails posts one bell entry and no window
  notice. A tab that opens late takes no focus.

Add each new test to the `enforced_by` of the rule it proves. In particular: the marker table for R-JEEEJ and R-YFS7C,
the disconnect test for R-2N7QS, and the marked and unmarked 504 tests for R-Q8HQG and the new Restart rule.

## The checkout

This goal runs inside a checkout of the GitHub repository `scode/farhelm`. The checkout is the nearest Git worktree or
jj workspace containing the session's working directory (a `.git` file counts as well as a `.git` directory). It is the
innermost one. Never try an enclosing checkout after the nearest one fails the check.

Your first action is to confirm that the nearest checkout has a remote pointing at `scode/farhelm`, comparing host,
owner and name (SSH and HTTPS URLs for the same repository match, with or without `.git`). If it does not, stop before
the resume protocol, write nothing, the log included, and report that the goal has to be started from a checkout of the
project.

Every project path in this file is relative to that checkout's root. This file records nothing about the planning
checkout's state for the run to rely on. Read the current state yourself.

## Resume protocol

The working log is `log.md` in the plan's record, `plan/late-action-bell-notifications`. Right after the checkout check
(and, in the planning system, after winning the claim), run
`cargo xtask records path plan/late-action-bell-notifications` from the checkout root. It prints the record's directory.
Invoke the `agent-resumeable` skill with the absolute path of `log.md` there. `plans/.agents/outside-files.md` says how
the record is kept, what goes in its `notes/`, and when it is pushed. Never create a log beside the checkout.

- If the log already holds earlier work on this plan, or the plan has open PRs, this is a resume. Read the whole log and
  carry on from where it stops, after checking it against reality: the VCS state, the open
  `plan/late-action-bell-notifications/*` PRs, and this file's `## Decisions`. Do the resume check of
  `plans/.agents/executing.md`, "Executing one plan", step 7. GitHub is authoritative for what was pushed.
- Otherwise it is a fresh start. An entry that only opens your own claim does not make it a resume.

## Execution mode: no-workhorse

The maintainer chose this mode explicitly.

- Send no unit of your own decomposition to a weaker model or to a lower effort than your own.
- Do not invoke, load or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If galaxy-brain is already
  active, this is the maintainer's instruction to stop it.
- Sub-agents at your own model and effort are fine. Consider them when they are likely to finish sooner without costing
  quality. Whether to use them is your call. Agents that might conflict can run in separate worktrees or jj workspaces,
  placed per `.agents/machine.md`, whose results you merge back. You own the stack and every PR.
- Launch sub-agents natively, or through `scode-harness-shellout` when the model you need is not available as a native
  sub-agent.

These sub-agents are required by `plans/AGENTS.md`, "Sub-agents this file requires", and are exempt from the rule
against delegating to another model or effort:

- the resume check;
- the cold read of a Blocked question, and the cold read of the report;
- the spec-compliance review, per PR where it applies and on the whole stack;
- the final user-facing text review, which runs on the model and harness `.agents/user-facing-text-review.md` fixes.

The review gate also keeps the model and effort it demands below. Scope reassessment runs at your own model and effort.

## Resource watchdog

This is mandatory. Unattended runs leave build output and temporary directories behind, and a full disk or an
out-of-memory kill ends a run with no signal. Start the watchdog right after the resume protocol and before the first
delegation or heavy build, on a fresh start and on a resume alike, and act when memory or disk runs short. Do not write
one of your own.

**The script** is `scripts/watchdog`, bundled with the `scode-build-goal` skill, next to its `SKILL.md`. Find the
skill's directory through your harness when the run starts, and resolve symlinks with `realpath`. Using this script does
not start that skill's planning flow. Its module docs describe each subcommand's output.

**The status file** is `farhelm-plan-late-action-bell-notifications-watchdog.json` in the parent directory of the
executing checkout, derived the way that skill's "Placing the files" section derives it. It never goes in the record's
directory.

**What it watches.** Pass each of these to `sample` as `--path`: the root of the checkout, the home directory, the
system temporary directory, the directory holding the status file, your own scratch directory, and any worktree or build
directory you later create on another filesystem (restart the sampler with it added). The interval is 60 seconds. Keep
the script's default alert levels: a filesystem under 5 GiB free (or under a quarter of its size, for one smaller than
20 GiB), or under 10% free while also under 20 GiB; memory, including any cgroup limit, under 10% available while also
under 4 GiB. It reports a shortage once, again each time the resource loses another quarter, and once on recovery.

**Claude Code.** Run `watchdog observe --status <file>` under the Monitor tool, and
`watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum timeout (30 minutes).
Every line either prints is a notification, and a quiet sample prints nothing. The observer reports `STALE` once the
status file is two sample intervals old, which catches a sampler that hangs without exiting. Keep the two in step:
whenever either is re-armed or restarted, stop the other and arm both again, observer first, then run `check`. An expiry
notice is routine. A monitor exit is a monitoring failure.

**Codex.** Arm the observer, `watchdog observe --status <file> --exit-on-event`, and then the sampler with the same
arguments as above, as two separate runs through the `skillette-codex-wake-on-exit` mechanism (load the `skillette`
skill and follow that entry). Then run `check` and keep working. The observer goes first because it relays only events
recorded after it started. The sampler never exits on purpose, so its run wakes the session only if it dies. The
observer exits with status 10, printing the event, on the first event recorded after it started or on a heartbeat going
stale. On that callback, acknowledge it and arm a fresh observer. After a `STALE`, also stop the hung sampler with
`wake-on-exit stop`, act on any alert in that run's `stdout.log`, and arm a new one. Then run `check` and act. Stop your
own runs only through their handles. The wake-up arrives when the current turn ends, and only in an interactive session
with a connected client. A `codex exec` session uses the fallback.

**Fallback.** When the harness has neither mechanism, or the mechanism fails verification, say so in the log, run the
sampler as a plain background process, and rely on `check` before launches and at boundaries. Do not poll the status
file on a timer, do not lengthen the interval to save turns, and do not count a process-exit notification as delivering
alerts from a sampler that is still running. Without `deno` there is no watchdog at all, which counts as a dead monitor:
new workload launches stay paused.

**Verification.** In each session, before starting the real monitors, prove the mechanism on new throwaway status files
in your scratch directory with `--interval 5`, run the same way as the real ones. A sampler run with `--synthetic-alert`
delivers an `ALERT`. A sampler killed through the `pid` in its status file is reported as an exit. A sampler run with
`--stall-after 2`, watched by its own observer armed first, produces `STALE` within two sample intervals of the sample
it missed. In Codex these callbacks arrive at turn ends. Stop the throwaway runs afterwards.

**Acting on it.** Run `watchdog check --status <file>` before every new workload launch, batched with other checks you
need, and at natural boundaries (a delegate returning, a PR finished, a handoff).

- A shortage (an `ALERT` or `WORSE` line, or `check` reporting a resource short) is an instruction to act. Stop
  launching delegates, remove finished worktrees and build caches this run owns, wait for or kill the delegate of yours
  most likely responsible, and resume launches only once `check` passes. Never touch what another agent owns
  (`AGENTS.md`, "Sharing the machine with other agents").
- A monitoring failure (a `STALE` or `ERROR` line, a monitor exit, or `check` failing on heartbeat age or an unreadable
  source) pauses new launches until monitoring is restored and `check` passes. Restart a dead or hung sampler, after
  stopping a hung one through its Monitor, its wake-on-exit run, or the `pid` in the status file, so that two never
  write the same status file. If a sampler dies again before writing a sample, or a source stays unreadable after a
  restart, log it as a blocker and do not retry before the next natural boundary. Launches stay paused.
- A `RECOVERED` or `FRESH` line needs nothing beyond that `check`.
- When nothing this run owns can free enough, or monitoring cannot be restored, and the work cannot go on without new
  launches, log the blocker and give the claim back as `plans/.agents/executing.md`, "Executing one plan", describes
  after step 12. That is a machine problem, not a question for a `## Blocked` section.

**Lifecycle.** Record in the log the monitor handles (Monitor task IDs, or wake-on-exit run IDs and directories), the
status and watched paths, and the delivery mechanism. Carry the watchdog's running state in every handoff note. When the
status file's heartbeat is still fresh at the start of a session, an earlier session's monitors are still running: stop
them through the handles the log records where that works, otherwise kill the `pid` the status file names, before
starting your own. Ignore callbacks from runs this session did not arm. A resumed session runs `check` before its first
launch, because the sampler does not repeat an alert it already delivered. Stop the monitors you own (`TaskStop`, or
`wake-on-exit stop`) when the plan closes.

## PR discipline

- Build one linear stack with the `jjstack` skill, one commit and one PR per change, on bookmarks named
  `plan/late-action-bell-notifications/<nn>-<short-name>`.
- The base is `main@origin` as `plans/.agents/executing.md`, "Executing one plan", step 6 sets it up, or this plan's own
  open PRs on a resume. It is never another plan's PRs. Once it is set, stay on it: do not rebase onto `main@origin`
  between PRs or before delivery, even when main moves. The landing monitor does that rebase.
- PRs are drafts. Never mark one ready and never merge one.
- Keep PRs bite-sized without churn. Code added in one PR and deleted in a later one means that the stack has the wrong
  shape. Restructure the PR that needs correcting instead of adding a correction on top. That applies to all of this
  plan's open PRs, including ones an earlier run built.
- Never edit anything under `plans/`. Never edit `website/src/content/docs/` or `scripts/docs-shots/`. The one docs-page
  exception, `custom-agent-contract.md`, does not apply here, because the custom-agent contract does not change. If a
  subtle gotcha would be easy to miss from the diff and the specs, leave a short factual pointer in
  `website/docs-notes.d/`.
- For commit messages and PR titles follow `AGENTS.md`, "Conventional Commits". For the fragment follow `AGENTS.md`,
  "Changelog fragments": PR 1 creates one and PRs 2 and 3 edit it. The answer under "Release note" does not replace it.
- For choosing, running and reporting checks follow `AGENTS.md`, "Tests and validation", and the files it names. When a
  rendered golden scene changes on purpose, update the goldens as `plans/AGENTS.md`, "Trivial fixes go in the work, not
  the report", says.
- Before every push of a plan bookmark, do what `plans/.agents/executing.md`, "Executing one plan", step 9 says.

## Review gate

This is an explicit demand: before finishing any PR, have its changes reviewed by **one fresh-context agent on `opus` at
`high` effort**, carrying the charter below. It runs no skill, it is not a swarm, and no other model or effort stands in
for it. Launch it natively, or through `scode-harness-shellout`, which owns the launch mechanics. Fresh context means a
sub-agent or shelled-out session that starts with none of your conversation.

The prompt carries the charter in full, plus the root of the checkout you run in, the commit range or bookmark to
review, the acceptance criteria and the parts of this file that belong to the PR, and the file the findings go to. For
changes to tests or their fixtures it also carries the full text of `.agents/test-authoring.md`, as `AGENTS.md`, "Tests
and validation", requires. The charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Address what it finds before moving on. Finish this gate before launching the spec-compliance review for the same PR, so
that code fixes do not invalidate a finished spec review.

## Scope reassessment

Before implementing a substantial departure from the implementation outline, get a fresh-context review of it at your
own model and effort. A new parser, registry, recovery protocol or compatibility layer can signal such a departure. So
can a new mechanism that does the job of an existing one, or a generalization the outline did not plan. These are
examples, not a blacklist. Repeated corrective reviews of the same component also call for reassessing whether it is
needed at all, before another round of repairs.

Give the reviewer the TODO entry and the maintainer's decisions, the outline, the current diff, and the proposed
departure: what changed, why it is necessary, and which simpler alternative was ruled out. Name the private findings
file in the prompt. The charter, in full:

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

Reuse a review or delegation checkpoint that can already answer this question rather than scheduling periodic reviews or
reviewing every helper. A close reuse-versus-duplication call that planning did not foresee is a routine fork when every
option stays within the agreed scope: decide it after the reassessment and log it as DECISION.

Give any sub-agent a bounded unit within the outline. A new mechanism the outline does not have is outside its task. If
it finds one is needed, it leaves that part unbuilt and says so in its report, with its checks and unfinished work
stated honestly.

## Decisions during the run

Log major design decisions in the working log as they happen, with a scannable DECISION label and the alternatives
considered, especially ones that could reasonably have gone another way. The maintainer will ask for them later.

**Never ask the maintainer anything in conversation.** Nobody is watching it. That covers direct questions, the
harness's question tool, plan-mode or approval prompts you could choose to raise, an offer to do something more, a menu
of next steps, and a turn that ends waiting for a confirmation. Every fork goes one of two ways:

- **You decide it and log it.** Resolve routine implementation forks within the agreed scope, taking the option that
  best fits this file, its `## Decisions` and the specs. Drop planner-invented machinery that turns out to be
  unnecessary when the requested behavior and the repository's constraints still hold.
- **It is a block.** A material scope expansion, a weakened guarantee or an omitted required behavior needs a fallback
  agreed in this file or the maintainer's decision, and so does a rule change under "Spec compliance" that needs the
  maintainer. Finish the independent authorized work, then block as `plans/.agents/executing.md`, "Executing one plan",
  step 10 describes. A review finding or a log entry is not authorization, and completion is never claimed while such a
  decision is open.

Things the maintainer should know, optional ideas and possible follow-ups go into the report as statements. They are
never a reason to stop.

Fallbacks agreed at planning:

- Where the prerequisite landed different wording or a different shape, follow what landed and add this plan's actions
  to it.
- The three accepted gaps under "Waiting lines in the app" may stay. Do not build machinery to close them.
- If the maintainer reduces the scope in a `## Decisions` entry, remove the excluded code, rule edits and checks rather
  than keeping them as latent requirements.

## Done criterion

The goal is achieved when every PR of the stack exists as an open draft and has passed its review gate, the stack
together meets the acceptance criteria, and the latest `## Decisions` entry, if there is one, is satisfied. Merging is
not part of it. The whole-stack reviews and delivering the report are the executor's closing steps
(`plans/.agents/executing.md`, "Executing one plan", steps 11 and 12).

## Spec compliance

This section records the planning review's joined lists. The executor runs the spec-compliance review
(`.agents/spec-compliance-review.md`) as `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, says. All
three PRs edit spec files, so each gets the step 8 review. `.agents/spec-compliance-review.md`, "Repeating a review",
alone decides whether anything is reviewed again. Verified local text and spec corrections do not restart ordinary code
review, scope reassessment or unaffected runtime checks.

The maintainer authorized every spec update that follows from this plan, so the edits below are covered. A rule change
that is **not** listed here and that needs the maintainer (`.agents/spec-compliance-review.md`, "Rules that need the
maintainer") is a block. Any other unlisted edit is made in the same work and reviewed on its merits.

### Must honor

**Root**

- R-0GZCQ: every late failure surfaces, and Rename never closes on a failed or unsettled rename.
- R-S6GA7, R-CWTPV: every route that reports late runs on helm-owned work, tab routes included.
- R-SDPP7, R-1A2AX: the success values are cleaned up as the outline says.
- R-R73TB, R-KT45S, R-7NVTN, R-CH45P: classify from typed causes; supervisor text never steers the app; no start-up
  sweep or lock.
- R-Y8JWQ: nothing is added to the supervisor protocol.
- R-KJ5VF, R-BN9KY, R-2N1JJ, R-CZJE4: one state on every surface; host text bounded and escaped; slow hosts block no
  others.
- R-F64VS, R-4DGJ9: overridden and extended maintainer decisions are recorded, and related rules reconciled.

**Product parts**

- Identity, full session references bound to the captured entry: R-VQKYV, R-C8037, R-AF06S, R-CDXWB, R-CD77R, R-B37QE,
  R-E8PAW, R-MBYYR, R-RZCKS, R-YKTKW, R-KNJ10.
- Notifications: R-MQG5A, R-ZHGRB, R-HN20X, R-K4XZ4, R-91YA1, R-Q48J6, R-BBQ36, R-GSDNM, R-FVDZW.
- Lifecycle: R-PHXYW (the guarantee is kept; only a cross-reference is added), R-W077Z, R-SPGRC, R-SA17S, R-4WWSV,
  R-5ET5A, R-FZD2N, R-2PHC8, R-DEXZZ, R-5EYGS, R-NJQ00, R-RZT7J, R-WPQ75, R-19H3A.
- Delete, as the prerequisite leaves it, timely cleanup notices included: R-74JV4, R-CP3RF, R-3SVK0, R-BBMQG, R-FN8KY,
  R-5ZTSZ, R-GDF5Z, R-1N89H.
- Creation: R-Q8HQG (its guarantees; only its detail changes), R-EZ7S8, R-WN0VK, R-158VX, R-0WZW2, R-VQ08N, R-DEQC2,
  R-2DHS2, R-H5ZXN.
- Restart: R-N3XXK, R-KZ016, R-2TAFE, R-RS0C3, R-75ND8, R-3XDE5, R-9H18Q, R-C5FE4.
- Terminal tabs: R-Z8SP5, R-Y7VXX, R-1TMAS, R-X6VMT, R-F9MX6, R-GWJA3, R-453WA, R-XEHXG, R-M0DN7, R-YDVED.
- Launcher and quick launch: R-1ZYR9, R-G2CDR (both banners open and withdraw the right form), R-80E9X, R-AVZ5E,
  R-S5F31, R-0762X, R-ETMN8, R-X9EF2, R-E733N, R-VQZWW, R-C6E1B, R-9DXX9, R-PZA4M, R-KYPFG, R-T99SW, R-H7CQF, R-0S4WZ,
  R-DA72H, R-12PKE, R-ATB8Q, R-29D8Z, R-GSGD4, R-57DWE.
- Session list and view: R-Q4DVY, R-JB2D0, R-Y9ZAR, R-E517W, R-YRP81, R-7VQSH (a queued row that a filter hides is still
  sent), R-KS7NC, R-RY01J, R-EQEC0, R-PC5WR, R-6B2BH, R-81NFE, R-GBEB2, R-H7K1G.
- Connection and waits (no per-request timer, no retry, nothing tracked by the window across a reset, no list read that
  waits on a host): R-97RYH, R-E830M, R-YDC47, R-J5DDH, R-E2H8W, R-PT9X1, R-SWM7Z, R-KD04V, R-8BYNK, R-G9KB0, R-XRNS6,
  R-N7GHQ, R-1QVQG, R-AHFM9, R-R9RPJ, R-09A25, R-AJH9F, R-EMX7P, R-V1P6N.
- Focus and security (the neutral line is exposed as text, and only the header's copy is announced): R-V4P1S, R-JEQ5E,
  R-DJG9G, R-RBT5F, R-R6TZG, R-AMCX3, R-07RYQ.
- Environments: R-1CJK0, R-6T8VQ, R-9DAVH, R-4S0RT, R-KND66, R-QNYE5, R-CCZG5, R-J29DE, R-19PR4, R-HH78C, R-XZHA5,
  R-SQRNA.
- Durability and cleanup: R-X1JQC, R-14F9Q, R-3YWFV, R-FZ8NX, R-7J8AC, R-W79B6, R-A2RY0. `SHARED/running-sessions.md`
  and `crates/terminal-host/SPEC.md` stay untouched.

**Helm modules**

- `farhelm-helm`: R-97TAW, R-6667Z, R-MBRDM, R-JC44E, R-FECK4, R-2SENP, R-Q2CWP, R-WFG7C, R-T9M0P, R-08Y9D, R-ZAP99,
  R-VZZNA, R-3FF5Q, R-CMWST.
- `sessions`: R-WBB7X, R-APG16, R-85V5V, R-D3VHJ, R-86HKJ, R-TD4PH, R-B6P9Y, R-CP674, R-B2QVC, R-RQXKQ, R-58387,
  R-Y7NHS, R-2ET33, R-43TD4.
- `session_list` (success values work without a cache and are keyed by host entry and session): R-2K9Y4, R-9X5HR,
  R-61YQM, R-KN8H1, R-K13E4, R-44NN4, R-DS2K6, R-GR6H6, R-7P4ZT, R-MXQDN.
- `environment` (none of these routes gets `HostReplyBound`): R-8SEYK, R-F4FQM, R-3575J, R-6EA17, R-E0MQN, R-BN33Z,
  R-H0WDZ, R-MGMZY, R-5T0NE, R-WC0FH, R-74FT7, R-0NTQR.
- `manager`: R-7GK73, R-H1NR7, R-Z06T2, R-MBSGY, R-B3258.
- `notices` and `store`: R-JHPB3, R-DEVQF, R-GFYXA, R-87XKZ, R-809DX, R-WK3VG, R-YDKKK.
- `ui_channel`, proto and agent requests: R-G39MG, R-K9Q1A, R-9V3WW, R-EH422, R-DZ3NE, R-YAEY1, R-6XCCZ, R-HV1DK,
  R-SHJD9, R-ZE775, R-4J40Y, R-898GY, R-5MTN3, R-GHG95, R-BHMV9, R-62WE3, R-9972H, R-KC3RE, R-1QASV, R-MTH87.

**App modules**

- `store`: R-RY5HT, R-68T9A, R-JXQ38, R-PFA82, R-XC6EG, R-J76YW, R-H800G, R-PQZHY, R-1ASHS, R-6HJWY, R-TS3PM, R-1ZM6T,
  R-51X61, R-67WK1, R-QDXYX, R-XMES4, R-7P3DR, R-SFGWP, R-V608W, R-JT80P.
- `session_list`, `session_pane` and `launcher/launch`: R-P529B, R-VFSWX, R-77RVK, R-08Z5Q, R-M9ES0, R-5939G, R-M29V6,
  R-GR8HA, R-A8JR4, R-CA47T, R-BQP53, R-QH0VN.
- `layers`, `focus`, `components` and `terminal`: R-48FS7, R-M97AP, R-V5WP6, R-53H0K, R-HNHN8, R-85PA5, R-J9MZ8,
  R-3K871, R-DBKX9, R-57V6P, R-V4D20, R-895Y0, R-60DWB, R-7KPFS, R-BHA03, R-N9C6S, R-ZXHK1, R-GJ3JZ.
- Workspace code rules: R-C3KTG, R-07KG1, R-WKWRY, R-4K6V3, R-8MRC4, R-G645K, R-6A4K7, R-RQX27.

### Must change

None of these weakens a security rule or changes a cross-cutting principle. Each entry is marked:

- **confirmed**: it records behavior the maintainer accepted as a stated default ("Maintainer decisions" above). The
  behavior was confirmed. The exact wording was not confirmed word for word, but is covered by the authorization.
- **routine**: it follows directly from the settled behavior and is covered by the same authorization.

New rules get their IDs when they are written. Until then this file calls them:

| Placeholder | Rule                                                     |
| ----------- | -------------------------------------------------------- |
| `R-LATE`    | late-action notices, `CONTRACT/notifications-notices.md` |
| `R-CREATE`  | late creates, `CONTRACT/session-creation.md`             |
| `R-RESTART` | a slow Restart, `CONTRACT/sessions-restart.md`           |
| `R-TAB`     | a slow New terminal, `CONTRACT/terminal-tabs.md`         |
| `R-ROW`     | the row's late-success values, helm `session_list`       |
| `R-WAIT`    | the waiting line, GUI `session_list`                     |

A placeholder never reaches the repository. Put the minted ID in its place in every text below. A citation of a rule
that a later PR adds goes in that later PR.

**Every edit is made on top of the text that `delete-trash-and-bell-notices` landed.** It adds actions and removes
nothing that text promises about cleanup notices, environment Deletes, or what reading a notice resolves. The current
texts below are the planning baseline's, before that plan. Where a proposed text already contains that plan's words, it
is deliberate.

#### PR 1

**`R-LATE`, new, in `CONTRACT/notifications-notices.md` (confirmed).** Also add "late-action notices" to the file's
`scope`.

- Current: no current rule.
- New summary: If a user's Stop, Restart (including Restart with…), Rename, session creation (including Clone), Delete
  or Replace is still unanswered at the 20-second host reply bound and then fails, cannot be confirmed, or (for Stop)
  leaves a tab it could not close, an entry in the rail's Notifications bell names the action, host, intended session
  and reason. It tells a known failure, an unconfirmed outcome and a partial result apart. Reading it resolves it.
  Cleanup notices of Delete and Replace are separate entries (detail).
- New detail: A reply that comes in time carries its own text where the user acted and adds no such entry, also when it
  says that the outcome could not be confirmed. When a Delete's or Replace's cleanup notice is saved, and what it shows,
  is in `CONTRACT/sessions-delete.md` (R-74JV4, R-CP3RF, R-3SVK0, R-BBMQG). An agent's Stop, Restart, Rename or create
  answers the agent. A whole-environment Delete follows R-3575J. Stop and suspend, Suspend and Resume have their own
  paths (R-KND66, R-SQRNA). A late Delete of a session that is already gone adds nothing. Names and reasons are bounded
  and escaped (R-BN9KY). A newer problem for the same session and action replaces the older one as a new entry, so
  reading the old one cannot hide the new one. Each failed create has its own entry.

**`R-CREATE`, new, in `CONTRACT/session-creation.md` beside R-Q8HQG (confirmed).**

- Current: no current rule.
- New summary: If New, Clone or a quick launch on an existing host is still unanswered at the 20-second host reply bound
  and then fails or cannot be confirmed, an entry in the rail's Notifications bell names the host, intended session and
  reason, and tells a known failure from an unconfirmed outcome.
- New detail: The session is named by its title, else the managed checkout's title, else its repository, else the
  folder's last component, else "New session". An answer lost after the bound counts as unconfirmed, with the advice to
  check the session list before launching again. A create whose answer was lost before the bound says so in the launcher
  (R-Q8HQG) and adds no entry. A new environment's launch reports through its run (R-0NTQR).

**R-FYHV7, bell part, in `CONTRACT/sessions-lifecycle.md` (routine).**

- Current summary: "Lifecycle actions and their results survive switching sessions; a failure or partial result shows on
  the source row and at the top when reopened (past the reply deadline, the failure or cleanup notice of a Replace or of
  one session's Delete, and a plain Stop's notice of tabs it could not close, show in the notices bell instead)."
- New parenthesis: (past the reply deadline, the failure or unconfirmed outcome of a plain Stop, Restart, Rename,
  Replace or one session's Delete, and a plain Stop's notice of tabs it could not close, show in the notices bell
  instead; a cleanup notice of a Delete or Replace, such as a checkout left behind, is always saved there too).
- The detail's list of actions grows the same way.

**R-PHXYW, in the same file (routine).** The guarantee and the summary do not change.

- Current detail starts: "The notice in the bell appears once the Stop ends, and names the host and the session as well
  as the tabs."
- New: add to the detail that Stop's late failures go to the bell too (R-FYHV7).

**R-2N7QS, in `CONTRACT/helm-connection.md` (routine).**

- Current summary: "No action tracks its own fate across a reset, and there is no per-action report that an outcome is
  unknown. Two exceptions: an attachment upload is reported by file name (detail), and a dictated recording is kept, and
  says when its upload may have arrived (R-MC1DX)."
- New summary: No action tracks its own fate across a reset, and the window gives no per-action report that an outcome
  is unknown. Two exceptions: an attachment upload is reported by file name (detail), and a dictated recording is kept,
  and says when its upload may have arrived (R-MC1DX). Separately, the helm reports in the notices bell an action that
  fails or can't be confirmed after its 20-second host reply bound (`R-LATE`).
- Detail: "the generic notice is the only report" becomes "the generic notice is the window's only report". Append: The
  notices bell is not the window's tracking. When an action that `R-LATE` covers fails or can't be confirmed after the
  bound, the helm saves a notice whether or not the window reset meanwhile. An action that ended within the bound while
  the window was gone is covered by the generic notice alone.
- PR 3 needs no further edit here, since `R-LATE` gains the tab actions.

**R-068V0, in `crates/farhelm-helm/src/notices/CONTRACT.md` (routine).** New heading: Notices of a session action's
outcome.

- Current summary: "Once the helm's reply deadline for a Delete or Replace has passed, a late cleanup notice, or the
  reason the operation failed or could not be confirmed, is saved under the host and session and wakes the notices feed
  (a whole-environment Delete follows R-3575J). So is the notice of a late plain Stop from the app about tabs it could
  not close. A timely client reply adds nothing to the notice history (an agent Delete's notice is still saved even when
  its reply is timely: R-3SVK0)."
- New summary: Every cleanup notice a Delete or Replace ends with is saved under the host and session and wakes the
  notices feed, whether its reply was timely or late and whoever asked. Once the helm's reply deadline has passed, so is
  the reason a Delete or Replace, or the app's plain Stop, Restart, Rename or ordinary create, failed or could not be
  confirmed (a whole-environment Delete follows R-3575J), and a late plain Stop's notice of tabs it could not close. A
  timely failure adds nothing to the notice history.
- Detail: keep all of the landed text about Delete, Replace and Stop. A failure never hides a cleanup notice. A newer
  one replaces the older as a new row (R-809DX). A late Delete whose session is gone adds nothing. A Replace whose
  source was gone before its create is saved, but one gone by its removal is not (R-WBB7X). A late Stop that closed
  every tab adds nothing.
- Add to the detail: A late plain Stop, Restart, Rename or ordinary create from the app that failed or could not be
  confirmed is saved the same way, a bulk action's included. The entry carries the full public session reference
  (R-C8037), except a create's, which has no session yet and carries only the intended name. Entries for a session's
  action share one key; each create attempt has its own, so failed creates never replace each other. Stop and suspend
  (R-KND66) and an agent's Stop, Restart, Rename or create add nothing here.

**R-T383X, in the same file (routine).**

- Current summary: "Marking a late Delete's notice read also resolves it, as it does for a late Delete or Replace that
  failed or could not be confirmed, and for a late plain Stop's notice."
- New summary: Marking a notice about a finished event read also resolves it: a Delete's or Replace's cleanup notice,
  any late failure, unconfirmed outcome or unclosed-tab notice saved under R-068V0, a late whole-environment Delete that
  failed, and an agent's environment launch that failed with nobody waiting.
- New detail: None of these has a later condition to resolve it, even when its outcome could not be confirmed: a cleanup
  notice that still arrives (R-5T0NE) is a notice of its own and resolves nothing; the read mark is what resolves it.
  The helm does not follow what a notice names, such as the tabs a Stop left open or the session a create may have
  started.

**R-JEEEJ, in `crates/farhelm-helm/src/sessions/CONTRACT.md` (routine).**

- Current summary: "Rename, ordinary delete, Stop, Restart, Replace and ordinary create wait at most 20 s for the host,
  then reply that the host timed out while the work continues. An ordinary create, Replace's included, whose answer is
  lost or unusable after it was sent gets the same status, since it too may still start a session. Only a Replace's own
  20-second reply carries the helm-only marker that it goes on."
- New summary: Rename, ordinary delete, plain Stop, Restart, Replace and ordinary create wait at most 20 s for the host,
  then reply 504 with `HelmMarker::HostReplyBound` while the helm keeps waiting for the host. An ordinary create,
  Replace's included, whose answer is lost or unusable after it was sent gets 504 without the marker: that request has
  ended, though a session may still start.
- Detail: keep everything before "For Replace, only the reply at the bound carries". Replace the rest with: Only the
  helm's own deadline sets `HelmMarker::HostReplyBound`, never a supervisor's timeout. A create whose answer was lost
  has ended, a Replace's included, and carries none, so the app can tell the two apart (R-WCVME). An environment
  session's Delete, a whole-environment Delete, Suspend and Resume answer at the same bound without this marker
  (R-6EA17, R-BN33Z), and Stop and suspend has its own (R-F4FQM).

**R-YFS7C, in `crates/farhelm-helm/CONTRACT.md` (routine).** The summary does not change ("HTTP signals that make a
client act on its own state come only from the helm's own reasoning, never from a supervisor's message body (list in
detail).").

- Current detail: four bullets (the device-authentication 401, the definitely-unaccepted create outcome, the
  stale-connection precondition and the definitely-unpublished upload outcome).
- New bullet: The reply-bound markers (`HostReplyBound`, `StopAndSuspendReplyBound`) come only from the helm's own reply
  deadline expiring, never from a supervisor's timeout or message body.

**R-448M9, in `crates/farhelm-helm/INTERNALS.md` (routine).**

- Current summary: "Ordinary HTTP handlers rely on the router's ownership boundary and do not spawn an additional
  whole-handler task."
- New summary: Ordinary HTTP handlers rely on the router's ownership boundary and do not spawn an additional
  whole-handler task, except to let work outlast a reply sent at the host reply bound (R-JEEEJ).
- Current detail: "The router's boundary is R-97TAW."
- New detail: The router's boundary is R-97TAW. Its task ends with the reply, so a route that answers at the host reply
  bound while its work goes on runs that work on one task of its own.

**`R-ROW`, new, in `crates/farhelm-helm/src/session_list/CONTRACT.md` under "What a row carries" (routine).**

- Current: no current rule.
- New summary: A session's row carries, for each of the app's Stop, Restart and Rename, a number that rises when that
  action succeeds after its 20-second reply, never when it fails or can't be confirmed. It is held in helm memory, is
  omitted when empty, and goes with the session, its host or the host's old identity.
- New detail: The number comes from one helm-wide increasing sequence, so it is higher than any the app saw before, even
  if the session's entry was dropped in between. The list and the single-session read both carry it. The helm updates
  its record of the session first, then the number, then wakes the feed. A failure never moves it: the app receives
  sessions before notices, so it would take the change for success. Delete, Replace and closing a tab show in the list
  itself, and a create has no row yet. Numbers are keyed by host entry and session (R-MXQDN). They go with a confirmed
  Delete or Replace, with the host's removal or adoption, and, whenever another is recorded, for that host's other
  sessions that the helm no longer lists, whether in its cache or, for a host without an identity, in memory (R-61YQM).
  The one just recorded is never dropped by its own recording.

**R-WCVME, detail, in `crates/gui/farhelm-gui/src/session_list/CONTRACT.md` (routine).** The summary does not change.

- Current: "A Replace whose reply timed out (`HelmMarker::ReplaceReplyBound`) goes on: its message stays as it is, and a
  later failure in the notices bell does not mention the setting."
- New: A Replace whose reply timed out (`HelmMarker::HostReplyBound`) goes on: its message gets no note about the
  setting, and a later failure in the notices bell does not mention the setting.
- This is true before and after PR 2, so PR 2 does not edit it again.

#### PR 2

**R-FYHV7, in `CONTRACT/sessions-lifecycle.md` (confirmed: when the line clears, and the accepted gaps).**

- Current summary: PR 1's text above.
- New summary: Lifecycle actions and their results survive switching sessions; a failure or partial result shows on the
  source row and at the top when reopened. Past the 20-second host reply bound a neutral waiting line shows there until
  the action settles (exceptions in detail), and the failure, unconfirmed outcome or notice of tabs left open of a plain
  Stop, Restart, Rename, Replace or one session's Delete shows in the notices bell instead. A cleanup notice of a Delete
  or Replace is always saved there too.
- Current detail: "The row keeps the message that the operation is still running until the session's next operation, a
  window reset, or the row goes."
- New detail: Meanwhile the row and the open session's header show a neutral waiting line. It goes once the action
  succeeds or its late notice arrives, on the session's next operation, on a window reset, or when the row goes.
- Keep the landed sentences about the Delete of one session in an environment (R-1CJK0) and a whole-environment Delete
  (R-P529B).
- New detail paragraph: Accepted gaps: the line stays until the session's next operation or a reset if the helm could
  not save the late notice, or if the action succeeded while the window did not hold the session's row. If the user
  repeats an action while the first is still outstanding, the first one's late result can clear the second one's line
  early; the second's own failure still reaches the bell.

**R-2VNK1, in the same file (routine).**

- Current summary: "A Stop shows a spinner and "Stopping…" on the session's row and at the top of the open session until
  it finishes."
- New summary: A Stop shows a spinner and "Stopping…" on the session's row and at the top of the open session until it
  finishes or passes the 20-second host reply bound, when its waiting line takes over (R-FYHV7).

**R-XRY0V, in the same file (confirmed: an open Rename dialog shows a late failure).**

- Current summary: "A successful rename closes the editor; a refusal leaves the draft and error visible for correction."
- New summary: A successful rename closes the editor; a refusal, or a late failure or unconfirmed outcome while the
  editor is open, leaves the draft and the reason visible for correction. A rename still waiting at the 20-second host
  reply bound keeps the editor open with a neutral message, and closes it on late success only while the draft is
  unchanged.
- New detail (there is none today): A waiting rename has succeeded only when its own late-success number moved (`R-ROW`)
  and the row's title equals the submitted one. If the number moved but the title differs, or the draft was edited since
  the save, only the waiting message goes. A late failure or unconfirmed outcome replaces the waiting message with its
  reason and never closes the editor. A title that already matched, or another action settling, never closes it either.

**R-HT9A2, in the same file (routine).**

- Current summary: "The rename editor's header has the title field with Close (×) on its right. When the row is
  available, a line below the field shows the agent, host, directory and status with their marks. A body appears for an
  escaped view of the current title when escaping changes it, for unavailability, or for a refusal. The footer shows
  "Rename session", Cancel and Save."
- New, in the summary and in the detail's matching sentence: "for unavailability, or for a refusal" becomes "for
  unavailability, for a refusal, or for the message or late result of a rename past the 20-second host reply bound". The
  rest is unchanged.

**`R-RESTART`, new, in `CONTRACT/sessions-restart.md` beside R-N3XXK (routine).**

- Current: no current rule.
- New summary: When Restart or Restart with… outlasts the 20-second host reply bound, the session shows a neutral
  waiting line pointing to the session list and Notifications. The line goes once the restart settles, even if the
  session was live before and after; a late failure or unconfirmed outcome appears in the Notifications bell.
- New detail: The line's lifetime and accepted gaps are R-FYHV7's. A supervisor's own timeout has ended the restart and
  stays a failure, with "Restart error." in Restart with… (R-Q8HQG).

**`R-CREATE`, detail, in `CONTRACT/session-creation.md` (routine).**

- Current: PR 1's text above.
- Add: Only the 20-second message, and its notice for a user who has moved on, point to Notifications, not those of a
  create whose answer was lost in time.

**R-Q8HQG, detail, in the same file (routine).** The summary does not change.

- Current, first bullet: "the host did not answer in time, so the launch or restart may still happen (R-JEEEJ);"
- New first bullet: the helm's own wait for the host ran out, so the launch or restart may still happen (R-JEEEJ);
- Current: "A Restart with whose answer was lost for another reason than the host's timeout keeps "Restart error."."
- New: A Restart with keeps "Restart error." unless the helm's own 20-second wait for the host ran out (R-JEEEJ). A
  timeout the host itself reported, or an answer lost for another reason, keeps it too. Which of these messages point to
  Notifications is in `R-CREATE`.

**R-87FAP, in `CONTRACT/session-list.md` (routine).**

- Current summary: "Bulk failures stay on the affected rows. Explain each refusal on its row. For bulk environment
  actions a busy marked sibling holds back its host. A failed Stop in Stop and suspend prevents suspension there but
  leaves the other Stops and other hosts independent."
- New first sentence: Bulk failures stay on the affected rows, except that a bulk Stop, Restart, Replace or session
  Delete that fails or can't be confirmed after the 20-second host reply bound reports in Notifications instead
  (R-FYHV7). The rest of the summary is unchanged.
- New last paragraph of the detail: A row whose request is still waiting at the bound shows the ordinary waiting line,
  which goes as R-FYHV7 says; an environment session's Delete keeps its own notice (R-1CJK0). Bulk Suspend, Resume and
  Stop and suspend keep their own late reporting (R-KS7NC, R-SQRNA, R-KND66).

**`R-WAIT`, new, in `crates/gui/farhelm-gui/src/session_list/CONTRACT.md` beside R-VFSWX (routine).**

- Current: no current rule.
- New summary: For a plain Stop, Restart, Rename, ordinary Delete and Replace, only a 504 with
  `HelmMarker::HostReplyBound` draws as a neutral waiting line, and an unmarked 504 stays a failure. That action's late
  success or its matching late notice clears the line, and a bulk action that skips the session leaves it in place.
  Environment actions and an environment session's Delete keep their own handling (R-VFSWX, R-P529B).
- New detail: Before sending, the app notes the row's success number for the action (`R-ROW`) and the newest notice. A
  higher number, or a newer notice for the same session and action, clears the line. A row present without a number
  counts as zero. If the app holds no row for the session, the first number it sees afterwards becomes the baseline and
  clears nothing. A Delete's or Replace's line also goes once the listing proves the session gone. The session's next
  operation and a reset clear any line. A skipped bulk action is not an operation, so its reason appears beside the
  line. The accepted gaps are in R-FYHV7.

**R-NNG26, in `crates/gui/farhelm-gui/src/session_list/INTERNALS.md` (routine).**

- Current summary: "A naming dialog's body appears only for an escaped current title (when escaping changes it),
  unavailability, sessions that New group will leave out (R-YF39B), or a refusal, and scrolls that content."
- New summary: A naming dialog's body appears only for an escaped current title (when escaping changes it),
  unavailability, sessions that New group will leave out (R-YF39B), a refusal, or the message or late result of a rename
  past the 20-second host reply bound, and scrolls that content.
- The heading, "A naming dialog's body is only for an escaped title, unavailability, left-out sessions or a refusal",
  now ends "… left-out sessions, a refusal or a slow rename".

**R-4NHYT, in `crates/gui/farhelm-gui/src/store/CONTRACT.md` (routine).**

- Current summary: "A refusal reaches its completion with the reply's status and helm markers, and features branch on
  those, never on words written for people."
- New summary: A refusal reaches its completion with the reply's status and helm markers, and features (for
  `HostReplyBound`, the store itself) branch on those, never on words written for people.
- Add to the detail, after "or a post-Stop Suspend button.": The store reads one marker itself: it records a 504 with
  `HelmMarker::HostReplyBound` as a waiting line, with the baselines it took before sending the request, so that every
  action's line settles the same way (`R-WAIT`).

**R-B403W, in the same file (routine).**

- Current summary: "The GUI has no lost-reply reconciliation, retry keys, request fences or outcome-unknown reports for
  commands, except that Trash says when it couldn't confirm a delete and lets a later report or listing settle that
  (R-77RVK)."
- New summary: The GUI has no lost-reply reconciliation, retry keys, request fences or outcome-unknown reports of its
  own for commands, except messages about work that may still be going on (which ones in detail), and none of those
  retries, reads or polls. The notices bell's unconfirmed entries are the helm's (`R-LATE`).
- Current detail paragraph to replace: "One command is an exception: a trash delete whose answer is not a cleanup report
  leaves a notice in Trash, and a later delete report or listing settles it (R-77RVK). It adds no retry and no read of
  its own, and the notice ends with a reset like the rest of the window's state (R-J76YW)."
- New detail paragraph: The exceptions are: Trash's notice for a delete whose answer is not a cleanup report, which a
  later delete report or listing settles (R-77RVK); the waiting line of an action past the helm's 20-second reply bound,
  and a Rename editor kept open by one, which a pushed row or notice settles (`R-WAIT`, R-XRY0V); the notices of a Stop
  and suspend and of an environment session's Delete past that bound, which pushed state settles (R-VFSWX, R-P529B); and
  the launcher's messages that a launch may still have started or that its end is unknown, which stay with the waiting
  draft (R-Q8HQG). None retries, or adds a read of its own, and each ends with a reset like the rest of the window's
  state (R-J76YW).

#### PR 3

**R-W9PAV, in `CONTRACT/terminal-tabs.md` (confirmed: a close of a tab already gone adds nothing).**

- Current summary: "A tab close that cannot confirm its host ended or its leftovers reaped (cases in detail) says what
  it could not confirm, keeps the tab (hidden once its host is confirmed ended, R-YDVED) and retries on its own, backing
  off to about a minute apart; a user's close that fails while the shell still runs is reported and retried only by the
  user."
- New summary: after "says what it could not confirm" insert "(in the Notifications bell once past the 20-second reply
  bound)". The rest is unchanged.
- Detail, four edits. Everything else, the automatic retries included, is unchanged:
  1. Current: "If the tab leaves the strip before the refusal arrives". New: Within the 20-second host reply bound, if
     the tab leaves the strip before the refusal arrives.
  2. Current: "A refusal that a reset kept from reaching the window is covered by the connection-lost notice alone
     (R-2N7QS)." New: A refusal within the bound that a reset kept from reaching the window is covered by the
     connection-lost notice alone (R-2N7QS); one past the bound is in the notices bell (`R-LATE`).
  3. After the sentence about a close refused because the tab was already gone, add: A close still waiting at the bound
     shows a neutral line under the strip and no window notice. The line goes when the tab does, when the close's late
     notice arrives, on the tab's next close, or on a window reset. A failure or an unconfirmed outcome past the bound
     appears in the notices bell, even if the window was reset first. A close refused past the bound because the tab,
     session or host was already gone adds nothing there.
  4. Current: "The failure shows under the tab strip, or in that window notice, and the tab stays". New: The failure
     shows under the tab strip, in that window notice, or in the notices bell once past the bound, and the tab stays.

**`R-TAB`, new, in `CONTRACT/terminal-tabs.md` (confirmed).**

- Current: no current rule.
- New summary: A New terminal still waiting at the 20-second host reply bound shows a neutral waiting line on the
  session, with the lifetime R-FYHV7 gives it. A tab that opens late is listed without switching to it or taking focus,
  and a late failure or unconfirmed outcome appears in the notices bell.

**R-TPNGF, in `crates/farhelm-helm/CONTRACT.md` (routine).**

- Current summary: "Routes whose cancellation is intentional (read-only POSTs, tab operations, transfers, routes with
  narrower boundaries) live outside the ownership layer."
- New summary: Routes whose cancellation is intentional (read-only POSTs, transfers, routes with narrower boundaries)
  live outside the ownership layer.
- The detail drops "tab operations," the same way.

**Tab clauses of rules that PRs 1 and 2 wrote (routine).** The current texts are the ones above.

- `R-LATE`: "opening or closing a terminal tab" joins the summary's list, and the detail's sentence becomes "A late
  Delete of a session, or close of a tab, that is already gone adds nothing."
- R-068V0: opening and closing a tab join the summary's app actions. The detail adds: A late tab close's answer that the
  tab no longer exists adds nothing (R-W9PAV). Each tab's close has a row of its own.
- R-JEEEJ: "New terminal and closing a terminal tab" join the summary's list.
- `R-ROW`: "Stop, Restart and Rename" becomes "Stop, Restart, Rename and New terminal".
- `R-WAIT`: New terminal and closing a tab join the summary's list. The detail adds that a close's line also goes when
  the tab leaves the row's tab list, and that a close's notice must match the tab.

#### Manifest entries, in the PR that needs each

| Module manifest                           | PR 1                | PR 2                                                                                              | PR 3                                       |
| ----------------------------------------- | ------------------- | ------------------------------------------------------------------------------------------------- | ------------------------------------------ |
| `crates/farhelm-helm/src/notices`         | R-FYHV7, `R-CREATE` | `R-RESTART`                                                                                       | R-W9PAV, `R-TAB`                           |
| `crates/farhelm-helm/src/session_list`    | R-FYHV7             | R-XRY0V                                                                                           | `R-TAB`                                    |
| `crates/farhelm-helm/src/sessions`        |                     |                                                                                                   | `R-TAB`                                    |
| `crates/farhelm-helm`                     |                     |                                                                                                   | R-W9PAV, `R-TAB`                           |
| `crates/farhelm-proto/src/gui_api`        |                     | `R-RESTART`                                                                                       | R-W9PAV, `R-TAB`                           |
| `crates/gui/farhelm-gui/src/layers`       | R-FYHV7, `R-CREATE` | `R-RESTART`                                                                                       | `R-TAB`                                    |
| `crates/gui/farhelm-gui/src/store`        |                     | R-VQ08N, R-2TAFE, `R-LATE`, `R-RESTART`; `wire_depends` on helm `notices` and helm `session_list` | R-W9PAV, `R-TAB`                           |
| `crates/gui/farhelm-gui/src/session_list` |                     |                                                                                                   | R-W9PAV, `R-TAB`                           |
| `crates/gui/farhelm-gui/src/terminal`     |                     |                                                                                                   | `R-LATE`; `wire_depends` on helm `notices` |

All are `implements_rules` pins unless marked `wire_depends`. `CONTRACT/sessions-delete.md`, `CONTRACT/launcher-flow.md`
and the root files need no change, and `website/CONTRACT.md` is right as it stands.

#### History entries

Name the source as this plan and the covered TODO entry by its title, beside the council record. Do not call the
council's record a maintainer confirmation. No rule is removed, so no ID is retired.

- **PR 1, `spec-lore/HISTORY.md`** (R-2N7QS): the rule now separates the window, which still tracks nothing across a
  reset (2026-11-12), from the helm's own notices about actions that end badly after the reply bound. Late Delete and
  Replace notices had already made the older wording untrue.
- **PR 1, `spec-lore/crates/farhelm-helm/src/sessions/HISTORY.md`** (R-JEEEJ): one marker for every such route replaced
  the Replace-only one, because the app may clear a timed-out action's line only while the helm is still waiting. The
  2026-12-24 decision that a lost create answers 504 stands.
- **PR 2, `spec-lore/crates/gui/farhelm-gui/src/store/HISTORY.md`** (R-B403W): beside the 2026-12-24 entry, the wider
  list of exceptions.
- **PR 3, `spec-lore/HISTORY.md`** (R-W9PAV): past the bound, the place that outlives the tab (2026-12-24) is the
  notices bell.
- **PR 3, `spec-lore/crates/farhelm-helm/HISTORY.md`** (R-TPNGF): #1404 had kept tab requests cancellable because they
  had no local follow-through. They now report a late failure, which a window that disconnects must not cancel.

### Concern answers

- **Persisted state (R-ZM4W8): yes.** The `notices.content` JSON gains action names and two optional fields. Old rows
  decode unchanged. An older build cannot read the new actions, and downgrades are unsupported (R-14F9Q, R-3YWFV).
  Notices stay out of configuration bundles (R-YDKKK).
- **Wire formats and fixtures: yes**, for the embedded helm-to-app types only. `http_contract_tests.rs` builds a
  `SessionRow` field by field and needs the new field. Its JSON does not change while the map is empty.
- **Supervisor wire (R-3BX7G): no.** There is no protocol bump.
- **Terminal and agent host wire (R-6D400): no.**
- **Release site (R-RDJKN): no.**
- **Running sessions (R-QMPWJ): no.**
- **Installer, updater and Mac bundle layout (R-C5698): no.**
- **What survives a restart: nothing changes in kind.** Bell entries persist (R-BBQ36). The success values need only the
  helm process's lifetime, because a helm restart resets the window too (R-PT9X1, R-K4T2F).
- **The command line agents are taught, or what an agent sees in its terminal: no.**
- **An outbound connection, a credential flow, a trust decision or a destructive action: no.**
- **A per-harness or per-provider branch in shared code: no.**

## Release note

No release note needed.
