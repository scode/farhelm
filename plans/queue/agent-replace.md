# Let an agent replace other sessions

## Goal

An agent can do what the app's **Replace** and **Replace with…** do to a session other than its own: start a fresh
session on the same host, in the same folder and managed checkout, then delete the old one. The command is
`farhelm agent replace`.

The maintainer's request, 2026-12-31, in their words:

> I went ahead and replaced those sessions with Claude Code sessions using low reasoning. I would like to be able to do
> this through an agent in the future. When I want to do something like, "Hey, replace all of the executors that are
> currently on Codex with Claude Code, or the other way around, etc.," I want to be able to do that entire replacement
> by just asking an agent. [...] In this case, I mean replace, as in hitting the "Replace" button in the GUI. I'm not
> saying a fresh checkout. I'm saying replace the agent in the same managed checkout.

And on approvals: "let's not do the single approval covering a whole batch thing."

Accepted when:

- On a host that may start YOLO sessions without asking,
  `farhelm agent replace --session <id> --agent claude --model <model> --effort low --permissions yolo --stop-if-running`
  ends, after the user's approval, with a new session of that kind in the old session's folder and checkout, under its
  title, in its group, pinned and muted as it was, and with the old session gone. It prints the new session's ID.
- `--permissions` takes every mode that `agent create` takes for that agent, YOLO included, so an agent can replace a
  session without weakening its permissions.
- Without launch flags it repeats the old session's saved launch. Workspace trust follows the host's current setting.
- Run once per session, it replaces any number of them. Each gets its own card, unless the asking host already lets its
  agents act without asking.
- On a host that asks before YOLO, a YOLO or command launch is refused without a card and nothing changes, also when it
  would only be copied from the old session. Agents have no override there.
- An agent asking to replace its own session is refused, with a reason and a way forward.
- When more is running than the card showed, or the old session has a Farhelm command in flight, nothing starts.

## Decisions already made

Settled with the maintainer:

- One session per request and one card per request. No batch card and no multi-session form.
- Other sessions only. Replacing the asking session stays unsupported, as deleting it is.
- Seeing each session's model, effort and permissions in the agents' list is the separate plan
  `agent-session-launch-settings`, which runs after this one. Nothing here depends on it.
- No release note.
- Each PR is reviewed by one fresh Opus agent at high effort.
- Launch flags describe the whole new launch, as for `agent create`. Nothing is kept from the old launch. An omitted
  permission is the new agent's default, which can differ from the old session's in either direction. That default is
  fine only because the agent can state the permissions. In the maintainer's words: "we need to make sure that the agent
  can specify the permissions so it can properly replace an existing session. We have not achieved our goal if agents
  are forced to create new sessions in guarded mode or whatever default is."
- The two host permissions that let agents act without asking cover Replace, and so do the agent YOLO rule and the card
  for an agent-chosen prefix. There is no new permission.
- The card, its consent and the partial-result message are as the new rules under "Must change" say. That message names
  session IDs to the agent. When the old session remains or may remain, the notices bell also says so, by name and
  without IDs.
- A copied launch follows the host's current workspace trust setting, as an agent's Clone does.
- The card warns when this app window holds an unsent draft or recovery text for the old session. An agent's Replace can
  still lose text when no card is shown, and text typed after the card was answered, as its Delete can. The old
  session's prompt box isn't locked meanwhile.
- If the session open in the app is replaced by an agent, the app treats it as deleted elsewhere. It opens a session by
  the ordinary automatic choice, normally the one visited before it, and the replacement otherwise just appears in the
  list.

Planner's choices:

- `--title`, `--prompt` and `--prompt-file` aren't launch flags. With only those, the saved launch is copied under a new
  title or with a first message.
- There is no `--host`, `--cwd`, `--gh`, `--conversation` or `--idempotency-key`. Replace never moves a session
  (R-8885F) and never resumes a conversation. After a success the old session is gone, so a key could only replay a
  request that can't be repeated. After a partial result or a lost reply a retry could start a second replacement, so
  the reply and the manual say to check the sessions first.
- `--template` stays, because `agent create` takes it and it is the only way to give custom permission flags.

## Implementation outline

Extend the existing operations. Don't build a second create-then-delete.

- **The operation** is `do_replace_session` in `crates/farhelm-helm/src/sessions.rs`. The app's two forms stay as they
  are. Add an agent form for both the copied and the described launch. Unlike `ReplaceWith`'s create body, which is
  compiled again after the question, it carries exactly what the card showed: the resolved launch with its trust
  settled, the pinned folder, the title, the prompt, the wrapper facts, and the source launch to compare with when
  copying. `AgentEnvironmentCreate` and `clone_for_agent` already pass an approved launch past compilation this way. For
  an agent:
  - the create has `CreateOrigin::Agent`, so the agent YOLO rule runs again at dispatch and no launcher default or
    recent setup is taught;
  - the whole operation is pinned to the connection whose live reading the card showed;
  - the old session's waits for environment launches are kept, not ended, as an agent's Delete does
    (`LaunchWaits::Keep`);
  - its error kinds and wording are its own (below).
- **Checked before anything starts.** A Delete refuses a busy target at no cost. A Replace that finds out only when it
  removes the old session leaves two agents in one checkout. So the create request gets an optional field that names the
  source and its Delete guard. Before creating, the supervisor asks whether the guarded Delete would be refused, through
  the code behind `prepare_session_delete` (`service/handlers.rs`) and not through a list of its checks: with an
  unconditional guard most refusals come from its second half, `prepare_teardown`. This form changes nothing. It doesn't
  mark the session as being deleted, and it refuses a source whose launch was never confirmed before looking further,
  because settling that launch's records can end it and a failed create must leave the old session untouched (R-5ET5A).
  It refuses in the same way, without settling anything, when the startup process in any other launch record of the
  source, a tab's included, may still be running. Delete would end that process and go ahead. This check may not. It
  also tries the source's agent-request fence without waiting. The check belongs in `check_create_launch`
  (`service/core.rs`), after the seal and the user manager and under the source's lifecycle claim, where bulk Replace
  already checks its source. Release the claim before the launch. The removal checks again. Don't reuse `bulk_replace`:
  it refuses every session that can resume, which is what this command is for. When two sessions ask to replace each
  other, the one that acts while the other still waits is refused with nothing started. The other can then go ahead.
  This fixes `review_feedback_queue/replace-creates-before-unremovable-source-check.md` for agents only: narrow that
  item to the app's Replace, and keep its index line in step.
- **The handler** in `crates/farhelm-helm/src/agent_requests.rs`:
  1. Resolve the target. Refuse the asking session by comparing resolved (entry, session) pairs, and a session in an
     environment when the asker is outside it (`do_replace_session` doesn't refuse that itself).
  2. Read the target live. Derive the guard with `agent_delete_guard`.
  3. Resolve the launch. With launch flags or a template, first compare the template's stored host and folder with the
     source as R-JCMPE does (the host by install identity, the folder by the same text ignoring trailing slashes) and
     refuse one that would move the session. Refuse any repository or recipe, as the app's Replace with does, because it
     asks for a new checkout or environment. `agent_launch::resolve` would otherwise let the source's folder and host
     silently win. Do this where `confine_create` runs, but don't copy its test, which refuses every template that names
     a place. For an asker inside an environment, a template with a host or a recipe gets R-S521F's fixed refusal first.
     Then resolve with the source's host and folder. Without them, copy the stored launch. Refuse one that can't be
     copied before any card, pointing at launch flags on this same command: sessions from before launch kinds, Cursor
     and old Grok. Refuse a retired containerized session in both forms; it supports Delete only.
  4. For a copied launch, judge the stored words with the agent YOLO rule first, then apply the host's trust policy, as
     `clone_for_agent` does. A copied wrapper prefix counts as the agent's own. Check a first message against the copied
     launch with `validate_initial_prompt` before the card. `agent_launch::resolve` does that only for a described one.
     The YOLO refusal (`agent_refusal` and `permission_advice` in `crates/farhelm-helm/src/yolo_guard.rs`) tells a
     replace that the old session is unchanged and that the agent should ask the user to choose: turn on the host's
     setting, or accept a non-YOLO mode, given as `farhelm agent replace` with `--agent` and `--permissions`. The agent
     must not fall back to a weaker mode by itself. It never points to `farhelm agent create`, which would leave the old
     agent running beside a new one in the same folder. For a saved non-YOLO launch that Farhelm can't verify (R-6HYAQ),
     it points instead to the same agent, permissions and other choices given as launch flags on
     `farhelm agent replace`, which weakens nothing. The agent asks the user only if it doesn't know them.
  5. Pin the folder in both forms: the live folder must still resolve to the old session's recorded directory
     (`canonical_cwd`). Otherwise refuse before the card. Show that directory and launch in it. Ask the supervisor with
     `canonical_launch_directory`: `pin_trusted_approval_cwd` skips launches without trust. A session with no recorded
     directory (an older row) has nothing to compare, so pin what its folder resolves to now and don't say on the card
     that the checkout stays. The exact-text folder check of the app's form would refuse a session started through a
     symlink, so it doesn't apply here.
  6. Ask through `approve_launch`, which already checks the endpoint, consent, the YOLO rule, the prefix and the
     connection before and after the wait. Give `LaunchApproval` an optional "replaces" part (target, guard, whether it
     uses a managed checkout) that makes it build the Replace card. Don't write a parallel check-ask-check sequence.
  7. Act. Turn the supervisor's two "needs more consent" refusals into ordinary conflicts, as `agent_delete` does.
- **Results.** On success save any cleanup notice in the notices bell, as for an agent's Delete, and give the agent only
  its text. After the new session exists, a failure is a conflict when the old session is known to remain, and outcome
  unknown when its removal is unconfirmed. It is never reported as unavailable or internal, since either invites a retry
  that starts a third agent. `ReplacementExists` already knows which one applies but turns the cause into text, so carry
  the new session's ID and the flag to the agent reply. That reply names both full IDs first, because the CLI cuts long
  refusals at the end, then the sandbox or container if there is one, and says not to run replace again. The host's
  reason follows, introduced as why the old session wasn't removed, so that "try again" in it reads as deleting that
  session again. Keep a Podman warning in it (R-WJ1HG). Build the reply at the outermost layer, so that neither
  `environment_retained` nor an error context can put words before the IDs, and bound the reason so that the relay
  doesn't replace the reply as too large (R-HPPNW). That includes a failed copy of the group, pin or mute. The bell gets
  the app's own wording without IDs through the existing late-Replace notice whenever both sessions remain or may
  remain, even if the agent's reply was timely, because the helm can't tell whether the command is still listening. If
  the create itself gets no answer, the new ID is unknown. The reply then names the old session and the sandbox or
  container, if there is one, and says that the old session wasn't removed, that a replacement may have started, and to
  look for it first.
- **The card** is one new `ApprovalAction` variant, `Replace`, since no existing card shows both halves. It carries the
  target, the guard, whether it uses a managed checkout, whether Restart could still resume its conversation (from the
  guard's own live reading, since the app's filtered list can lack the session), the host name, folder, title, full
  launch, prompt, and whether an agent-given prefix needs its own Allow. The app builds it from the parts that the
  Delete and launch cards use, in `crates/gui/farhelm-gui/src/approvals/`. It offers the same answers as a create or
  delete card, with no Always allow when the prefix needs direct approval. It promises that the checkout stays only
  because step 5 verified the folder. Delete's sentence about the folder going to the trash doesn't fit here. It also
  says when Restart could still resume the old conversation, which the user then loses in Farhelm, and when this window
  holds unsent text for the old session. Read that text live with `drafts::replacement_loss`, and restart the answer
  pause when the warning changes (R-4VRJV).
- **The wire** gains one `AgentVerb`, one `AgentReply` (the new session and the Delete outcome) and the create field
  above, so the protocol version goes up. Extend the relay's exhaustive matches, its bounds on text fields and its
  self-target refusal.
- **The CLI** reuses `LaunchFlags` without the destination flags. It prints the new ID on stdout and
  `replaced <old id> with <new id> "<title>"` on stderr, then any cleanup notice. After a lost reply the shared advice,
  "check the session's current state", would send an agent into a retry, because the old session still looks unchanged.
  For a replace, every place that adds that advice (the relay, the helm and the CLI) says to look in
  `farhelm agent sessions` for a second session with the same title and folder before trying again. The hidden,
  always-refused `--confirm-yolo` isn't part of `LaunchFlags`, so declare it on replace too. Its refusal
  (`refuse_confirm_yolo` in `crates/farhelm/src/main.rs`) is shared by the creating verbs and suggests a fresh
  `farhelm agent create` in a non-YOLO mode. On replace it says instead to drop the flag and, on a host that asks before
  YOLO, to ask the user to choose between the host's setting and a non-YOLO mode. Its doc comment names replace too.
- **Environments** follow Delete. From inside, only sessions of the same environment, and only the session is removed.
  From outside, a session in an environment is refused.
- **Permission help.** `crates/gui/farhelm-gui/src/hosts/settings.rs` says which actions the same-host switch covers.
  Add replacing. So do the card's help for that answer (`OWN_HOST_HELP` in `approvals/model.rs`) and the manual's two
  lists of those actions. The folder-trust help in `crates/gui/farhelm-gui/src/settings/agent_trust.rs` says that a
  Replace that reuses the saved command keeps its trust choice. Limit that to a Replace in the app (R-ZASES), and change
  `settings/tests.rs::every_trust_switch_says_which_launches_it_covers` with it.
- **The manual** (`crates/farhelm/src/agent_instructions.rs`) explains the verb, when to prefer Restart, Clone or
  Replace, that the conversation isn't carried over, that launch flags describe the whole new launch, what omitted
  `--permissions` means for each agent and that a prefix is dropped, to ask the user before replacing with launch flags
  when their request doesn't say which permissions to use (a plain copy keeps the saved ones), never to choose weaker
  permissions than the user asked for, also after a YOLO refusal, that custom permission flags can't be given as flags
  and need a template that has them, that a host asking before YOLO refuses such launches, and how to work through
  several sessions one at a time, stopping at the first failure that leaves two sessions. After a lost reply it says to
  look for two sessions with the same title and folder before trying again. Its existing YOLO paragraphs, which name
  create, clone and spawn and suggest a fresh `farhelm agent create`, name replace too. For a replace they say to use
  `farhelm agent replace` with launch flags, never `farhelm agent create`.

Not wanted: a batch form, a replace queue, a retry store, resuming the old conversation, a new permission, or a change
to what the app's Replace does.

### Suggested PRs

1. The create field and the supervisor's check, with the protocol bump and their rule. It can be tested in the
   supervisor alone.
2. The Replace card: the approval action, the app's card, its tests and any golden images.
3. The command end to end: helm, relay, CLI, manual, permission help and the remaining spec edits. If a release shipped
   PR 1's protocol version before this lands, bump it again with the new verb and reply (R-62WE3). Put the agent form of
   `do_replace_session` in its own PR below if that reviews better.

The last one removes the TODO entry "Let an agent replace other sessions". In `TODO.md`'s "Let an agent delete its own
session" and in the comment on `restart_replacement_advice` (`crates/farhelm-proto/src/lib.rs`), it replaces the
citations of R-RAFEN as the last section says.

### Tests

Use the existing tests of Delete, Clone and Replace as the seams. Cover at least:

- a copied and a described launch; a new title or first message with a copied one; group, pin and mute carried over;
- the trust setting, a custom agent's registration or the old session's stored launch changing while the card waits;
- a tab opened between the Allow and the create, a target with a command in flight, one with an unreadable launch
  record, one whose processes or scopes can't be checked, one whose launch was never confirmed, also after a supervisor
  restart left it a startup placeholder (test the recorded outcome, whatever the guard), and one with a tab whose launch
  never finished: no new session exists afterwards, and the failed attempt leaves the old session untouched, a tab's
  startup process included, also with `--stop-if-running`. A running session whose terminal doesn't answer, with
  `--stop-if-running`, is replaced as its Delete would be. Two sessions replacing each other at once: neither ends up
  with an extra one;
- something starting after the create: both sessions remain and the reply names both;
- each removal failure after the create (refused, never sent, reply lost), with a long supervisor reason: the IDs come
  first and survive the cut, also inside an environment, a Podman warning is kept, and none reads as safe to retry; a
  create that gets no answer (also inside an environment, where the reply names it), and a lost reply;
- a session started through a symlink, and one whose symlink was retargeted, in both forms, with trust and without (a
  shell); a session with no recorded directory;
- a denied card and a failed create leaving the old session untouched;
- self refusal in the relay and the helm, with the bare and the full ID, and a same-numbered session on another host
  accepted;
- legacy, Cursor, old Grok and retired containerized sources: no card, and a remedy this command can follow; a first
  message for a copied command, Goose, Pi or custom-agent launch: no card; every YOLO refusal names `agent replace`,
  never `agent create`, and one that offers a weaker mode says to ask the user first. That includes the refusal of
  `--confirm-yolo`. A copied Guarded launch that can't be verified names the launch flags and asks for no weaker mode;
- every permission mode `agent create` accepts for each agent, given to replace, is the one on the card and in the new
  session's stored launch, and an omitted one gives that agent's default;
- a template that repeats the session's host and folder (with a trailing slash too), and ones that name another host,
  another folder, any repository or a recipe, also from inside an environment;
- both host permissions with same-host and other-host targets; the YOLO rule for described and copied launches; the
  prefix card;
- inside and outside an environment;
- the bell: the cleanup notice on success, one entry when both sessions remain or may remain, also when the asking
  command was killed, and nothing when no replacement started;
- the card's rendering, also for a target missing from the app's filtered list, including what it says about the
  checkout, the lost conversation and unsent text;
- the CLI's output and its unknown outcome;
- a table test over every `AgentVerb` saying whether the same-host permission covers it and whether the YOLO rule
  applies, since those rules are hand-kept lists today.

## Running this plan

### The checkout

The plan runs inside a checkout of the GitHub repository `scode/farhelm`. The checkout is the nearest Git worktree or jj
workspace containing the session's working directory (a `.git` file counts as well as a `.git` directory); never try an
enclosing one after the nearest fails. First confirm that one of its remotes points at that repository. If none does,
stop before the resume protocol, write nothing, and say that the plan must be started from a checkout of the project.
Every project path in this file is relative to the checkout's root.

### Resume protocol

The working log is the record `plan/agent-replace`. After claiming the plan, run
`cargo xtask records path plan/agent-replace` from the checkout root and use `log.md` in the directory it prints
(`plans/.agents/outside-files.md`, "Files outside the repository"). Right after the checkout check, invoke the
`agent-resumeable` skill with that file's absolute path. If the log exists, read it and resume where the previous holder
stopped, checking its claims against the repository and the plan's open PRs, which win. If it doesn't exist, this is a
fresh start. `plans/.agents/executing.md`, "Executing one plan", governs claiming, pushing, blocking, delivering and
closing.

### Execution mode

No-workhorse. Never send a unit of your own decomposition to a weaker model or a lower effort than your own. Never
invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`. If galaxy-brain is already active, this file is
the maintainer's instruction to stop it. Sub-agents at your own model and effort are fine and worth considering where
they finish the work sooner at the same quality. Agents that could conflict may use separate worktrees or jj workspaces
whose results you merge back. You own the stack and every PR.

Exempt from the rule against delegating: the sub-agents `plans/AGENTS.md`, "Sub-agents this file requires", lists (the
resume check, the cold reads, the whole-stack spec-compliance review and the user-facing text review), the per-PR review
gate and the scope reassessment review. A model with no native sub-agent type is launched through
`scode-harness-shellout`.

### PRs

Build one linear stack with the `jjstack` skill, on `main@origin` or on this plan's own open PRs when it resumes, never
on another plan's. Bookmarks are `plan/agent-replace/<nn>-<short-name>`. Keep PRs bite-sized without churn: code added
in one and deleted in a later one means the stack should have been shaped differently. Correct a PR by restructuring it,
not by stacking a correction on top; that covers all of this plan's open PRs, including ones an earlier run built. PRs
stay drafts. Never mark one ready and never merge.

Follow `AGENTS.md` for commit messages, changelog fragments and validation, and `.agents/test-authoring.md` for tests.
The release note section below doesn't replace the fragments. Never edit `plans/`, the docs pages under
`website/src/content/docs/` or `scripts/docs-shots/`. A pointer note in `website/docs-notes.d/` is allowed for a gotcha
that a docs writer could miss.

### Review gate for each PR

Before finishing any PR, have one fresh-context agent on **Opus at high effort** review it. That model and effort are
the maintainer's explicit demand. "Fresh context" means that it starts with none of this session's conversation. Give it
the root of this checkout, the commit range, this plan file, the findings file to write in your scratch directory, and
this charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> plan's acceptance criteria), design (whether the shape of the change fits the codebase and the plan, and whether a
> simpler shape would), and idiomatic code for the languages involved. Report findings to the named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix. Edit nothing and touch no version-control
> state.

Resolve what it finds before moving on. The spec-compliance review is separate and runs once on the whole stack.

### Scope reassessment

Before building a substantial departure from the outline (a new subsystem, a new persistent state, a mechanism that does
the job of an existing one, or a generalization the outline doesn't plan), have a fresh-context agent at your own model
and effort review it. Repeated corrective reviews of one component also call for it before another repair round. Give it
the request, the decisions, the outline, the current diff, and the proposed departure with why it is needed and which
simpler alternative you ruled out, plus this charter:

> Identify where this plan does more than the user needs, and where it duplicates a mechanism the repository already
> has. For each substantial new mechanism, explain which requirement makes it necessary and whether an existing facility
> or narrower supported behavior would suffice. Where the plan builds something that does substantially the same job as
> an existing mechanism, say whether that mechanism could be reused as it stands or generalized to serve both uses, or
> whether keeping them separate is better because sharing would blur two different contracts, and what generalizing
> would cost; never propose generalizing beyond the uses the plan actually has. Weigh the two against each other: a plan
> is not simpler for copying a mechanism, and not better for generalizing one nobody else needs. Propose the smallest
> coherent design that avoids needless duplication. Challenge planner-authored requirements; identify any simplification
> that would change an explicit user requirement or repository constraint, and mark any reuse-versus-duplication choice
> that is a close judgment call rather than clear-cut. Report concrete findings and alternatives, or say no unnecessary
> complexity or duplication was found. Do not manufacture objections, add safeguards to justify an unnecessary
> subsystem, or add abstraction to justify a generalization. Write findings to the supplied private file; change no
> product files or VCS state.

Sub-agents get bounded units within the outline. One that finds it needs an unplanned mechanism leaves that part out and
reports it. A close reuse-or-duplicate call within the agreed scope is yours to make after the reassessment, logged as
DECISION.

### Resource watchdog

Mandatory. Right after the resume protocol and before the first delegation, start the `scode-build-goal` skill's
`scripts/watchdog` (resolve its symlinks; its module docs describe each subcommand) and keep it running for the whole
run.

- **Watch.** The status file is `farhelm-plan-agent-replace-watchdog.json` in the parent directory of this checkout.
  Pass each of these to `sample` as `--path`: the checkout root, the home directory, the system temp directory, the
  status file's directory, your scratch directory, and any worktree or build directory you later create on another
  filesystem (restart the sampler with it added). Keep the 60 second interval and the default alert levels.
- **Claude Code.** Run `watchdog observe --status <file>` under one Monitor and
  `watchdog sample --status <file> --path <dir>...` under a second, both at the maximum timeout. Whenever either is
  re-armed, stop the other and arm both again, observer first, then run `check`. An expiry notice is routine; a monitor
  exit is a monitoring failure.
- **Codex.** Arm `watchdog observe --status <file> --exit-on-event` first and then the sampler, as two separate runs
  through the `skillette-codex-wake-on-exit` mechanism, then run `check`. The observer exits with status 10 on an event;
  acknowledge it and arm a fresh one. After a `STALE`, also stop the hung sampler with `wake-on-exit stop`, act on any
  alert in its `stdout.log`, and arm a new one. Stop only this session's own runs, through their handles.
- **Act.** On `ALERT`, `WORSE` or a failed resource `check`: launch nothing new, remove worktrees and build caches this
  run owns, wait for or kill the sub-agent most likely responsible, and resume once `check` passes. If nothing you own
  frees enough, log it as a blocker and keep launches paused. On `STALE`, `ERROR`, a monitor exit or a `check` that
  fails on heartbeat age: pause launches, restart the sampler (after stopping a hung one, so two never write one status
  file) and run `check`. A sampler that dies again before its first sample is logged as a blocker and not retried before
  the next natural boundary. Run `watchdog check --status <file>` before every new workload and at natural boundaries.
- **Prove it first.** In each session, before the real monitors, use throwaway status files in scratch with
  `--interval 5`: a sampler with `--synthetic-alert` delivers an `ALERT`; one killed through the `pid` in its status
  file is reported as an exit; one with `--stall-after 2`, watched by an observer armed first, gives `STALE` within two
  intervals. Stop them afterwards.
- **Fallback.** If the harness has neither mechanism or it fails that proof, log it, run the sampler as a background
  process and rely on `check`. Don't poll on a timer. Without `deno` there is no watchdog, and launches pause.
- **Lifecycle.** Log the handles, the status and watched paths and the delivery mechanism, and carry them in every
  handoff. If the heartbeat is still fresh when a session starts, stop the earlier monitors through their handles, or
  else the `pid` in the status file, before arming your own. Run `check` before the first launch after a resume. Stop
  your monitors when the plan closes.

### Decisions and questions while running

Log each major design decision as it happens, labeled DECISION, with the alternatives. Resolve ordinary forks within the
agreed scope yourself and log them. Remove planner-invented machinery that the requested behavior doesn't need.

Nobody watches the conversation. Never ask the maintainer anything there, not even an optional question or an offer.
Every fork is decided and logged, or it is a block. Things to know and possible follow-ups go in the report. Block, as
`plans/.agents/executing.md`, "Executing one plan", step 10, describes, when the remaining work needs a wider scope, a
weaker guarantee, leaving out something required here, or a rule change that needs the maintainer and isn't confirmed in
this file or its `## Decisions`. Finish independent work first.

### Done

Every PR of the stack exists as an open draft and has passed its review gate, together they meet the acceptance
criteria, and the latest `## Decisions` entry, if any, is satisfied. Then run the closing steps of
`plans/.agents/executing.md`, "Executing one plan", step 11.

## Spec compliance

Planning baseline: `9d8742a69`. The whole-stack review before delivery is `plans/.agents/executing.md`, "Executing one
plan", step 11, run once for the stack. `.agents/spec-compliance-review.md`, "Repeating a review", decides whether
anything is reviewed again. A rule change that needs the maintainer and isn't listed here is a block.

### Must honor

- Authority and approvals: R-STXSN, R-F64VS, R-JF35D, R-BEJTJ, R-KT45S, R-PKF9T, R-TFNPP, R-5V5T8, R-E5YEC, R-YB8NV,
  R-0HEFD, R-KWAT6, R-J5RH7, R-M9ZA5, R-P5Y0N: what the two host permissions reach, and the card's answers.
- R-KMZV5, R-6HYAQ, R-GYDYA, R-P9FQE, R-KWDGS, R-A6DQV, R-YT3VF, R-3G11V, R-6H6E6, R-B42JS, R-YA7TT, R-6PJ1J, R-RRFDG,
  R-5F6PH: the agent YOLO and prefix rules run before the card, after it and at dispatch, on the original words. No
  override. A template's prefix is the user's.
- R-QWGG7, R-MGFDA, R-VMD4Q, R-83Q6H, R-0HJQN, R-33B77: Claude (Farhelm) consent, trust and hook setup checks.
- R-6CE4M, R-XC261, R-F2SRF, R-YB868, R-DYWG3, R-VRPSF, R-DCZBK, R-3C414, R-DKHMF, R-EAHTC: what the card showed is what
  runs, on the connections it was shown for.
- R-FAE6X, R-6FZ3Q, R-KFTC9, R-C5WEG, R-WEFWM, R-B9RH8, R-CA3FM, R-P3E9Z, R-07RYQ, R-ZTSHZ, R-V21EK, R-N9C6S, R-34SJ0,
  R-C4JRZ, R-EGXWB, R-6PA0Z, R-GF2M4, R-EN4P4, R-HCTK3: the card's facts, escaping, answer pause, focus and seat.
- R-MSEN9, R-9BG71, R-T55JR, R-SBZ3E, R-7KJS4, R-A4QZ1, R-A24HN, R-80P3Q, R-HHW48, R-BE18C, R-4QCZA, R-399SH, R-M429Y:
  consent covers only what was shown, the removal carries the guard, nothing is forced, and the marked-Replace fields
  aren't used.
- R-CR7XB, R-HXPNJ: Skip session confirmations concerns the app's own prompts and never answers an agent's card.
- R-FHFW5, R-P62NG, R-8885F, R-94924, R-JCMPE, R-J31VM, R-FG7RX, R-FZD2N, R-GBQAC, R-5PSB5, R-0X06T, R-CPW3S, R-AVVY5,
  R-4NS6X, R-05VEM, R-D3VHJ, R-2K7GT, R-S3KVR: what Replace keeps, carries over and ends.
- R-2RVX3, R-HPYP7, R-FYFY9, R-6BR2C, R-SKATX, R-MCT2Z: launches that can't be copied are refused with a remedy.
- R-Q543M, R-CDEEH, R-NQHRB, R-H4WEE, R-MNKMN: a copy takes the stored launch whole.
- R-ZTZX0, R-3WWNF, R-WCNA4, R-DAWVX: an agent's launch follows the host's trust policy.
- R-HVVWM, R-64YSH, R-4DWBD, R-WKNSN, R-215W0, R-P4V7C, R-BA5NJ, R-ACPZM, R-EPJHB, R-Q9RWS, R-AZKKN, R-4WMR6, R-GGHZ4,
  R-DSP39, R-RP52A, R-YT3JS, R-N5PTQ, R-82KPV: flags and templates resolve as for create.
- R-HTJXG, R-83CE3, R-26DT9, R-EA1D2, R-2MM5W: prompt limits, and only a newly given prompt is sent.
- R-0S4WZ, R-DA72H, R-WX9YP: nothing is taught to the launcher.
- R-6HNVR, R-D5TWK, R-W0R12: no path resumes a conversation, and nothing is replaced without the user's permission.
- R-53E06, R-A0TVB, R-S521F, R-P0J9P, R-JM131, R-J23JK, R-8WQ9G, R-E9HP7, R-D59F5, R-NNPK9, R-9XTR3, R-MSM0D, R-SQ92G,
  R-ZKWC6, R-JB4S7, R-ADKGZ: confinement before any card, and the environment is kept.
- R-AHEN3, R-657YV, R-VG710, R-B227N, R-MZC01, R-Z74K5, R-QYJS7, R-N51DP, R-716X2, R-7MK1E, R-9XYYK, R-D11RG: relay
  budgets, bounds and self refusal. The verb mutates and may wait for the user, and launches no environment.
- R-66SF7, R-56C4C, R-MBTTZ, R-8K281, R-HPPNW, R-6DFVM, R-0GZCQ, R-DEQC2, R-WN0VK, R-VQ08N: failures say what is known.
- R-GHG95, R-BHMV9, R-AF6SM, R-62WE3, R-5ED51, R-Y8JWQ, R-5V0X2: new wire variants and fields come with a version bump
  and no workaround.
- R-S6GA7, R-CWTPV, R-VZZNA, R-R73TB: both halves stay in one helm operation that outlives its asker.
- R-74JV4, R-VZ9N7, R-FYHV7, R-CJASV: one saved cleanup notice, with no app-only fields in the reply.
- R-JTDPH, R-XY671, R-CD77R, R-15NM7, R-B37QE, R-6P0SX, R-20Q1W, R-48TET, R-DZJJT: full, entry-bound IDs.
- R-TFNEP, R-0M53W, R-B77ZX, R-41NWD, R-ZZXEG, R-ZD671, R-A2BX8, R-V6CP2, R-6W088, R-GAA80, R-T5BK9, R-AC1JV, R-23SV0:
  the manual covers the verb, and no taught spelling changes.
- R-48XTJ: no branch on one agent in shared code.
- R-HFCDH, R-87DJZ: an approval still acts after its command was killed, and the relay's budget covers both halves.
- R-3J0VK, R-CEY1Z, R-DMF0C, R-A2RY0, R-EJ80N: the check before the create keeps Delete's lock order and refusals.
- R-WJ1HG, R-1E79V: a failed removal still reports its Podman warning to the agent and on the old session.
- R-6B2BH, R-GBEB2: where the app goes when the open session is removed.
- R-4W7XQ, R-MH24P, R-TN5FC, R-6CA7Y: omitted settings are the new agent's defaults, the remembered prefix is left
  alone, and a user's own trust option in custom flags still counts.
- R-RASGT, R-AR07K, R-H7DBX, R-GB5BP, R-QHSGV, R-YSDNY, R-K5YDV: folder checks, older sessions, prompt files and help.
- R-AAJ6Z, R-TQG7C, R-JA8WQ, R-REJAN, R-6DGH0, R-TV19V, R-V4DS0, R-XERM0, R-BT402, R-1G8HH, R-86HKJ, R-TD4PH, R-3FF5Q,
  R-WXA72: one reading behind guard and card, confinement errors, a template's prefix, the card's shape, recording the
  result.
- R-8H1WV, R-NXJE0, R-ZGZWJ, R-R6TZG: what each waiting header names, how long values are cut, the line above the
  answers, and warnings that reach assistive technology.
- R-RH61W, R-PNGFN, R-T0VGE, R-3R2PJ, R-RWJSJ, R-4R0NA, R-CYK8Y, R-D4D9C, R-8TVE4: the helm composes the launch, flags
  mean what they mean for create, and what passes the YOLO rule.
- R-MARCS, R-JTD92, R-EEMBV, R-6BWN3, R-JGQCF, R-1N89H: the check before the create settles nothing and keeps Delete's
  refusals, an agent gets no override, and a failed removal may leave partial progress.
- R-V6QWK, R-9972H, R-ZTKTN, R-N9EVV, R-RQJ4A: a failed read before the create is safe to retry, outcome classes stay on
  the agent's path, and the forwarded session claim adds no trust.
- R-P845M, R-ENS24, R-VG5KV, R-2ET33: the app's Replace with keeps its own checks.

### Must change

"Confirmed" marks wording the maintainer approved on the planning page. Everything else follows from the settled
behavior. Mint new rules' IDs when adding them. Unless marked otherwise, each edit goes in the PR that adds the command.
Where a rule has both a summary and a detail section that say the quoted words, change both.

**`CONTRACT/agent-cli-core.md`**

- R-RAFEN, current: "There is no `farhelm agent replace`." Remove the promise and retire the ID.
- New, successor. No current rule. Summary: "`farhelm agent replace` starts a new session on an explicitly named
  session's host, in its folder and managed checkout, then deletes that session. A session cannot replace itself
  (R-1SZ6C)." Detail: "One request names one session. The conversation isn't carried over. The new session takes the old
  one's group, pin and mute (R-GBQAC). Limits for environments are in R-CH25D and R-2YMN1."
- New, card rule. No current rule. Confirmed. Summary: "The Replace card names the session to be deleted, what deletion
  can stop, what happens to its checkout, any conversation Restart could still resume, any unsent draft or recovery text
  this window holds for it (R-WP6AH), and the whole new launch. A changed connection or copied launch, a busy target or
  more running than shown refuses with nothing started when Farhelm sees it before creating. Seen only when removing the
  old session, it leaves both and the reply says so." Detail: "The deletion half follows the Delete card (R-WEFWM,
  R-C5WEG) and the launch half the launch card (R-PQBQ7, R-AWCHE, R-HMFAM, R-2Q33Z). The host checks the session against
  the card after the Allow and before the create, and again when it removes the old session (R-SBZ3E). Say that the
  checkout stays only when the folder is still the recorded one (R-J31VM)."
- New, partial outcome. No current rule. Confirmed. Summary: "A failure after the new session started exits nonzero,
  prints nothing on stdout and names the new and the old session's full IDs first, then the sandbox or container that
  was kept, if any. It says whether the old session remains or its removal is unconfirmed, and not to run replace again.
  The notices bell tells the user too, without IDs. A lost reply means the outcome is unknown." Detail: "The IDs come
  first because the tail can be cut (R-6DFVM). When the old session remains, the remedy is `farhelm agent delete`. When
  its removal is unconfirmed, it is to check `farhelm agent sessions` and delete the old one only if it is still listed.
  A failed copy of the group, pin or mute is reported the same way. None of these is ever reported as safe to retry. If
  the create itself gets no answer, the reply names the old session, then the sandbox or container that was kept, if any
  (R-MSM0D, R-ZKWC6), and says that the old session wasn't removed and that a replacement may have started. Then, and
  after a lost reply, the advice is to look in `farhelm agent sessions` for a second session with the same title and
  folder before trying again, because the old session still being listed doesn't show that nothing started. The bell
  entry is saved even when the reply was timely, because the agent may no longer be listening (R-HFCDH)."
- R-NP5JC: "rename, stop, restart and delete any session named by id, the asking session included except for Delete"
  becomes "rename, stop, restart, replace and delete any session named by id, the asking session included except for
  Replace and Delete". Detail's last sentence: "Delete and Replace of the asking session are refused (R-1SZ6C)."
- R-YJHT6: "agent delete refuses a session" becomes "agent delete and replace refuse a session".
- R-91RPV: summary becomes "Agent delete and replace refuse a target that has an agent command still in flight, instead
  of waiting. Replace checks before it creates and again when it removes the old session." Detail: "two sessions
  deleting each other" becomes "two sessions deleting or replacing each other".
- R-1SZ6C: "A session cannot delete itself" becomes "A session cannot delete or replace itself".
- R-M2GWR: "A lost agent-delete reply" becomes "A lost agent-delete or agent-replace reply".
- R-XSZ2K: summary becomes "Agent delete and replace use the app's teardown and notices, and always also put any cleanup
  notice in the notices bell."
- R-C5WEG: "Stop and Delete cards" becomes "Stop, Delete and Replace cards".
- R-FEWG9: "A session an agent creates or clones appears" becomes "A session an agent creates, clones or starts by
  replacing another appears".
- R-TFNEP, which follows from the maintainer's answer on permissions: summary, added at the end: "For replace, tell the
  agent to state `--permissions` when it describes a new launch and never to choose weaker permissions than the user
  asked for (when to ask is in detail)." Detail, added: "For replace it tells the agent to state `--permissions` when it
  describes a new launch, to ask the user when their request doesn't say which to use, and never to choose weaker
  permissions than the user asked for, also after a YOLO refusal."
- R-6CH56: "`farhelm agent create` and `clone` print only the new session id" becomes "`farhelm agent create`, `clone`
  and `replace` print only the new session id". Detail, added: "Replace's stderr line names both sessions and is
  followed by any cleanup notice."

**`CONTRACT/agent-cli-launch.md`**

- New, launch rule. No current rule. Confirmed. Summary: "With a launch flag other than `--prompt` or `--prompt-file`,
  or with `--template`, agent replace resolves the whole new launch as `agent create` does and keeps none of the old
  launch. Otherwise it copies the stored launch, changing only workspace trust (destination policy). Host, folder and
  checkout always stay. A template may repeat the host and folder. One that names another, or any repository or recipe,
  is refused, because those ask for a new checkout or environment. The title stays unless `--title` or a template sets
  it." Detail: "An omitted permission is the new agent's default, which can differ from the old session's in either
  direction, and an omitted wrapper prefix is dropped. `--title` isn't a launch flag. A first message that the copied
  launch can't take is refused before the card (R-83CE3, R-26DT9). A session whose stored launch can't be reused (from
  before launch kinds, Cursor or old Grok) is refused before any card, pointing at the launch flags; a retired
  containerized session is refused either way. A copied wrapper prefix counts as the agent's own (R-H87KX). A folder
  that no longer resolves to the old session's recorded directory is refused before the card (R-FEC0R). A session with
  no recorded directory uses what its folder resolves to now."
- R-M69AZ: "`agent create` and `spawn` take the launcher's fields as flags" becomes "`agent create`, `agent replace` and
  `spawn` take the launcher's fields as flags". Detail, added: "Replace takes none that choose a destination."
- R-CJ1T5: "`agent create`, ordinary `spawn` and" becomes "`agent create`, `agent replace`, ordinary `spawn` and".
- R-2Q33Z: "A create's or template's approval card" becomes "A create's, replace's or template's approval card". Detail:
  "Both prompt-bearing cards, a launch with a prompt and a template with a prompt, render" becomes "Every prompt-bearing
  card (a launch, a replacement or a template with a prompt) renders". Summary, "and a launch that sends one says so in
  its heading" becomes "and a launch or replacement that sends one says so in its heading". Detail, "The heading of a
  launch that sends a first message" becomes "The heading of a launch or replacement that sends a first message".
- R-1K3Z6: "Prompt-bearing create cards and template cards" becomes "Prompt-bearing create cards, Replace cards and
  template cards".
- R-N1E3P: "for create, spawn or template writes" becomes "for create, spawn, replace or template writes".

**`CONTRACT/agent-cli-approvals.md`**. The first six are confirmed.

- R-RS4TZ: in the covered verbs, "`restart`, `delete`" becomes "`restart`, `replace`, `delete`".
- R-6QGPK: "stopping, restarting and deleting sessions across hosts" becomes "stopping, restarting, replacing and
  deleting sessions across hosts".
- R-050NV: "create, spawn, clone, rename, stop, restart and delete" becomes "create, spawn, clone, rename, stop,
  restart, replace and delete".
- R-PSRNR: "The YOLO rule for create, clone and spawn still applies" becomes "The YOLO rule for create, clone, replace
  and spawn still applies".
- R-8C1PK: "an agent's create, clone or spawn that is YOLO or is any command launch" becomes "an agent's create, clone,
  replace or spawn whose launch is YOLO or is any command launch". Detail: "The rule covers `--inherit-agent`." becomes
  "The rule covers `--inherit-agent` and a replace that copies the old session's launch."
- R-H87KX: "through clone or `--inherit-agent`" becomes "through clone, replace or `--inherit-agent`".
- R-PQBQ7: "Launch and Restart cards" becomes "Launch, Restart and Replace cards".
- R-AWCHE: "Launch and restart cards show" becomes "Launch, restart and Replace cards show"; "shell launch cards name"
  becomes "shell launch and Replace cards name". Detail: "Shell launch cards name" becomes "Shell launch and Replace
  cards name".
- R-HMFAM: "on launch and Restart cards." becomes "on launch, Restart and Replace cards."; "On Claude (Farhelm) launch
  and Restart cards" becomes "On Claude (Farhelm) launch, Restart and Replace cards". Detail: "both cards show the
  pinned folder (the bound session folder on Restart)" becomes "these cards show the pinned folder (the bound session
  folder on Restart, the old session's recorded folder on Replace)"; "a trusted launch card names" becomes "a trusted
  launch or Replace card names"; "Both say repository hooks" becomes "All say repository hooks"; "On a Codex (Farhelm)
  launch or Restart with no override" becomes "On a Codex (Farhelm) launch, Restart or Replace with no override".
- R-KWDGS, which follows from the maintainer's answer on permissions: summary, added at the end: "For an agent's Replace
  it instead says that the old session is unchanged and tells the agent to ask the user to choose between that setting
  and a non-YOLO mode, never to pick the weaker one itself (a copy that isn't YOLO is in detail)." Detail, added: "For
  an agent's Replace the refusal names `farhelm agent replace`, never `farhelm agent create`, which would leave the old
  agent running beside a new one. When the launch isn't YOLO and only its copied command can't be verified, nothing has
  to be weakened: it tells the agent to repeat the replace with the same agent and choices as launch flags, and to ask
  the user if it doesn't know them."
- R-HB607: detail, "on `farhelm spawn`, `farhelm agent create` and `farhelm agent clone`" becomes "on `farhelm spawn`,
  `farhelm agent create`, `farhelm agent replace` and `farhelm agent clone`". Add replace to the test
  `the_yolo_override_is_refused_under_both_names`.
- R-4WE27, R-Q0PSB: no edit. The help texts they require change with the code.

**`CONTRACT/agent-cli-environments.md`**. The first two are confirmed.

- R-CH25D: "rename, stop, restart and delete act only on sessions in the same environment; a session still cannot delete
  itself." becomes "rename, stop, restart, replace and delete act only on sessions in the same environment; a session
  still cannot delete or replace itself."
- R-2YMN1: "cannot delete a sandbox or container session" becomes "cannot delete or replace a sandbox or container
  session". Detail: "only the user deletes" becomes "only the user deletes or replaces".
- R-G6MD5: "An agent deleting another session in its environment removes" becomes "An agent deleting or replacing
  another session in its environment removes".

**Other product parts**

- R-9H18Q (`CONTRACT/sessions-restart.md`), confirmed: append to the summary "An agent's Replace is answered on its
  approval card or by a host permission instead (R-RS4TZ)." Add to the detail: "The card names unsent text this window
  holds for the session (R-WP6AH). Accepted gap: under a host permission an agent's Replace asks nothing, as its Delete
  does. It can lose that text and, with `--stop-if-running`, close open terminal tabs or replace a session whose last
  status is unreliable. Text typed after a card is answered can be lost too."
- R-WP6AH (`CONTRACT/attachments.md`), confirmed: summary, "on exit and Replace, even with confirmations skipped"
  becomes "on exit and on a Replace the user starts, even with confirmations skipped. An agent's Replace warns only on
  its card. Text written after the answer, or when no card is shown, can be lost (accepted gap)".
- R-0HQSX (`CONTRACT/direct-agents.md`) and R-DEXZZ (`CONTRACT/sessions-lifecycle.md`), confirmed: "While Replace runs"
  becomes "While a Replace the user started runs". In R-0HQSX, "warn before Replace strands" becomes "warn before a
  Replace the user starts strands", and its detail's "Replace locks the source chat's live editor as soon as the user
  confirms it, including Replace with and bulk Replace (R-DEXZZ)." becomes "A Replace the user starts locks the source
  chat's live editor as soon as they confirm it, including Replace with and bulk Replace (R-DEXZZ). An agent's Replace
  never locks it, even after the user allows its card." In R-DEXZZ's detail, "From confirmation of Replace or Replace
  with, keep" becomes "From confirmation of a Replace or Replace with the user started, keep".
- R-FEC0R (`CONTRACT/launcher-flow.md`), confirmed: add to the summary after "Retargeting the alias cannot redirect
  it.": "An agent's Replace does this for every launch, with or without trust. It uses the old session's recorded
  directory and refuses before asking if its folder now resolves elsewhere. A session with no recorded directory uses
  what its folder resolves to now." Detail, new paragraph: "An agent's Replace pins the folder whatever the agent,
  launch kind or trust setting, because its card says that the checkout stays. The helm resolves the old session's
  listed folder on its host and compares the result with the directory recorded when that session was created. The card
  and the launch use that directory. Without a recorded one the card doesn't say that a checkout stays."
- Opening the replacement, in `CONTRACT/sessions-lifecycle.md`, `CONTRACT/launcher-flow.md` and
  `CONTRACT/session-view.md`, confirmed:
  - R-WPQ75: "A completed Replace opens its replacement" becomes "A completed Replace the user started opens its
    replacement". Detail, added: "An agent's replacement just appears in the list (R-FEWG9)."
  - R-T99SW: "Replace and Replace with open the replacement" becomes "Replace and Replace with started in the app open
    the replacement".
  - R-H7K1G: "Replace selects its replacement" becomes "A Replace started in the app selects its replacement". Detail,
    added: "After an agent's Replace, the open session counts as deleted elsewhere (R-269TH), so the app opens a session
    by the ordinary automatic choice (R-6B2BH). That is normally one visited before. It is the replacement only when
    that choice lands on it, for example when no other session is listed."
  - R-V4P1S (`CONTRACT/keyboard-focus.md`): "a Replace whose source is still selected" becomes "a Replace started in the
    app whose source is still selected". Detail, "A Replace whose source is still the selected session selects" becomes
    "A Replace started in the app whose source is still the selected session selects".
- R-5ET5A (`CONTRACT/sessions-lifecycle.md`), confirmed: summary, "the reply (past the reply deadline, the notice in the
  notices bell) says" becomes "the reply (for the app past the reply deadline, the notice in the notices bell) says",
  and "The helm logs both full IDs instead of showing them." becomes "The app's message shows no session ID and the helm
  logs both. An agent's reply names both full IDs." Detail, "The message shows no session ID. The helm logs both full
  IDs." becomes "The app's message shows no session ID. The helm logs both full IDs. An agent can act only on an ID, so
  its reply names both. A result that leaves or may leave both sessions is also saved in the notices bell, without IDs,
  even when the reply was timely, because the agent may no longer be listening (R-HFCDH)."; "Past the reply deadline,
  the notice in the notices bell says so instead" becomes "For a Replace started in the app, past the reply deadline the
  notice in the notices bell says so instead".
- R-QK6P5 (`CONTRACT/sessions-lifecycle.md`), confirmed: "Replace copies the stored launch exactly" gains ", except that
  an agent's Replace recomputes workspace trust (R-ZTZX0)".
- R-JRBR8 (`CONTRACT/launch-agent-options.md`), confirmed: "Plain Restart and Replace answers that reuse the saved
  command keep the stored trust choice" becomes "Plain Restart and the app's Replace answers that reuse the saved
  command keep the stored trust choice".
- R-ZASES (same file), which follows from the same answer: "plain Restart or reused-command Replace keeps its saved
  trust choice" becomes "plain Restart or the app's reused-command Replace keeps its saved trust choice". Detail, "Plain
  Restart and a Replace that reuses the saved command keep the saved trust choice (R-JRBR8), unlike Restart with and
  Replace with." becomes "Plain Restart and a Replace in the app that reuses the saved command keep the saved trust
  choice (R-JRBR8), unlike Restart with, Replace with and any Replace an agent requests (R-ZTZX0)." The help becomes
  "Plain Restart and a Replace in the app that reuses the saved command keep the session's saved trust choice."
- R-A2A3P (`CONTRACT/session-status-row.md`), which follows from the confirmed R-9H18Q: summary, "and its Delete and
  Replace always ask" becomes "and its Delete and Replace in the app always ask".
- R-JW1F1 (`CONTRACT/launch-agent-options.md`): "Usual Replace answers, agent clone and inherited spawn copy the stored
  command" becomes "Usual Replace answers, agent replace without launch flags or a template, agent clone and inherited
  spawn copy the stored command".
- R-QTED7 (same file): "plain Replace, `farhelm agent clone`" becomes "plain Replace, `farhelm agent replace` without
  launch flags or a template, `farhelm agent clone`".
- R-4VRJV (`crates/gui/farhelm-gui/src/approvals/INTERNALS.md`), in the card's PR: summary, "tab count or freshness, a
  custom agent's displayed name" becomes "tab count or freshness, a Replace card's warning about unsent text, a custom
  agent's displayed name". Detail, "A change in the Stop information, in a custom agent's displayed name" becomes "A
  change in the Stop information, in a Replace card's warning about unsent text, in a custom agent's displayed name".
  Test it beside `stop_facts_pause_every_answer_without_moving_the_bar`.
- R-2PHC8 (`CONTRACT/sessions-lifecycle.md`): "Known gap: when the source is" becomes "Known gap in the app's Replace:
  when the source is". The paragraph gains "An agent's Replace checks its whole guard before creating as well."
- R-3SVK0 (`CONTRACT/sessions-delete.md`): summary becomes "An agent-requested Delete (`farhelm agent delete`) or
  Replace (`farhelm agent replace`) that succeeds always puts its Delete notices in the notices bell as well as in the
  agent's answer, even when its reply is timely. R-WJ1HG says where a failed removal puts a Podman warning." Detail:
  "any other cleanup warning the Delete reports" becomes "any other cleanup warning the Delete, or Replace's removal of
  the old session, reports"; the paragraph on a failed Delete says the same of a Replace whose removal fails, and gains
  "An agent's Delete that fails or can't be confirmed answers the agent alone. So does a Replace that started nothing.
  One that leaves or may leave both sessions is also saved in the bell (R-5ET5A)."
- R-CP3RF (same file), confirmed: summary, "if the reply had already timed out, so is the reason the operation failed or
  could not be confirmed" becomes "if the reply to the app had already timed out, so is the reason the operation failed
  or could not be confirmed, and so is any agent's Replace that leaves or may leave both sessions". Detail, "A failure
  or unconfirmed outcome is saved only when the client had stopped waiting; a timely one is in the reply alone." becomes
  "For the app, a failure or unconfirmed outcome is saved only when the client had stopped waiting; a timely one is in
  the reply alone. For an agent, R-3SVK0 says what is saved."
- R-BBMQG (same file), confirmed: summary, "or, for one that ended after its reply deadline," becomes "or, for one that
  ended after its reply deadline or an agent's Replace that leaves or may leave both sessions,".
- R-W9SPS (`CONTRACT/notifications-notices.md`), confirmed: "An agent's Stop, Restart, Rename or create answers the
  agent." becomes "An agent's Stop, Restart, Rename, Delete or create answers the agent. So does its Replace, and one
  that leaves or may leave both sessions is also saved here (R-5ET5A)."
- R-EY4Z6 (`CONTRACT/durability-and-upgrades.md`): "Plain Replace, `farhelm agent clone`," becomes "Plain Replace,
  `farhelm agent replace` without launch flags or a template, `farhelm agent clone`,", and the remedies gain "launch
  flags or a template for `agent replace`".
- R-HPYP7 (`CONTRACT/harness-cursor.md`), R-FYFY9 (`CONTRACT/harness-grok.md`): "plain Replace, `agent clone` or
  `spawn --inherit-agent`" becomes "plain Replace, `agent replace` without launch flags or a template, `agent clone` or
  `spawn --inherit-agent`".
- R-DSG87, R-MBYYR, R-YKTKW (`CONTRACT/session-identity.md`): "Full-ID self-Delete and self-Prompt" gains
  "self-Replace"; "Create, clone and spawn print full IDs" gains "replace"; "Create, clone and interrupted-create
  replies" gains "replace".

**`SHARED/running-sessions.md` and `crates/SHARED/agent-relay.md`**

- R-TR19B: "Self-Delete and self-Prompt compare" becomes "Self-Delete, self-Replace and self-Prompt compare".
- R-3GFG3: summary becomes "An agent's Delete or Replace tries the target's agent-request fence without waiting and is
  refused with Conflict when it is held; a user's Delete and Replace still wait." Detail, added: "Replace tries the
  fence before its create and again at the removal." "UI deletion and Replace keep" becomes "The app's Delete and
  Replace keep".
- R-4TE2D: "a UI delete or Replace waits on that fence, while an agent delete refuses at once if it is held" becomes "a
  user's Delete or Replace waits on that fence, while an agent's refuses at once if it is held". Detail: "a user's
  Delete or a Replace" becomes "a user's Delete or Replace"; "An agent delete does not wait" becomes "An agent's Delete
  or Replace does not wait".
- R-XMMNT: "a user's Delete or a Replace" becomes "a user's Delete or Replace"; "An agent's Delete does not cause this."
  becomes "An agent's Delete or Replace does not cause this."
- R-568QD: summary becomes "Self-delete and self-replace are refused at both relay and helm before any card or
  dispatch."
- R-66SF7: detail, "with a remedy that says to look at the session before retrying:" becomes "with a remedy that says to
  look at the session before retrying (for a Replace, to look in `farhelm agent sessions` for a second session with the
  same title and folder, because the old one can look unchanged):".
- R-KC3RE: "for create/clone/spawn, the YOLO rule" becomes "for create/clone/spawn/replace, the YOLO rule", and the same
  list in the detail.
- R-MT5QX: "Before relaying an agent create" becomes "Before relaying an agent create or replace". Detail, added: "A
  replace's templates and launch flags get the same bounds, and a destination in its flags is refused."

**`crates/farhelm-helm/`**

- `src/agent_requests/CONTRACT.md`:
  - R-1QASV: "The four lifecycle verbs (rename, stop, restart, delete)" becomes "The five lifecycle verbs (rename, stop,
    restart, replace, delete)". Add to its exceptions: "Replace's refusals that point to an app control name the
    command-line way instead, and its partial outcome names both IDs." Detail: "The one shared refusal reworded for the
    command line is the supervisor's `ErrorKind::RestartNeedsStopConsent`: its wording asks for a confirmation a command
    line cannot give (R-R73TB)." becomes "Two kinds of shared refusal are reworded for the command line. The
    supervisor's `ErrorKind::RestartNeedsStopConsent` asks for a confirmation a command line cannot give (R-R73TB).
    Replace's refusals that point to an app control, and its partial outcome, use the command line's own words.";
    "Delete's override refusals change" becomes "Delete's and Replace's override refusals change".
  - R-P0J9P, detail, after "or a recipe target;": "replace refuses any template that sets a host or a recipe target the
    same way;".
  - R-AG9QY: "Creating verbs answer with the distinct `Created` tag" gains ", and Replace with its own,".
  - R-9EWET: "Agent Deletes never pass through" becomes "Agent Deletes and Replaces never pass through".
  - R-24Q9F: "an agent's Delete of a session-owned target is refused" becomes "an agent's Delete or Replace of a
    session-owned target is refused before any card".
  - R-GX2TV: "until a user's Delete or a Replace of the asking session" becomes "until a user's Delete or Replace of the
    asking session". Detail: "A user's Delete or a Replace's removal of the asking session ends the wait early" becomes
    "A user's Delete, or a user's Replace's removal, of the asking session ends the wait early", and "An agent's Delete
    does not." becomes "An agent's Delete or Replace does not."
  - R-2Y9AW: "A confined Delete of another session" becomes "A confined Delete of another session, or a confined
    Replace's removal of one,".
- `src/approvals/CONTRACT.md`: R-W22M9, "Stop and Delete cards" becomes "Stop, Delete and Replace cards". R-2RM4X, "A
  Delete card" becomes "A Delete or Replace card".
- `src/sessions/`:
  - R-WBB7X, confirmed: "Log both full session IDs instead of showing them." becomes "Log both full session IDs and show
    neither in the app; an agent's reply names both." Detail: "They show no session ID." becomes "In the app they show
    no session ID."
  - R-APG16: "A Replace's reply carries" becomes "A Replace's reply to the app carries". Detail, added: "An agent's
    reply carries only the notice's text (R-CJASV)."
  - R-43TD4: add "An agent's Replace uses the same operation with the already resolved launch its card showed
    (R-6CE4M)."
  - R-QT4W7: add "An agent's Replace also checks the rest of its guard, and that no agent command is in flight on the
    source, before creation. It has no displayed failed run, and its card covers stopping whatever runs when
    `--stop-if-running` was given."
- `src/notices/CONTRACT.md`, R-068V0: "an agent's Stop, Restart, Rename or create add nothing here" gains ", and an
  agent's Replace adds only its cleanup notice and a result that leaves or may leave both sessions (R-5ET5A)". Summary,
  "A timely failure adds nothing to the notice history." becomes "A timely failure adds nothing to the notice history,
  except an agent's Replace that leaves or may leave both sessions (R-5ET5A)." Detail, "A timely failure carries its own
  text in the reply and adds nothing to this history." becomes "A timely failure of an app request carries its own text
  in the reply and adds nothing to this history. An agent's Replace that leaves or may leave both sessions is saved as a
  problem even when its reply was timely, because the agent may no longer be listening (R-5ET5A, R-HFCDH)."

**`crates/farhelm-proto/`**

- New, `CONTRACT.md`, "Session fields", in PR 1. No current rule. "An agent's Replace names its source and Delete guard
  on `CreateSession`. The supervisor refuses before creating when the guarded Delete would refuse, when an agent command
  is in flight on the source, when the source's launch was never confirmed, or when a recorded startup process of the
  source, a tab's included, may still be running. That check changes nothing on the source. It checks again on the
  removal. The hello excludes peers that would ignore it (R-BHMV9)."
- `src/launch/CONTRACT.md`, R-JQWJZ: "For an agent create from launch flags" becomes "For an agent create or replace
  from launch flags". Detail: "for ordinary creates and non-inheriting spawns" becomes "for ordinary creates,
  non-inheriting spawns and replaces that describe a launch".

**`crates/gui/farhelm-gui/src/approvals/INTERNALS.md`**, R-XCBG6, in the card's PR: "Launch and restart permission
chips" becomes "Launch, restart and replace permission chips".

**`crates/farhelm/src/agent/CONTRACT.md`**

- New, beside R-CY42M. No current rule.
  "`farhelm agent replace --session <id> [<launch flags>] [--title ...] [--prompt ...|--prompt-file ...] [--stop-if-running]`
  replaces an explicitly named session; the relay and the helm both refuse a self-replace. It has no flag for a host,
  folder, repository, conversation or retry key."
- New, output. No current rule. "On success replace prints only the new session's id on stdout, and one escaped
  `replaced <old id> with <new id> "<title>"` line and any cleanup notice on stderr."
- R-PQZDH: "delete refuses a live main program" becomes "delete and replace refuse a live main program".
- R-MCNT4: "(waiting for the user, created, a Delete notice, a cut listing)" becomes "(waiting for the user, created,
  replaced, a cleanup notice, a cut listing)".
- R-YM73E: "on `farhelm agent create`, `clone` and `farhelm spawn`" becomes "on `farhelm agent create`, `clone`,
  `replace` and `farhelm spawn`".
- R-PZPBN: add "replace requires only `--session`".
- R-ZZXEG: "the session id that spawn, create and clone print" becomes "the session id that spawn, create, clone and
  replace print".

**Manifests**

- `crates/farhelm-helm/src/agent_requests/CONTRACT.md`: add R-5ET5A, R-8885F, R-FZD2N, R-QK6P5, R-JCMPE and R-WJ1HG to
  `implements_rules`.
- `crates/SHARED/agent-relay.md`: add `sessions-lifecycle` to `parts`.
- `crates/gui/farhelm-gui/src/approvals/CONTRACT.md`: add R-WP6AH, R-9H18Q and R-FEC0R to `implements_rules`.

**History and citations**

- `spec-lore/HISTORY.md`: `retired: R-RAFEN`, naming its successor, and each maintainer answer against its rules
  (R-ZASES with the trust answer, R-A2A3P with the host permissions, R-KWDGS and R-TFNEP with the answer on
  permissions). R-068V0's exception goes in `spec-lore/crates/farhelm-helm/src/notices/HISTORY.md`: a half-finished
  Replace by an agent is saved even after a timely reply. The R-WBB7X exception goes in
  `spec-lore/crates/farhelm-helm/src/sessions/HISTORY.md`. Leave `spec-lore/frozen/` alone.
- The comment on `restart_replacement_advice` in `crates/farhelm-proto/src/lib.rs` becomes: "Name the app, because a
  session can't replace itself through the CLI and a refused Restart shouldn't steer an agent to a command that deletes.
  Pick the control by launch kind (R-EY4Z6)." The sentences it and the supervisor print stay.
- `TODO.md`, "Let an agent delete its own session": cite the successor rule instead of R-RAFEN.

### Concerns

- Wire (R-3BX7G): yes. A verb, a reply and a create field between CLI, supervisor and helm, with a protocol bump. The
  card's new tag stays between the helm and its own app, which are always the same build.
- Persisted state (R-ZM4W8), terminal and agent hosts (R-6D400), fetched or sent data (R-RDJKN), installer, updater, Mac
  bundle and release site (R-C5698): no.
- Running sessions (R-QMPWJ) and the taught command line: a new verb; nothing taught before changes.
- Trust: a copied launch follows the host's current policy. Destructive action: one, with consent as above.
- Outbound connections, credentials: no.
- Per-agent or per-provider branches: none outside the existing dispatch (R-48XTJ).
- Short UI operations: the app gains one card with the existing answer pause. The command may take as long as the user's
  answer, like the other acting verbs.

## Release note

No release note needed.
