# A Stop, Restart or tab close that cannot confirm its cleanup answers in systemd terms

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

On a busy Linux host the user presses Stop. The agent ends, but Farhelm cannot confirm in time that everything it
started is gone. The session then shows a sentence such as "the process-tree sweep found no survivors, but the named
cgroup scope(s) could not be confirmed gone (scope farhelm-ID.scope could not be checked because this host's systemd
user manager is not usable now, so its cgroup may still hold processes)".

The user cannot tell that the agent has in fact ended, that nothing is broken, or that they should wait. When the check
timed out, every further Stop in the next minute is refused in the same words. Delete in the same situation says plainly
that the session was kept and to try again in a minute.

## Details

Bucket: `other`. The host has to be slow or faulty, and nothing is lost. It is near `high`, because the user has no
other way to learn what happened.

The text is built in `crates/farhelm-supervisor/src/service/sweep.rs`: 1560 (the manager cannot be asked, with the
reason dropped), 1590 to 1617 (the wrappers), and `kill_scope_with_grace` (a scope still loaded two seconds after the
forced kill). It reaches the user unchanged through:

- Stop: `StopFailure::message` (`sweep.rs:2036`) and `service/handlers.rs:1246`; - Restart: "not relaunching: ..."
  (`service/core.rs:13870`) and "reaping the prior run's leftover descendants before relaunching: ..."
  (`core.rs:13908`);
- tab close: "closing terminal tab ID: ..." (`service/core/host_tabs.rs:1096`), an id that the app shows nowhere else; -
  Delete: "killing process tree: ..." and "could not enumerate this session's systemd scopes ..."
  (`teardown_failure_message`, `handlers.rs:1494-1497`).

`teardown_failure_message` already has the wording to copy, for a manager that is missing or slow: what could not be
checked, that the session was kept, and "Try again in a minute."

Fix: keep the reason (slow, broken, or a scope that did not go away in time) through the cleanup, and lead with the
outcome in product words. Say whether the agent ended, whether anything was restarted or kept, and when to try again
(R-EJ80N's minute after a timed-out check). Put the unit name last. For tab close, say when Farhelm retries by itself
(R-W9PAV). Two tests pin the internal words: `restart_refuses_while_the_prior_scope_is_unconfirmed` and
`tab_reap_reprobes_a_stale_verdict_and_refuses_an_unconfirmed_scope`.

`failed-tab-close-names-internal-id.md` is about tab ids in Stop's notice, and
`failed-stop-leaves-tabs-open-silently.md` about the tabs that such a failed Stop leaves open.

Rules: R-A2RY0 and R-TMNM3 require a visible failure. R-0GZCQ asks for an actionable one.

Confidence: confirmed from source; the messages were not seen in a run. Found in the whole-product user-experience
review.
