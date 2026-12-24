# Launching on a sleeping sandbox that never connected before fails as 'a different machine'

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A sandbox host was set up but Farhelm never managed to connect to it, and it is now suspended. When the user launches on
it, Farhelm resumes it, connects for the first time, and then refuses the launch, saying the host now connects to a
different machine or Farhelm setup. Nothing about the host changed. Pressing Launch again works.

## Details

Bucket: `other`. It is narrow, nothing is lost, and a second press works.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-launcher-launch-1/l12`. Source and contract analysis only, unless the text
says otherwise.

Coverage check when recorded: The 'Rare, self-correcting glitches' filter fits the consequence (fails safely, works when
retried, wrong words), but the trigger is a sequence of states rather than a narrow window or an interruption, so it is
not clearly met. R-DVF7R accepts a missed replacement, not a false one.

Location: `crates/gui/farhelm-gui/src/launcher/launch/wake.rs:324`

From source, not observed running.

1. begin_host_wake (crates/gui/farhelm-gui/src/launcher/view.rs, from 3428) wakes any host that can_wake accepts
   (launcher/request.rs:471): a resumable state and an environment provider. It does not need a recorded identity; only
   a managed checkout does (checkout_refusal). The host picker offers such a host (view/host_picker.rs:123 leaves out
   only session-owned ones).

2. wake::start keeps Install::of(host), which is the row id and the registry's recorded identity, here None.

3. The first successful connection records the identity (crates/farhelm-helm/src/manager.rs:6483, store.rs
   record_first_contact), so the pushed row's identity goes from None to Some.

4. follow() compares Install before it looks at the state. It takes None to Some as another installation and fails the
   launch with those words.

Why it is wrong: the words are false, and R-6J06Y (CONTRACT/tensorlake-hosts.md) says a launch on a suspended host
resumes it and waits for a fresh connection. None of its failure cases covers a first connection.

Route: a sandbox host whose setup got as far as recording where Farhelm is installed, but whose last step timed out
waiting for the connection (30 seconds, ATTACH_TIMEOUT in provisioning/service.rs). The host stays registered with no
identity. It is then suspended before any later connection, and connects after this launch's Resume.

Tests: an_unverified_yolo_answer_cannot_wake_a_host (launcher/wake_tests.rs:361) says in its doc that 'A sleeping
identity-less host can wake from a fresh launch', but no test takes such a wake to its connection. The fixtures keep a
connecting host's identity at None (connected_as, same file), which is the case of a supervisor that reports no
identity, so they would not show this.

Verify: in a wake test, start from a suspended host with no identity, press Launch, then push it Connected with an
identity; the launcher comes back refused.

Fix: let a wake that started with no recorded identity accept the first one on the same row. The folder's own binding
needs the same treatment: begin_host_wake settles a waiting folder default on Install::of(&host) too, so the folder
check could refuse next.

Confidence: likely. The code path is confirmed; the unverified premise is how often a host that failed to connect during
setup connects after a Resume.

Possible cover: R-DVF7R (CONTRACT/launcher-flow.md) accepts that hosts with no identity are compared by row id alone. It
accepts a missed replacement, not a false one, and points the other way.
`trailing-host-credentials-first-contact-replaced-alert.md` records the same mistake on the host Credentials page, which
is separate code.
