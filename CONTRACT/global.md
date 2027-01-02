+++
kind = "global"
scope = "Always read in full: concepts, standard operation without SSH/CLI, fault model, healthy filesystems, slow hosts, host isolation, path/username/shell limits and unsupported configs, trust-model essentials, outbound-connection inventory, global error rule, UI consistency, VCS neutrality, non-goals"
+++

# Global product rules

NOTE: Everyone reads this part in full: the concepts the other parts build on and the constraints every area honors. The
other parts of `CONTRACT/` hold each area's promises; `CONTRACT/index.md` says how to find them.

The problem Farhelm solves: run many coding agents (Claude Code, Codex and other terminal agents) on machines the user
controls (their Mac and one or more Linux hosts) and supervise all of them from one interface, interacting with each
agent through its real TUI. Durable remote execution, real-terminal fidelity, VCS neutrality and multi-host aggregation
are the qualities Farhelm is built around.

## Summary

**Reading the product spec**

- R-765KA: General statements about product behavior describe ordinary operation; a narrow exception specified where it
  applies does not make them wrong or require qualifying them everywhere.
- R-XFAPV: v1 decisions must not preclude behavior described as post-v1, though that behavior is not required to ship.
- R-T9XA9: Published release notes and their screenshots stay as published, except to fix an absolutely catastrophically
  major mistake with huge user impact.
- R-VY0JW: The README introduction, docs Overview and their artwork are a short hook that may describe the main path
  alone; qualifications for other agents and hosts belong in the guides.

**Concepts**

- R-S2AWK: A host is a machine that runs sessions (the desktop app's own machine and each remote Linux machine or Mac);
  every host runs a supervisor, at most one per user, and Farhelm operates entirely within one user account per host.
- R-Y06B7: The supervisor is the per-host service that manages that host's sessions and nothing else (no UI, no
  knowledge of other hosts); it is the authority on its sessions and owns their terminals and agent hosts, sessions
  outlive it, and it outlives clients and the helm (known gap in detail).
- R-D81RN: The user runs exactly one helm, the one embedded in the desktop app; it holds the host registry, connects
  directly to each supervisor, aggregates their sessions and serves the UI, but holds no authoritative session state.
- R-GQR9N: A client is a UI surface attached to the helm (the desktop app's window); a helm accepts one UI at a time,
  and killing a client, or the helm itself, never affects a session.
- R-VVQ91: A session has a working directory, a launch, a title, a main surface (a main PTY terminal, or a direct-agent
  surface backed by an agent host) and optional plain-shell tabs in the same directory; its metadata is durable and
  lives with its supervisor; terminal output is stored only where that directly helps the user.
- R-DA25B: An environment is a disposable machine created for a session from a shared recipe (a Tensorlake sandbox or a
  rootless Podman container); it runs its own supervisor, has a session-owned host entry, and holds its checkout.

**Standard operation and errors**

- R-AXJCJ: Standard operation never requires SSH or a separate command line except for transport, bringing up the helm's
  machine, recovery from below the upgrade floor and installing Node.js and the global npm Claude Agent SDK for
  experimental Claude (Farhelm). Farhelm installs neither. The launcher names the session host and missing
  prerequisites, offers platform-specific installer links and copyable commands and keeps the draft for retry.
- R-KJ5VF: Controls that perform exactly the same operation on the same target behave identically and share its state,
  including a pending confirmation, differing only where the GUI strictly requires it.
- R-0GZCQ: Every failed operation surfaces a concrete, actionable error in the client, and a dialog never closes as
  though a failed operation succeeded (best-effort exceptions in detail).
- R-X0VQ2: Logs are available for the helm, each supervisor, session creation, process/PTY lifecycle, attachment
  transfer, reconnection and resume attempts.

**VCS neutrality**

- R-GQKEJ: Ordinary session operation is version-control-agnostic: any directory and VCS shape works, no VCS workflow is
  required, nothing mutates VCS state implicitly except requested managed-checkout preparation and its bounded spare
  builds, and the working directory and agent, never a cached branch model, are authoritative. Dependencies a user or
  agent creates elsewhere do not extend the specified lifetime of a resource Farhelm manages for a session.

**Fault model**

- R-DCCV6: Each host's local filesystem is assumed healthy: I/O errors, hangs or a full disk may fail or halt that host,
  even losing durable state, with no recovery machinery added (two exceptions in detail, a directly integrated agent's
  failed Restart whose undo cannot be saved and an unreadable launch folder at supervisor startup); a network drive that
  holds checkouts and has stopped responding may likewise keep that host unreachable (in detail); a remote host's broken
  filesystem still never freezes or breaks the helm or stops it serving other hosts, except that for a malicious or
  arbitrarily broken host R-S4PS3 supersedes this.
- R-2N1JJ: No complexity is added to compensate for a slow remote host or a slow helm machine, as long as the helm never
  freezes and one slow host never stops it serving the others.
- R-CZJE4: A remote host's failures or malicious behavior must not disrupt unrelated hosts or ordinary helm and GUI
  controls, apart from permitted operations and accepted effects (exceptions in detail).
- R-S4PS3: Denial of service of the helm or the desktop app by a malicious or arbitrarily broken host is accepted
  outright, with no complexity added against it; a host corrupting the helm's state or affecting other hosts' security
  or data is not accepted.

**Supported environments**

- R-039HR: Refuse a path that isn't valid UTF-8 with a clear message naming it as well as possible. One exception
  applies on Unix. The CLI opens the exact local path supplied to `--prompt-file` even when the name isn't valid UTF-8.
  The text must be UTF-8. A diagnostic may replace undecodable bytes, which can make names look alike. Never use the
  displayed replacement as a path.
- R-3EAYV: bash and zsh are the supported login shells; Bash must also be available for command launches, resume
  commands and wrapper prefixes; a Bash or Zsh session needs that shell on PATH; Farhelm neither requires nor looks for
  tmux.
- R-6HYTC: With the default state directories, usernames up to 20 characters work on Linux and macOS, including wherever
  Farhelm places sockets, except that on macOS a shared SSH connection whose socket cannot fit runs unshared and cannot
  ask sign-in questions; longer usernames may fail on path-length limits but should name the limit.
- R-EF0DR: A configuration Farhelm does not support is refused with a clear message rather than left to undefined
  behavior, except the cases listed in detail.
- R-YNHM8: States reachable only by penetrating Farhelm's abstractions or manipulating Farhelm-managed state or
  resources behind Farhelm's back are unsupported and ignored, and so are states that only a bug nobody has identified
  or a random ID collision could produce: add no complexity, workarounds or UI polish for them, and reviewers must not
  flag them as defects (boundaries in detail).
- R-RKENV: An install whose `farhelm` program path contains `$` is refused, and the supervisor refuses to start, naming
  the folder, when the program folder put on session PATH contains `:` (the desktop app shows the same refusal).
- R-GKP1N: Filesystem aliasing beyond symlinks (bind mounts, hard links and similar) is unsupported: Farhelm compares
  canonical paths and need not detect aliases (one uninstall exception in detail).

**Trust**

- R-0T985: The local security boundary is the Unix account on a host: what the user runs there is trusted and Farhelm
  gives no strong same-account isolation, only simple guards against accidents; permission-free agents in disposable
  remote environments are an intended use (accepted gap in detail).
- R-569FE: Farhelm defends against what an attached host or an agent's output can do and against mistakes a reasonable
  user makes by accident; what the user deliberately set up outside Farhelm is their intent (limits in detail).
- R-BN9KY: A supervisor trusts its owning helm, not the reverse: the helm and GUI treat remote supervisor messages and
  agent-controlled output as untrusted, a remote host must not gain unauthorized execution or access to secrets on the
  helm's machine or another host through Farhelm, and Farhelm's secret-redaction promises hold even against senders with
  local authority without discarding ordinary operational error evidence.
- R-RCF9H: Farhelm does not store or ship agent vendor OAuth or consumer subscription credentials onto hosts on the
  user's behalf, for terms-of-service reasons (user-supplied custom base images and arbitrary endpoint tokens in
  detail); introducing or reintroducing any such support requires an explicit decision made with a human in the loop
  (the maintainer's explicit approval).

**Network**

- R-7RVP9: Farhelm's components talk over the window-to-embedded-helm loopback edge and the helm's link to each
  supervisor (local IPC, SSH or Podman exec); localhost tunnels ride that link.
- R-X654M: Farhelm's outbound connections are limited to the inventory in detail.
- R-9TEP1: SSH is the transport to remote hosts for provisioning, updates and supervisor traffic; how it reaches them is
  the user's business, and no public relay, third-party rendezvous service or supervisor-to-supervisor relay is used.

**Non-goals**

- R-B9WN9: The non-goals listed in detail are out of scope for v1, not forever; experimental directly integrated
  harnesses (starting with ACP) provide a terminal-styled structured surface and local prompt editor alongside raw
  terminal mode and must never displace it.

## Rules

### R-765KA: General statements describe ordinary operation

For example, "sessions survive updates and supervisor restarts" describes ordinary operation. This applies to reading
and writing both the spec and the user documentation.

Why: These are general principles and statements about how the product operates, not a lawyer's contract.

enforced_by: review

### R-XFAPV: Post-v1 behavior is not precluded

This constrains current work; it is not only a reading convention.

enforced_by: review

### R-T9XA9: Published release notes stay as published

Published release notes and their screenshots are the historical record. The only exception is an absolutely
catastrophically major mistake with huge user impact, which may be corrected.

Why: they are the historical record. The maintainer's principle: "We don't change unless it's an absolutely
catastrophically major mistake with huge user impact."

enforced_by: review

### R-VY0JW: The introduction is a hook

The README introduction, the docs Overview and their artwork may describe the main, first-class path. Qualifications for
other agents and hosts belong in the guides, and a claim that holds on that main path is not a defect in the
introduction.

Why: the maintainer's principle, "The overview is meant to be short and a hook. We cannot be lawyers and make it 100
pages of caveats."

enforced_by: review

### R-S2AWK: Hosts

enforced_by: review

### R-Y06B7: The supervisor

It launches agents, owns their terminals and, for directly integrated agents, the agent hosts that run them (part
`direct-agents`), receives attachments and handles spawn requests. Session durability is in part
`durability-and-upgrades`. Supervisors outlive clients and the helm: under systemd on remote Linux hosts, under launchd
on remote Macs, and on the desktop app's own machine (Mac or Linux) because the app starts its supervisor detached, so
quitting the app leaves the supervisor running. The helm lives in the app and stops with it.

Known gap: nothing restarts that local supervisor if it crashes while the app is closed, and nothing starts it at login;
opening the app does.

enforced_by: review

### R-D81RN: The helm

The helm is the single control-plane process, on the Mac or a Linux desktop; there is no other way to run one. Its host
registry and its last-known view of each host's sessions persist across helm restarts, so a helm restart neither affects
sessions nor empties the session list.

enforced_by: review

### R-GQR9N: Clients

The one-UI rule itself is R-JF0J0.

enforced_by: review

### R-VVQ91: Sessions

The session is the unit of supervision; its main surface runs its agent, shell or command. That surface is a main PTY
terminal, or for an experimental directly integrated agent a direct-agent surface backed by an agent host (part
`direct-agents`); either way the supervisor owns it and the session may have ordinary PTY shell tabs. Its metadata
(title, stop annotations, captured conversation identity) survives helm loss and the host's re-registration. Stored
output example: a bounded excerpt in a startup error.

enforced_by: review

### R-DA25B: Environments and places

The Podman container runs on a local or ordinary SSH Linux host. A place identifies where an environment is created: the
Tensorlake account or a registered container host. The environment's checkout and files live inside it.

enforced_by: review

### R-AXJCJ: No SSH or command line in standard operation

Everything else, including session operations, template management and directory browsing, works from the client. SSH
otherwise remains an escape hatch, never a requirement.

Bringing up the helm's own machine means installing the desktop app there (on Linux, running it from a build); the helm
never installs a supervisor on its own machine. On provisionable hosts, install and updates are the helm's job, over the
user's SSH access; what may legitimately need manual host-side work is that same transport, on hosts provisioning does
not cover. For experimental Claude (Farhelm), the user installs Node.js and the Claude Agent SDK globally with npm on
the session host. Farhelm installs neither. The launcher names the session host and offers installer links and copyable
commands for the supported platform. Closing the instructions leaves the draft ready to retry.

enforced_by: review, test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::claude_setup_keeps_the_launch_draft,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::claude_consent_continues_the_original_launch_once

### R-KJ5VF: Same operation, same behavior

enforced_by: review

### R-0GZCQ: Failed operations surface

The exceptions are best-effort saves and signals that log a failure and stay silent, each with its reason in its own
rule: the helm-side preferences for list order, last selection, compact layout and feedback contact (R-D9AFP); the
automatic "mark seen" (R-M47XV); marking a session's notifications read when their list closes (R-82DE0); the automatic
announcement check and recording a dismissed batch (R-9NRGH); recording an ordinary dismissal of upgrade highlights
(R-SFWZ0); a trust hint's **Don't show again** after its session left the screen (R-CJ2QS); sidebar width, terminal text
size and navigation rail expansion (R-WTXW1). Clipboard operations are best-effort and silent on failure (R-3FK26),
though a file-contents copy still reports "Copy failed:" for what fails before Farhelm hands the contents to the system
clipboard (R-NY7J3). A save result superseded by a newer choice reports nothing (R-FN7TM). Other rules make further
narrow best-effort exceptions where they apply (R-765KA).

enforced_by: review

### R-X0VQ2: Diagnostic logs

enforced_by: review

### R-GQKEJ: VCS neutrality

Sessions launch in any existing directory: detached HEAD, no `.git`, colocated or pure `jj` workspaces, nested
repositories and plain directories all work identically. Nothing requires branches, one branch per session, Git
worktrees, a default-branch workflow or any PR topology; stacked changes work because the control plane stays out of the
way, not because it models them.

Repository state is owned by the agent, repository instructions (`AGENTS.md` and kin) and user-chosen tools (`jj`,
Graphite, plain Git, whatever). Managed checkouts and spare builds are in part `checkouts`. VCS-specific UI, if any
exists, is informational and hides when not applicable.

Farhelm provides each managed session resource for the lifetime its rules specify. The user manages anything they or an
agent set up elsewhere that depends on the resource. For example, a linked worktree, a symlink into a managed checkout
or a detached process using its files does not keep that checkout alive (R-CAKMB).

Users and agents can create dependencies in arbitrarily many ways. Farhelm cannot tell from a resource which other files
or programs need it, or for how long.

enforced_by: review

### R-DCCV6: Healthy local filesystems

It applies to every supervisor host and to the machine running the helm. Do not add complexity to recover from or bound
those problems solely to keep the affected host making progress; the outcomes are accepted, not defects. A full disk is
included, and accepted outcomes include losing durable state, such as a Resume offer whose restoration after a failed
Restart with also fails.

A network drive that holds checkouts and has stopped responding is covered too, although another machine serves it.
Checkouts on such a drive are supported (R-QQNRA), but not while it doesn't respond. A supervisor that starts then may
have to wait for the drive before it accepts connections, for example when the drive holds a prepared checkout or a
folder whose removal was not finished. The whole host then stays unreachable, including sessions that don't use the
drive, until the drive responds. On the machine the app runs on, Farhelm itself may then refuse to open, because it
waits for its own supervisor first, so no host can be reached through it until the drive responds.

Why that is accepted: it takes a drive that stops responding and a supervisor restart at the same time, and the host
recovers once the drive responds.

Two cases are not accepted. First, when a directly integrated agent's Restart fails and undoing it cannot be saved, the
session keeps its old conversation, can still be opened while that supervisor runs, and can be stopped and restarted
once the database accepts writes again. If the supervisor restarts first, the session can no longer be opened or
stopped, only restarted, replaced or deleted, and that Restart still brings the conversation back
(`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`, R-BQ832).

Second, when the supervisor cannot read its launch folder at startup, running agents it still reaches keep working. It
keeps trying to read the folder so other sessions recover without another supervisor restart
(`crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md`, R-6EKEX, R-WQRM7). This asks for no recovery
from any other filesystem failure.

The boundary is host isolation: requests involving the affected host may fail or remain pending, but, apart from the app
not opening as described above, the helm must otherwise continue to function. The allowance concerns filesystem errors
and hangs, not ordinary cancellation or disconnection while the filesystem is healthy, which keep their own
requirements. For a malicious or arbitrarily broken host, R-S4PS3 supersedes this availability guarantee; the
protections against corrupting the helm's state or affecting other hosts' security or data still apply.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_restart_whose_undo_cannot_be_saved_leaves_the_session_usable,
review

### R-2N1JJ: A slow host is slow

The slowness may be in the filesystem, the network or elsewhere. Work that is brief on a healthy host with ordinary
amounts of data, such as scanning a folder for a checkout preview, may take as long as the host, or the size of what it
scans, makes it take, and it may hold up that host's other work meanwhile, terminal input and output included. That is
accepted, not a defect. Work that is long even on a healthy host is bounded by R-F7JYD. Provisioning transfers have
their own rule in part `hosts-provisioning`.

enforced_by: review

### R-CZJE4: Remote host failures stay contained

Permitted: link opening, OSC 52 clipboard writes, file transfers, tunnels, and agent commands under approval. Accepted:
crowded views (remedied by removing the host), terminal-library slowness or memory and helm log filling (part
`hosts-connection`), and denial of service of the helm or app (R-S4PS3). Supervisors need sensible recovery from
ordinary failures, but need not defend their availability against hostile processes with the same local account
authority. Choose proportionate remedies rather than assuming a quota or scheduling architecture is required.

enforced_by: review

### R-S4PS3: Denial of service by a hostile host is accepted

This holds whether or not Farhelm could avoid it. Narrower examples elsewhere (such as a supervisor leaving requests
unanswered, R-1A2AX) do not narrow it. Existing mitigations stay: the helm spaces the refreshes a host's "sessions
changed" hints cause by the minimum gap the supervisor promises (R-ZHA8A).

enforced_by: review

### R-039HR: Path encoding and the local `--prompt-file` exception

This covers a working directory, a checkout root, the location of the farhelm program, its state directory and a local
file attached to a session, its folders included. Nothing converts such a path, for example by replacing the bytes it
cannot decode and then using the result as a path. Showing such a path in a log line or a message with those bytes
replaced is fine; acting on the replaced text is not.

The exception applies only to reading the local prompt file (R-CJ1T5). It covers the path including its parent folders.

Coverage includes the state directory, hook setup, configuration bundles, attachments and Claude tool lookup. Review the
remaining surfaces.

enforced_by:
test:crates/farhelm/tests/e2e/attachment_uploads.rs::a_non_utf8_state_directory_is_refused_before_a_supervisor_starts,
test:crates/farhelm-supervisor/src/agent_kind/persistent_hooks.rs::persistent_hook_setup_refuses_non_utf8_paths,
test:crates/farhelm-supervisor/src/direct_agent/claude-v1.test.mjs::readiness refuses an undecodable tool directory,
test:crates/farhelm-helm/src/store/config_bundle.rs::a_state_folder_that_is_not_utf8_is_refused_by_name,
test:crates/farhelm-helm-client/src/transfers/tests.rs::paths_that_are_not_utf8_are_refused_before_any_request,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::a_path_that_is_not_utf8_is_refused_by_name_and_its_neighbor_uploads,
review

### R-3EAYV: Supported shells; no tmux

The login shell matters for agent launches and terminal tabs alike. Other login shells are unsupported: Farhelm need not
make them work, detect them, or refuse them with a tailored message. Bash must be available for command launches, their
resume commands and agent wrapper prefixes even when the login shell is zsh, and inside containers that run wrapped
agents. A Bash or Zsh session needs the selected shell on its host's PATH, independent of the user's login shell. A tmux
the user runs in a session is one of their own programs, like any other they run there.

enforced_by: review

### R-6HYTC: Usernames up to 20 characters

This holds on the helm's machine and on every host, including wherever Farhelm places sockets or other files whose paths
the system limits in length, with one exception: the helm's shared SSH connections on macOS (R-VE1SC). Where a macOS
username is too long for a connection's socket path to fit, that connection runs unshared instead of failing (R-G3SZD).
Hosts that sign in with a key still work over it; a host that needs an answer typed at sign-in (a password or a
verification code) fails to connect, with an error that names the cause (R-Q7XMP). Beyond 20 characters, failures caused
by those system limits are acceptable, but should say what limit was hit rather than reporting an unrelated error.

Why: fitting the shared sockets for the longest macOS usernames would cost complexity out of proportion to how rare such
names are.

enforced_by: review

### R-EF0DR: Unsupported configurations are refused

Exempt: manipulation behind Farhelm's back (R-YNHM8); other login shells (R-3EAYV); filesystem aliasing outside the
home-folder exception (R-GKP1N); out-of-band manipulation of managed checkouts and the trash, including uncommon
filesystems under them (R-NCW8M), and a checkout root reachable from more than one host (R-CNXHS); one host's aliases
through different ProxyCommand routes (R-GX5EV); hand-edited Farhelm service units (R-8PRTJ, with plists under R-E9WDY);
and starting the Farhelm desktop app or any other Farhelm component manually inside a Farhelm session (R-FF6BP, R-SRER9,
R-XRXV5: unsupported; refuse with a clear error message where that is cheap and trivial, without adding significant
complexity to deal with it). Other rules accept further unsupported configurations that Farhelm does not detect, such as
a working-copy root (R-DAM8Y) or install directories (R-ZATXP) that other local accounts can write to.

enforced_by: review

### R-YNHM8: Behind Farhelm's back is unsupported and ignored

Farhelm is built for its supported workflows, not for arbitrary manual tampering with its internals or with resources it
manages. States that can only arise by going around Farhelm are unsupported and ignored. Examples are manually pointing
a second Farhelm at a Farhelm-managed Tensorlake sandbox's SSH gateway to take it over, copying or hand-editing
`helm.db` or supervisor state files, and altering Farhelm-managed containers, checkouts, service units or marker files
out of band. Farhelm need not detect them, refuse them cleanly, or polish copy and menus for them. Do not add state
fields, branches, recovery machinery or follow-up work to accommodate such states, and do not report them as review or
spec-compliance findings.

The same goes for a state that only a bug in Farhelm nobody has identified, or a collision between random IDs, could
produce. To raise such a state, name the defect or the ordinary sequence of events that leads to it (compare R-WT3JB).
For example, a launch record that names another session's terminal is not a finding on its own. Code that can write the
wrong name into it is.

Boundaries: this does not relax the remote-host security boundary (R-BN9KY) or excuse corruption or failures during
ordinary supported operation, such as a crash halfway through a write. Farhelm itself must still never corrupt its
database or brick an installation (R-569FE). Checks and refusals that other rules state for a specific case stay. It
does not override external events the spec explicitly treats as normal operation, such as Tensorlake suspending or
terminating a sandbox outside Farhelm (R-EGQGR, R-BPR6W), an external container stop (R-3B3G0), an ordinary SSH host's
ownership takeover (R-T95MM) or identity change (R-NEN0F), or manual inspection and deletion of unowned sandboxes in
Settings (R-HXMHF). Running multiple separate Farhelm installations against the same Tensorlake account is supported
normal operation (each helm manages only its own tagged, registered sandboxes), not going behind Farhelm's back.

Why: engineering for arbitrary out-of-band tampering piles up dead-end complexity and review churn for situations no
supported use of Farhelm can produce.

enforced_by: review

### R-RKENV: Program path refusals

The desktop app shows the colon refusal before starting its supervisor.

Why: systemd does not decode `$$` in a service's program position, so a service written for a `$` path could not start;
a colon would split the program folder into unintended command-search directories.

Coverage: the unit and provisioning tests pin the `$` refusal; the supervisor and desktop tests pin the `:` refusal.

enforced_by: test:crates/farhelm-helm/src/units.rs::the_supervisor_unit_refuses_dollars_in_the_program_path,
test:crates/farhelm-helm/src/provisioning.rs::provisioning_plan_refuses_dollar_program_paths,
test:crates/farhelm-supervisor/src/service/core.rs::a_colon_in_the_session_program_folder_is_refused_at_startup,
test:crates/farhelm-desktop/src/lib.rs::a_program_folder_holding_a_colon_fails_the_desktops_prerequisites

### R-GKP1N: Filesystem aliasing is unsupported

This covers any mechanism that makes the same files or folders appear at more than one path even after symlinks are
resolved. Farhelm compares canonical paths (symlinks resolved, as the checkout rules require) and treats each canonical
path as the location it names: a session reaching a managed checkout, a working directory or any other folder Farhelm
tracks through such an alias is not recognized as being there, and a file hard-linked between checkouts is not treated
as shared.

The one exception: uninstall from the hosts panel recognizes the host account's home folder reached through a second
path, such as a bind mount, and still refuses layouts it cannot tell apart safely. Other aliases, including shared unit
or installation folders, remain unsupported; sessions, working directories and managed checkouts do not gain the
exception.

Coverage: the tests pin the uninstall exception; the rest is review.

enforced_by:
test:crates/farhelm-helm/src/provisioning.rs::uninstall_inspection_accepts_home_alias_for_unit_binary_and_state,
test:crates/farhelm-helm/src/provisioning.rs::uninstall_inspection_refuses_home_aliased_state_inside_lib, review

### R-0T985: The Unix account is the security boundary

Trusted includes same-account processes that can reach Farhelm's terminal hosts (the processes that keep its terminals)
and agent hosts. Farhelm does not provide strong same-account isolation against deliberate interference with agents or
those terminal hosts and agent hosts, and session credentials do not provide same-account containment. Container
sessions have their own rootless Podman containment contract (part `environments-containers`).

The simple local guards work where identity is available: a session's agent terminal and its tabs are told apart by
their terminal hosts' tags in tab discovery and destructive tab cleanup.

Accepted gap: if the user themselves edits ~/.ssh/config to re-alias or re-point hosts while Farhelm operates, behavior
is undefined.

enforced_by: review

### R-569FE: Threat scope and deliberate setups

The mistakes in scope are those a user plausibly makes in ordinary use of Farhelm or their machine; the test is whether
a reasonable user would hit the trigger by accident. Conditions the user, or whoever administers their machine,
deliberately set up outside Farhelm count as the user's intent: their shell environment, the OS certificate store and
proxies, symlinks and files they reshape by hand. If the trigger takes a deliberate setup and the consequence follows
from what that setup means, guarding against it is not Farhelm's job; for example, an intercepting proxy whose
certificate the OS trusts can read feedback sent through it. Workspace trust likewise follows directory choices and
changes the user deliberately made outside Farhelm, including changes made by their post-clone command.

Accepted gaps: the line applies to files too, and the accidental guards need not handle a hand-made imitation of an
installation record, a symlink whose target path contains a newline, a symlink planted at a path Farhelm reserves for
its own marker files, or every name the installer would use to keep a user's file already being taken. When a session
was launched through a symlink outside the checkout root and the user later points that symlink at an archived checkout,
a new terminal tab can open inside that archive, and deleting it from the trash is not refused.

Limits: this never relaxes the remote-host boundary; never removes a protection the spec states for a specific case
(such as a container host's SSH destination moving, the foreign-replacement guard, the installer keeping a user's file,
or uninstall refusing unknown app-bundle entries); and never accepts database corruption, a bricked installation or
similar lasting damage.

enforced_by: review

### R-BN9KY: Directional trust

The supervisor trusts its owning helm to administer it, launch processes and forward user input. A remote host must not
gain unauthorized execution or access to secrets on the helm's machine or on another host through Farhelm.

Secret-redaction promises for Farhelm-managed secrets (saved credentials, API keys, ntfy tokens and topics, SSH sign-in
answers, and untrusted cross-boundary bundles or secret-bearing request bodies) remain requirements even where the
sender already has local account authority. Those protections do not justify discarding ordinary operational error
evidence — such as bounded, control-escaped command stderr and exit status on non-secret commands, OS I/O errors, local
SQLite storage errors in logs, sanitized HTTP transport causes, structural parse error locations, or non-secret paths —
out of hypothetical fear that an external program or user file might echo sensitive text; cross-session and agent-CLI
disclosure boundaries still apply.

enforced_by: review

### R-RCF9H: No agent vendor OAuth or subscription credentials on hosts

Farhelm does not accept, store, or deliver agent vendor OAuth tokens, refresh tokens, or consumer subscription login
files onto any host (ordinary SSH hosts, Tensorlake sandboxes, or containers) on the user's behalf, for any harness.
Introducing or reintroducing any support for shipping agent vendor OAuth or consumer subscription credentials onto hosts
requires an explicit decision made with a human in the loop (the maintainer's explicit approval); an agent must never
add such support or authorize it as a logged decision (AGENTS.md, "Unattended runs"). Two cases sit outside Farhelm
shipping credentials on the user's behalf: authentication already present in a user-supplied custom base image belongs
to the base author and is neither inspected nor stripped (R-DADGY), and API endpoint token fields accept arbitrary
opaque tokens the user pastes without heuristic token-format inspection or blocking.

Why: shipping agent vendor OAuth credentials on a user's behalf risks violating provider terms of service.

Coverage: the tests pin that no login credential kind decodes and that Claude launch credentials carry only endpoint
keys; other harnesses, the two cases outside the rule and the human-in-the-loop approval requirement are review.

enforced_by: test:crates/farhelm-proto/src/credentials.rs::removed_login_kinds_do_not_decode,
test:crates/farhelm-helm/src/provisioning/agent_endpoints.rs::claude_environment_carries_only_the_selected_mode, review

### R-7RVP9: How Farhelm's components connect

A user-opened localhost tunnel adds a loopback listener on the Mac and a supervisor connection to a loopback service on
the session host; the bytes between machines still ride the existing helm-to-supervisor connection.

enforced_by: review

### R-X654M: Outbound connection inventory

- Provisioning's release downloads (part `hosts-provisioning`).
- For user-configured outbound tunnels (environment recipes and ordinary SSH hosts), the helm opens raw TCP connections
  only to destinations in its own snapshot for that connection (part `security`, R-DP4DG).
- Feedback: when the user sends feedback, the helm posts that submission, and nothing else, to the project's feedback
  endpoint, only on explicit user action.
- The installed desktop app's updater asks get.farhelm.io which stable release is the latest and reads the advisories
  and their signature, automatically at startup and about daily unless the user turned automatic updates off, and
  whenever the user checks for updates. It sends nothing about the user or the machine beyond what any HTTPS request to
  get.farhelm.io carries. Beyond that, its verification of a newer release is R-YPVHK.
- The What's new file, the network announcement feed, ntfy alerts, and the Tensorlake API and SSH gateway: what each
  sends, and when, is in part `security`.

enforced_by: review

### R-9TEP1: SSH is the transport

Provisioning, updates and supervisor communication share that route, including Podman exec for containers. How SSH
reaches the host (a tailnet, a LAN, whatever) is the user's business. Container traffic passes through the container
host's Podman process: no supervisor relays another's protocol, so it never goes through the container host's
supervisor.

enforced_by: review

### R-B9WN9: Non-goals for v1

- Desktop or operating-system notifications other than configured ntfy waiting and blocked alerts.
- Terminal history persistence beyond what the live terminal retains; v1 leans on agent conversation resume instead (a
  durable history store is a possible future add-on).
- A prompt composer or message-level abstraction over a raw PTY terminal. A directly integrated harness's local prompt
  editor (part `direct-agents`) is not one: it speaks the agent's own protocol and never wraps a raw terminal.
- Multi-writer session sharing, or multiple concurrent helms.
- A remote helm: the desktop app attaches only to the helm it embeds, so the window-to-helm edge needs no TLS, Tailscale
  integration or tunneling (automatic SSH transport for the helm-to-supervisor edge is in scope). R-5XZ9E puts TLS
  serving and non-loopback binding post-v1 together with any remote helm.
- IDE functionality, diff viewers, code review UI.
- Built-in Git branch management, stacked-PR tooling, or a `jj` graph editor.
- Multi-user collaboration and cloud-hosted execution beyond Tensorlake sandboxes used as hosts or individual sessions.
- Container providers other than rootless Podman on Linux, container resource limits and container network policy.
- Reimplementing or wrapping agent internals.

enforced_by: review
