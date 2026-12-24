# Stopping a session can also end the Farhelm app and service that were started from inside it

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If the Farhelm app is started from inside one of Farhelm's own sessions, for example by an agent that runs the app's
program after an update, its background service can inherit that session's markers. Stopping or deleting the session
later then also signals the app and its service. The service may even stay frozen, so no session on the machine can be
managed until the user kills it by hand.

## Details

Bucket: `high`. The app and its background service go down, and the service may stay frozen until it is killed by hand:
severe but rare. Terminal hosts outlive the supervisor, so no loss of the sessions' own work is shown. A count of only
the installed app started from Finder would make it other.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-teardown-2/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: crates/farhelm-helm/src/provisioning/CONTRACT.md R-FF6BP says that 'A supervisor started
by hand from an environment carrying markers ... [is] not protected'. That is about supervisors started by hand, and the
detail gives no reason. Here the desktop app starts the supervisor. The summary line's '(accepted)' and its 'Only
supervisors started through the provisioned unit are protected' come closer, so triage should look at it.

The app's supervisor launch builds its environment from the app's own and removes only the payload dir, announcements
path, devbuild flag, provisioning backend dir and reopen marker (crates/farhelm-desktop/src/lib.rs:1407-1440). It does
not remove FARHELM_SESSION_ID, FARHELM_AGENT_ID or FARHELM_TAB_ID. The two other launch routes strip exactly those: the
systemd unit has UnsetEnvironment= for them, with a comment saying 'nothing exempts the supervisor' and that deleting
the session 'would then make the supervisor signal itself' (crates/farhelm-helm/src/units.rs:72-83), and the remote Mac
plist runs through env -u (R-PRQAD, crates/farhelm-helm/src/provisioning/macos.rs:72-76). enumerate_tree
(crates/farhelm-supervisor/src/service/sweep.rs:640) admits every process of the user whose exec-time environment has
the session marker, and neither signal_sweep (sweep.rs:757) nor signal_validated (sweep.rs:716) excludes the
supervisor's own pid. A supervisor with inherited markers therefore receives SIGTERM from its own sweep; if it is still
running after the five second grace the same sweep sends it SIGSTOP (sweep.rs:1229), which stops the task that would go
on to send SIGKILL or SIGCONT. Desktop supervisors run on macOS, where launches are unscoped, so the machine-wide sweep
always runs.

How to verify: read the env_remove list against units.rs:628.

Fix: strip the three markers (and the session token and socket variables) in the app's supervisor launch, and ideally in
the app itself at start; optionally have the sweep refuse its own pid.

The route is narrow. Starting the app inside a session starts a supervisor only when none answers, or when the app's own
recorded one runs another program or does not answer (plan_local_supervisor, crates/farhelm-desktop/src/lib.rs:955-969).
Otherwise the app reuses the running one, which has clean variables. On the installation that owns the session, the case
is therefore: the app's program is run directly from a session after an update or a rebuild, the app replaces its
supervisor from that environment, and the user later stops or deletes that session. With a separate state directory it
is a session's own test copy, which ending with the session is arguably right.

The code expects apps started from a session: the DEVBUILD_ENV and REOPENED_ENV removals in the same function
(lib.rs:1425-1439) say so. The app's own restart and reopen go through /usr/bin/open.

Confidence: likely. Unverified premise: that the app is started with the session's environment. Running the bundle's
program directly from a session does that; whether macOS 'open' passes the caller's environment was not checked.

Possible cover: R-FF6BP (crates/farhelm-helm/src/provisioning/CONTRACT.md:864), 'A supervisor started by hand from an
environment carrying markers, and other user services that inherited them, are not protected, and the sweep deliberately
has no protected-process set.' Its summary line says '(accepted)', but the detail gives no reason and speaks of
supervisors started by hand, not of the one the app starts.
