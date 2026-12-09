# R-1N0VC's summary says the launch spec carries no bearer, but every launch spec holds the session token

Reviewed commit: 0707b8918569d7e6cbfe7be26310413179fc1784

## TLDR

The launch internals spec tells a reader that the per-launch spec file Farhelm writes on each host contains no secret
token. In fact every such file contains the session's own credential, the token any process can use to act as that
session toward the supervisor (R-SSCZG; the code calls it a bearer). A reader who trusts the summary could treat those
files, or code that prints or copies them, as harmless. The file itself is protected (0600 in a 0700 directory), so
nothing leaks today.

## Details

Bucket: `highest`. From the trailing review of `b2d540a8..0707b891` (run bfc60e63-3574-41fe-ad2f-3f5afa0bed46). The
section below is the reviewer's record, copied from its findings log; line numbers are against the reviewed commit.

### R-1N0VC's summary claims launch specs hold no bearer; they hold the per-session token

Reviewer record `m09/f3` (finding); location: crates/farhelm-supervisor/src/launch/INTERNALS.md:47.

crates/farhelm-supervisor/src/launch/INTERNALS.md, Summary, R-1N0VC: "Beyond R-4Z3DG, credential values reach the
terminal host only through stdin for `ChildSpec.env`; the launch spec, launch records, logs, host argv and host
environment carry no bearer." Its detail: "`LaunchSpec` contains only the nonsecret provider arguments." The same file's
R-SSCZG says "A launch spec carries the agent's command line and the session credential", and R-K3WHQ explains spec
removal is "tidiness, not a credential boundary" for that reason. Code at tip:
crates/farhelm-supervisor/src/launch.rs:187-192, `pub session_token: String` on `LaunchSpec`, documented as "Recoverable
per-session credential ... This bearer value must never enter logs. `LaunchSpec` deliberately has no derived `Debug`
implementation"; launch.rs:1312 sets FARHELM_SESSION_TOKEN from it. R-FXNS8 (launch CONTRACT) names that token as the
spawn credential the supervisor checks on its socket. Migration: `spec-for --old R-1N0VC` maps it to
spec-lore/frozen/SPEC_impl.md lines 6592-6597 (unit I0580.4), which sits in "Named credential catalog" and was about
recipe credentials (API endpoint keys, the Codex bearer): "`LaunchSpec` contains only the nonsecret provider arguments,
and launch records, logs, host argv and host environment carry no bearer." Moved into the launch module's general
"Secrets and tests" section without that context, the sentence now reads as a claim about all bearers, contradicting
R-SSCZG in the same file and the code. Fix: scope the summary and detail to recipe/agent credentials ("carry no recipe
credential (API key or endpoint bearer); the session token is in the spec by design, R-SSCZG").

Reviewer's suggested bucket: other (documentation contradiction; the code already treats the token as a bearer and the
file is 0600 in a 0700 directory). It would move to highest only if a reader acted on the summary, e.g. logged or
relaxed the mode of launch specs; that route is not established in shipped code, so per the priority rules it stays
below highest; the commissioner may weigh the "could lead a reader into a security mistake" clause.

Confidence: confirmed.

proposed_drop: none

possible_cover: none

Revision reason (turn 2): location corrected to the tip line (summary at launch/INTERNALS.md:47-48, detail at :180-183);
re-verified launch.rs:186-192 (session_token on LaunchSpec) and :1312 at tip. The only later change to this file in the
range (f89868bc7) moved an R-N26NZ enforcer path and does not touch R-1N0VC; no substantive change.

### Triage notes

Bucket `highest`, uncertain. The reviewer suggested other because the code treats the token as a bearer and the file
permissions are right. Recorded as highest under the documentation clause of review_feedback_queue/AGENTS.md: the
statement misdescribes a secret in the permissive direction, which could lead a reader into a security mistake. Triage
can lower it if that reading is judged too strict.
