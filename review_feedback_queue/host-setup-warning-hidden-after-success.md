# A host setup that ends with a warning hides the warning as soon as it is done

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Some machines do not let an account keep programs running after logout. Setup then finishes with a warning that sessions
there may end when the last login closes, for example when Farhelm disconnects. Seconds later the row folds and reads
'Connected'. The sidebar and the session list show nothing. Unless the user was watching that line, they start agents
there, close the laptop, and the agents may be stopped.

## Details

The helm ends such a run as completed and joins the warnings into the run's message
(`crates/farhelm-helm/src/provisioning/service.rs:3880-3907`). `HostWarning::follow`
(`crates/gui/farhelm-gui/src/hosts/status.rs`, about 297 to 325) treats completed as a success and clears the mark.
`disclosed()` (`crates/gui/farhelm-gui/src/hosts.rs:477-490`) opens a row for a running or a failed run only, so the
message is drawn only with the Details switch on. The progress card is offered only while the run goes on, and the run
is forgotten when the app restarts.

At the reviewed commit the warning said only that Farhelm there starts at login and not at boot. #6138 (635193864),
merged since, made the warning say that sessions may end and name the administrator's command, and made the question
before setup mention the possibility. The question cannot say whether this host refused, it is skipped when 'set up
without asking' is on, and the warning itself is still hidden in the same way.

Verify: complete a run with a step that ended with a warning and look at the row, the rail and the session list. Fix:
keep the row open until the user puts it away, or raise a mark with its own words, such as 'Set up with a warning'.

Suggested bucket: `highest`, because the hidden warning is the only notice that running agents on this host can be ended
at logout. This is uncertain: that systemd really ends them was read from its documentation and not observed here, and
the question before setup mentions the possibility. Without that loss it is high.

Confidence: Confirmed from source that the warning is not shown after completion. Likely for what the host then does to
the sessions.

Possible cover: R-ZCG2R and R-7RRYK say that a success folds the row and do not mention a completed run with a warning.
R-6V03Q covers marks for failures. `plans/queue/warn-sessions-end-at-logout.md` puts checking ordinary SSH hosts after
setup out of its scope.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was built or run. The
code on the main branch of 2026-12-24 still behaves this way.
