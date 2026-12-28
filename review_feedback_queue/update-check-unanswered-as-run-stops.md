# A check for updates can go unanswered when automatic updates were just turned off

Reviewed commit: 938d65a9637a02e21af0f13df8500d18aa3c87ba

## TLDR

The user turns off automatic updates while the Mac app is checking in the background, and then asks for a check. If the
request arrives just as the background check stops, the app shows no answer. A newer version exists at that moment, and
the user isn't told. Asking again works.

## Details

Bucket: `other`. The window is far below a second, and a second request gets its answer.

Found while planning the triage outcomes and recorded at the maintainer's request on 2026-12-24. Two reviewers of the
plan `app-updates-keep-choices` found it independently. Source and contract reading only; nothing was executed.

Coverage check when recorded: not covered by a rule, plan or queue entry. The plan `app-updates-keep-choices` doesn't
fix it. FILTER.md's "Races a person would have to win inside a sub-second window" would match, but filters don't apply
to a problem the maintainer asked to have recorded. `update-check-silent-after-app-moved.md` is another silent check,
with a different cause.

Location: `crates/farhelm-desktop/src/updater.rs:1192`

The sequence:

1. An automatic run finds a newer release and reaches `check_allowed` (line 1313). That reads `user_waiting`, releases
   the lock, and then reads the setting from its file.
2. The setting is off and no user had joined, so the run returns `CheckResult::Success(Activity::Idle)` (line 1194).
3. Before `run_check` takes the lock again (line 970), it reads the Installed record from disk (line 969).
4. A request in between goes through `check_now` (line 778). It sets `user_waiting`, but sets `requested` only when the
   worker is idle (line 785). The worker still says Checking, so the request joins the run.
5. `run_check` treats the outcome as the user's answer (line 999). The outcome is `Idle`, so `shown_outcome` becomes
   none, `user_waiting` is cleared, and no new run starts.

The user sees "Checking…" for a moment at most, and then nothing. A request before step 1 reads `user_waiting` is fine,
because the run then goes on.

What the rules say: R-BYZY5 (`crates/farhelm-desktop/src/updater/INTERNALS.md`) says that a request during a run joins
it and "that run's outcome is then shown as the user's". Here the outcome has nothing to show. R-A2W40
(`CONTRACT/app-updates.md`) says that an on-demand check shows its result beside the version and installs a newer
release if there is one.

After `app-updates-keep-choices` lands, a background run can also stop for this reason at several points during the
download, and each has the same small window. Its new result for such a stop is the natural place for the fix.

Verify: an updater test whose `automatic_enabled` calls `check_now` and then returns false. It should end with an answer
or a second run. The existing `a_request_during_an_automatic_run_joins_it` covers only a join during the install.

Fix: in `run_check`, when a run that began as automatic stopped because the setting is off and a user is waiting by
then, keep `user_waiting` and set `requested`, so that the worker starts a run for the user at once.

Confidence: confirmed from source; not reproduced.

Possible cover: R-BYZY5, read literally, since the joined run's outcome is empty.

## Review through 4ef2ac63

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

After turning off automatic updates, asking for an update can briefly show Installing and then leave no result or
update.

### Source from `desktop/l3`

Change under review: e9a52270f2f6ae9f8772fa0dd8e11c35f1bf16ba

Location: `crates/farhelm-desktop/src/updater.rs:1015`

In crates/farhelm-desktop/src/updater.rs:1219-1230 the worker returns Stopped after noticing off. The temporary
directory cleanup at 1586 and Installed read at 985 precede the status lock. During this interval current is still
Installing. At 781-792 check_now marks user_waiting without requesting another run. Lines 1015-1028 consume that
request, mapping Stopped to Idle (881), even clearing a previous retained failure. Trace a join during the final
Installed read versus the early join in the download test. Under the completion lock requeue user work on Stopped and
preserve the retained outcome. R-BYZY5, R-A2W40 and R-0HWDW.

Suggested bucket: other, narrow timing and retryable. Confidence: confirmed by source.

possible_cover: none

proposed_drop: none
