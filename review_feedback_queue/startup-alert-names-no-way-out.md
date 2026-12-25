# When Farhelm cannot start, its alert is in internal terms and names no way out

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

When Farhelm cannot open, the only thing a Mac user sees is an alert titled with an internal program name and a sentence
about an embedded helm or a managed supervisor. It does not say to try again, restart or reinstall. Because Farhelm
looks for updates only after it has opened, a version that fails to start also stays broken after a fixed release is
out, and nothing tells the user that running the installer would fetch it.

## Details

`refuse_and_exit` (`crates/farhelm-desktop/src/lib.rs:1794`) and `native_refusal_commands` (`:1823-1840`) show each
refusal verbatim under the fixed title `farhelm-desktop cannot start`. Examples are
`the window could not open: <graphics error>` (`:265-269`), `embedded helm did not become ready within 30 seconds`
(`:734`), `embedded helm panicked during startup` (`:744`),
`the managed local supervisor did not start serving within N seconds` (`:1538-1543`) and
`managed local supervisor did not connect within 30 seconds` (`:1561-1565`). None has a next step. The login shell
refusal (`crates/farhelm-desktop/src/login_path.rs:47-71`) shows the better pattern: plain words and what to do.

The two messages about a supervisor that did not serve or connect in time also do not name the supervisor's log. A
related text needs the same care: when another process still holds the state directory, the supervisor's own message
ends with "stop that supervisor if it stays stuck" (`crates/farhelm-supervisor/src/service/core.rs:1561-1567`), without
a process number or a way to do it. Today it goes only to the log. Once the alert quotes the supervisor's reason, as
planned below, the user will read it.

The updater is started only while the window is being built (`crates/farhelm-desktop/src/lib.rs:277`), after
`DesktopBootstrap::start` has succeeded. A release that fails earlier on a machine therefore never checks for its
replacement. Only two refusals name the install command (`crates/farhelm-desktop/src/bundle.rs:114-123`).

What is already planned: `helm-crash-alert-says-cannot-start.md` and plan `app-starts-and-explains`, PR 1, give a helm
that stops while the app runs its own title and words. That plan keeps `farhelm-desktop cannot start` for every existing
startup refusal. This entry is only about those. Its PR 3 also quotes the supervisor's reason when that process exits.

Fix: title the alert `Farhelm can't start`, start with a plain sentence, keep the technical text after it, and end with
something like: open Farhelm again; if this keeps happening, install the latest version by running the installer command
in Terminal. Checking for an update from the refusal path would be a larger change.

Confidence: confirmed from source for the texts and for the order of starting the updater. That a release fails to start
on some machine is the premise of the worst case, not something that was observed.

Suggested bucket: `high`. It is rare, but the whole app is unavailable and the user is given nothing to act on.

Possible cover: R-8A7GJ fixes the stderr line and asks for a visible alert, without covering its title or advice.
R-0GZCQ asks for a concrete, actionable error. R-T6ZEB assumes that the app starts.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.
