# The app is not told when an unreachable agent terminal is recovered or found gone

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If Farhelm cannot reach an agent's terminal for a while and then recovers it, or finds that it is gone, the app is not
told at once. The card that offers to recover a session whose terminal is missing can appear up to about 30 seconds
late. A sandbox's auto-suspend can be held back for as long.

## Details

Bucket: `other`. A display delay of up to about 30 seconds after an uncommon fault. Nothing is lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `sup-handlers-3/l2`, `sup-status-1/l7`. Source and contract analysis only, unless
the text says otherwise.

Coverage check when recorded: The filter for rare, self-correcting glitches is close (a late display that the next poll
corrects). I left it unfiltered because the trigger is a terminal host that stays unreachable for a while, not a narrow
window, and because a sandbox's auto-suspend is delayed too. R-B18YY accepts a late hint only for a full queue.

readopt_pass retries unavailable agent hosts, and install_readopted (host_handover.rs:1674-1783) swaps the entry's
terminal. On RowHost::Absent, when neither the old host's nor its child's process is still pinned alive (keep_old, about
line 1684), the entry's terminal becomes None. agent_terminal_missing (service/status.rs:600) is false for an
Unavailable host and true for None, so the listed terminal_missing flips from false to true. Neither install_readopted,
readopt_one, readopt_pass nor start_readoption calls hint_sessions_changed. The liveness notifier cannot cover it: the
old runtime announced Unavailable already and is final (hosts/terminal.rs, set_liveness moves only to a higher rank, and
Gone and Unavailable share rank 3), and the absence is found by a registry scan, not by a runtime. For a session whose
recorded outcome is already Exited, the 2-second observer has no new outcome to commit, so mirror_committed_outcome
(service/hints.rs:118) does not hint either. The helm learns at its 30-second poll, or sooner if any other session's
change hints. The app builds the missing-terminal card from this value
(crates/gui/farhelm-gui/src/session_pane/card.rs:104). R-MQYER (service/CONTRACT.md:119) says a hint is owed when a
listed value changes. The tab version of the same operation does hint (service/core/host_tabs.rs:1341).

For a status change the effect is limited. When a host is adopted again, the supervisor's row goes from Unknown to the
sampled status without a hint. The helm keeps the last definite status it had through a provisional Unknown (R-PR742;
session_cache.rs:151, store.rs:1850 and :10491), so the row normally reads correctly already. Two cases remain: a helm
with no cached status shows unknown until the poll, and auto-suspend reads the supervisor's own Unknown
(crates/farhelm-helm/src/environment/auto_suspend.rs:28) until the next listing. A session still recorded as running
whose host is found gone is recorded as ended by the next 2-second observation, which hints.

Rules: R-MQYER (service/CONTRACT.md:119) owes a hint when a listed value changes. R-9HWHF
(crates/farhelm-helm/src/manager/INTERNALS.md) says 'For changes that require a hint, a missing hint is a bug.'

How to verify: read install_readopted for a hint call (there is none in the file), then follow a session with outcome
Exited, terminal Unavailable with a passing reason, and a probe answer of Absent. The re-adoption tests in
core/tests/host_terminals.rs assert handles and outcomes; the reviewer found none by name that asserts a hint.

Fix: call hint_sessions_changed after a successful install, at least when the outcome is not another Unavailable, as the
tab path does. A failed retry that installs another placeholder changes nothing listed and should not hint, or an
unreadable host would cause a refresh at every retry.

Confidence: confirmed from source by two reviewers; not observed in a run.

Possible cover: none known. R-B18YY accepts the 30-second lag only for a full queue, which is a different cause.
R-MQYER's detail list does not name the missing-terminal value, though its summary covers every listed value.
