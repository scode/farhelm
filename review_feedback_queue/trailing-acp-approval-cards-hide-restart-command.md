# Antigravity (ACP) approval cards show 'resume command: none' and hide the command Restart will run

Reviewed commit: d3fe68d45d4a568c0d24bd777a032611ca23cfa4

## TLDR

On Launch and Restart approval cards for Antigravity (ACP) sessions, Farhelm displays `resume command: none` even though
the session resumes over ACP. On Restart approval cards in particular, the card hides the actual command, any wrapper
prefix, and any unrestricted-permission flags that Restart will run. Bucket uncertain between `highest` and
`high`/`other` (`g11/f3` suggested `other`; `g12/f3` raised to borderline `highest`/`high`).

## Details

Bucket: `highest`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer record below is copied from the run's findings logs.

### Direct-agent approval cards render 'resume command: none' and Restart cards omit the command Restart runs

Reviewer record `g11/f3` (finding); location: crates/farhelm-proto/src/session_launch.rs:475-499 (commit d3fe68d45).

**Reviewed commit**: d3fe68d45d4a568c0d24bd777a032611ca23cfa4 **Suggested bucket**: other **Confidence**: confirmed
**TLDR**: On agent approval cards for Antigravity (ACP), Launch cards falsely show `resume command: none` even though
Restart is supported over the protocol, and Restart cards show `resume command: none` with no command box at all, hiding
the actual command (and any wrapper prefix) that Restart will run. **Details**: Commit
`d3fe68d45d4a568c0d24bd777a032611ca23cfa4` updated `SessionLaunch::has_resume()`
(`crates/farhelm-proto/src/session_launch.rs:505-515`, `R-CWSC0`) so a directly integrated agent launch
(`resumable_without_cli_template() == true`, `resume: None`) counts as resumable over its protocol, but left
`SessionLaunch::display_resume()` (`crates/farhelm-proto/src/session_launch.rs:475-499`) returning `None` whenever
`resume` is `None`. Its only production caller, `crates/gui/farhelm-gui/src/approvals/model.rs:764-810` (`launch_facts`
/ `resume`), interprets `display_resume() == None` as `Fact::Words("resume command", "none")`. Two user-visible defects
follow: (1) on Launch cards (`Runs::Start`), an Antigravity (ACP) launch displays `resume command: none`, misleadingly
equating it with non-resumable harnesses even though `R-CWSC0`
(`crates/farhelm-proto/src/launch/CONTRACT.md:65-67,174-181`) and `R-Q5K2X` (`CONTRACT/session-creation.md:118-119`)
promise protocol-based resume and `R-PQBQ7` (`CONTRACT/agent-cli-approvals.md:107-108`) requires launch cards to
accurately show the agent's choices and resume behavior; (2) on Restart cards (`ApprovalAction::Restart`,
`crates/farhelm-proto/src/approvals.rs:281-289`, `crates/gui/farhelm-gui/src/approvals/model.rs:559-562`),
`launch_facts` is called with `Runs::Resume`, which skips the `command` box (`model.rs:777-779`) and emits only
`resume command: none`, contradicting the card heading ("Restart a session, resuming its conversation") and hiding the
stored start command (including any wrapper prefix) that Restart actually executes. Why `other` rather than `highest`:
plain Restart re-runs only the session's already-stored launch (`R-8TVE4`) and the Permissions row (`Chips::of`) still
displays the YOLO/Guarded classification, so this does not bypass approval or YOLO consent; Launch cards still show the
start command in the `command` box. Fix: distinguish `launch.resumable_without_cli_template()` in
`crates/gui/farhelm-gui/src/approvals/model.rs:764-810` (and clarify `SessionLaunch::display_resume`'s contract in
`crates/farhelm-proto/src/session_launch.rs:475-499` or expose a typed resume-display helper) so Launch cards state that
resume runs over the agent protocol and Restart cards display `launch.display_command()` together with the
protocol-resume note. Verification: inspect `crates/farhelm-proto/src/session_launch.rs:475-515`,
`crates/farhelm-proto/src/approvals.rs:281-289`, and `crates/gui/farhelm-gui/src/approvals/model.rs:545-563,764-810`.
**possible_cover**: none **proposed_drop**: none

### Launch and Restart approval cards display 'resume command: none' for Antigravity (ACP), and Restart cards hide the command that will run

Reviewer record `g12/f3` (finding); location: crates/farhelm-helm/src/launches.rs:679-698 (commit d3fe68d45); untouched
consumer crates/gui/farhelm-gui/src/approvals/model.rs:559-562,777-810.

**Revision note (Turn 3)**: Raised suggested bucket from `high` to `highest` (with explicit borderline `highest`/`high`
uncertainty) per `review_feedback_queue/AGENTS.md`, "Priority buckets": an approval card defines the scope of what the
user consented to execute, and on cross-host `farhelm agent restart` (which is exempt from the host's YOLO launch rule
under R-PSRNR), hiding the actual command and any `wrapper_prefix` (executed via `bash -c`) while showing
`resume command: none` leaves the user approving execution of an unseen command/wrapper. Borderline with `high` because
Restart re-runs the session's already-stored launch on an honest host (not an agent-forged command, and R-KA084 accepts
a compromised target supervisor running arbitrary commands on its own host), so recording the higher bucket per the
unattended uncertainty rule. **Reviewed commit**: d3fe68d45d4a568c0d24bd777a032611ca23cfa4 **Suggested bucket**: highest
(borderline highest/high; see revision note above) **Confidence**: confirmed **TLDR**: On agent approval cards for
Antigravity (ACP) sessions, Farhelm displays `resume command: none` even though the session can be resumed over ACP.
Worse, when an agent asks to restart an Antigravity (ACP) session (`farhelm agent restart`), the approval card hides the
command (`agy acp`, any `bash -c` wrapper prefix, and `--dangerously-skip-permissions`) that Restart will actually
execute and displays only `resume command: none`. **Details**:

1. In commit `d3fe68d45`, `crates/farhelm-helm/src/launches.rs:679-698` (`compile_direct`) sets `resume: None` on
   `SessionLaunch::Agent` for `AntigravityAcp`, relying on `SessionLaunch::resumable_without_cli_template()`
   (`crates/farhelm-proto/src/session_launch.rs:505-537`) so `has_resume()` is `true` and Restart re-runs `start` while
   resuming the conversation over ACP.
2. Untouched consumer `crates/gui/farhelm-gui/src/approvals/model.rs:750-810` (`launch_facts` and `resume`) was never
   updated for `resumable_without_cli_template()`:
   - At line 777: `if runs == Runs::Start { facts.push(boxed("command", &launch.display_command())); }` skips `command`
     for `Runs::Resume` (`ApprovalAction::Restart`, line 560).
   - At line 780 & 804–810: `resume(launch)` calls `launch.display_resume()`
     (`crates/farhelm-proto/src/session_launch.rs:482-499`), which returns `None` whenever `resume` is `None`, and maps
     `None` to `Fact::Words("resume command", "none")`.
3. Consequently:
   - On `ApprovalAction::Launch` / `LaunchWithPrompt` / `LaunchWithAgentWrapper` / `LaunchEnvironment` for
     `AntigravityAcp`, the card shows `resume command: none`, contradicting that the session is resumable.
   - On `ApprovalAction::Restart` for `AntigravityAcp`, the card omits `command` completely and shows
     `resume command: none`, hiding the actual start argv (including any `wrapper_prefix` executed by `bash -c` and
     `--dangerously-skip-permissions`) that Restart executes.
4. Violates `CONTRACT/agent-cli-approvals.md` R-PQBQ7 (showing what the launch/resume runs), R-HFCDH (carrying out what
   the card showed), and the blast-radius check for changing `SessionLaunch::Agent.resume` semantics (`R-DHX8N` /
   `R-CWSC0`).
5. **How to verify**: Pass a compiled `AntigravityAcp` launch (with a wrapper prefix and/or YOLO) to
   `approvals::model::facts` under both `ApprovalAction::Launch` and `ApprovalAction::Restart`: both emit
   `Fact::Words("resume command", "none")`, and `ApprovalAction::Restart` emits no `command` box at all.
6. **Fix**: In `crates/gui/farhelm-gui/src/approvals/model.rs` (or via a helper on `SessionLaunch`), handle
   `launch.resumable_without_cli_template()`: on `Runs::Resume`, display `launch.display_command()` (the command Restart
   actually runs, noting protocol resume), and on `Runs::Start`, indicate protocol resume (e.g.,
   `resumes over protocol`) rather than `none`. **possible_cover**: none **proposed_drop**: none

### Triage notes

`g11/f3` suggested `other` for the `resume command: none` inaccuracy; `g12/f3` traced Restart approval cards hiding the
wrapper prefix and YOLO flags and raised the bucket to borderline `highest`/`high`. Recorded in `highest` per unattended
bucket-uncertainty rules.

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g11/f3` (finding, duplicate), group `g11-acp-type-contracts-and-proto`, findings log line 8
- `g12/f3` (finding, verified), group `g12-acp-type-helm-and-supervisor`, findings log line 12
