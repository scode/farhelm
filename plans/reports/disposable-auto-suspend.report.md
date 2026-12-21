# Auto-suspend idle Tensorlake sandboxes

## What this was about

A forgotten sandbox could keep billing indefinitely because Tensorlake counts the helm's open connection as activity.
Farhelm now suspends it after 30 idle minutes by default. This applies both to sandboxes created for a session and to
ones added as hosts, including connected hosts left with no sessions. Change the delay or turn it off in **Settings →
Hosts**. The choice saves immediately and travels with exported settings. Podman containers stay out of automatic
suspension.

## Things you should know

- **The whole sandbox freezes.** You stop paying for CPU and memory, but still pay for snapshot storage. Resume is
  manual. Turning off Farhelm's timer leaves Tensorlake's disconnected idle timeouts in place, 30 minutes for a session
  sandbox and 24 hours for an ordinary host on Usage Credits.
- **Waiting counts as idle.** The helm checks the live session list again before suspension. Running or unknown status
  blocks it, even when the UI shows a running session as blocked. So do an incomplete check, a busy or unverifiable
  shell tab, pending approval on the asking host, and work such as provisioning, uploads or a grouped Stop and suspend.
  Typing restarts the timer. Moving the pointer doesn't. A restart of the helm or a reconnect starts a fresh interval.
- **Status can be wrong.** An active agent misread as waiting can freeze after a quiet interval. Tunnel traffic and
  detached background jobs aren't independent activity signals. Conversely a persistent shell helper can keep a sandbox
  running. If uninterrupted background work matters, turn off the timer. A failed suspend is logged and retried with a
  delay, so the timeout isn't a spending limit.
- Hosts and suspended sessions show the time and distinguish manual Suspend, Stop and suspend and idle suspension.
  Repeating Suspend preserves a known reason. Old timestamps have no recorded reason. For an external suspension Farhelm
  can show when it noticed it. Quitting after a request reaches Tensorlake but before the result is saved can also leave
  the reason unknown.
- Only the helm–supervisor protocol changes (107 to 108 on this stack). Existing terminal and agent host protocols stay
  intact.

## Open questions and possible follow-ups

This finishes Wave 1 alongside the sidebar deletion error fix
([#5832](https://github.com/scode/farhelm/pull/5832/changes)). I found no remaining Wave 1 dependency blocking the
recipe work. Hosts now expose one shared environment view. Running cost, Stop, starting a stopped host and automatic
suspension each have explicit provider policies. The new shared logic doesn't infer billing from placement, host type or
account settings. The navigation rail can count a disconnected host as potentially billing while the timer requires live
evidence. Confirmed suspension clears that count. Grouped Stop stays protected even if the desktop stops waiting for the
reply.

I recommend planning Wave 2 in one sitting as separate plans. Start with creation consent tied to the work disclosed and
recipe readiness per place. Both creation paths need those facts, and even a setup retry can involve either ownership
model. Then unify Add host and New sandbox while preserving differences in cleanup and timeouts, make build progress
visible at launch, and address recipe maintenance separately. I'd leave installing the selected agent for a later
sitting because custom images, availability and permission to install software are still unsettled. I removed the
completed TODO and left the effort brief and scheduling for review.

The next docs refresh should correct the Tensorlake sandbox guide, Stop and Resume guidance, restart survival guidance
and agent status overview. They still describe manual suspension only or status as cosmetic. Code plans leave these
pages to the docs flow.

## PRs

- [#5834](https://github.com/scode/farhelm/pull/5834/changes) records suspension reasons and reports shell activity.
- [#5837](https://github.com/scode/farhelm/pull/5837/changes) suspends idle Tensorlake sandboxes from the helm.
- [#5840](https://github.com/scode/farhelm/pull/5840/changes) adds the setting and explains suspensions and billing.

## Checks run, reused and skipped

I used `python3 scripts/record-test-run.py` on Linux with pinned `cargo nextest run --lib -E …` selections (four slots,
no retries). The plan record `plan/disposable-auto-suspend` has the full selectors. Counts below are per run and
overlap.

- Reused protocol, preferences, bundle and migration coverage from `df0dd6e5` (1,100 passed,
  `ab2b4ccb-9bc1-4476-972d-21c6c64a9c08`) and process, migration and provider cases from `76b9d268` (309 passed,
  `81b0e9d4-457d-49d8-b3ba-ca35ec9058a9`) where those paths stayed unchanged. Rechecked lifecycle attribution after a
  failed Resume at `b0d309f6` (`6564486c-d8da-42cc-9fda-d81c0e833fd0`).
- Reused `5174fd7f` helm and protocol checks (109 passed, `1c3130ea-16df-4b83-bc7b-26da3530bf0b`) for the unchanged
  timer, admission, approvals, uploads and grouped Stop behavior. Reused `e49cf64a` GUI selection (677 passed,
  `fb384282-0908-4ae6-8999-b03b99a05d5e`) for unaffected settings and wake behavior and `317ccee6` navigation rail and
  attention checks (83 passed, `b1e6caaf-c3a1-4b62-9198-c79452d6a9c9`) because the later changes leave the count and
  attention rules alone.
- At `0da1c6f4`, all 317 selected helm and GUI tests passed (`e0e286ab-f692-46a5-868b-df29e63c09ec`), covering
  attribution, setup retries, launcher warnings, accessibility, search and save failures after the wording changes. The
  full `python3 scripts/check-gui-goldens.py --update` passed (`7e8a1a86-ee16-44cf-8fe8-8baba0f608d2`). Only the image
  references changed afterwards.
- `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` scoped to helm and GUI, test-delay checks,
  fragment format and TODO checks passed. Earlier Clippy runs covered the unchanged supervisor at `b220415c` and
  protocol at `5174fd7f`. The spec and instruction checks had zero errors, 413 spec warnings and one old archive heading
  warning.
- `scripts/summarize-test-runs.py` found all 25 selected records. Two development builds failed to compile and two
  attempts at the new failed-Resume test exposed incorrect test expectations. Those were fixed and rerun. Three
  interrupted recordings lack complete results. I excluded these attempts from passing evidence and kept the details in
  the plan record.
- I skipped live billed sandboxes, the full release suite and installer checks. The tests exercise the timing, process
  checks and provider responses with controlled fixtures. Actual provider billing and a real cloud suspend/resume cycle
  remain unverified. The broader release suite would add packaging and platform checks without resolving that gap. No
  installer changes.

## Review gate

Opus 5.5 High reviewed each PR. Fixes included checking shell children running under another user, preserving the reason
after a failed Resume, and guarding uploads and checkout recovery. The five-part whole-stack spec review found clipped
launcher help and a missing link from process detection to the idle policy. Both were fixed and verified by a two-part
delta review. Gemini 4 Neon High reviewed the in-app wording once across the stack. I addressed all ten findings,
including the misleading Off tooltip, and kept explicit save timing and unknown attribution. Both final delta reviewers
cleared the revised wording, search and screen reader changes at `0da1c6f4`. The image reference update was checked
locally.

### Landing

#### What else landed

This plan was the only one in its round. Since its stack was based, main gained the sidebar fix that shows why deleting
a sandbox or container failed (#5832), a test fix that registers the session's host in pending launcher tests (#5831),
two Antigravity research notes and their effort brief (#5838, #5844, #5845), a wording change to the planning
instructions about protocol bumps (#5841), and bookkeeping. The rebase had two textual conflicts, both in shared
bookkeeping: the spec history file, where main and this plan each added entries (the landing kept main's first, then
this plan's), and the TODO list, where main and this plan each removed a different entry (both stay removed). Neither
needed a decision. The sidebar delete-error fix touches the same sidebar code that learns about idle suspension here;
the landing and a separate reviewer read the two changes together and found no interaction. Nothing else on main touches
what this plan relies on. Main did not bump the protocol, so this plan's bump to 108 stands as the report says.

One interaction to know about, not a defect in this plan: the Antigravity interface audit that landed the round before
found that Farhelm cannot yet tell reliably when an Antigravity turn ends. Idle suspension relies on session status, so
an Antigravity session still working between turns can show as waiting, and its sandbox can then be suspended mid-work
after the idle delay. That is a case of the report's "Status can be wrong" bullet. The maintainer accepted that risk for
all agents when approving the idle rule at planning (R-0AT2H); the pending Antigravity turn-timing plans are where it
gets better.

#### The landing's spec review

It ran in full on the rebased stack, across five reviewers, because the rebase resolved conflicts and main had gained
code changes. It found nothing that needs the maintainer and no broken behavior. It asked for text corrections, listed
below. The landing made them and verified them locally: they change no behavior, and a check of which spec rules apply
found none beyond those already reviewed. The one exception was the fix to the status-detection comments below, which
lives in a file the full review had not read and so brought three more spec files into scope. A separate reviewer
checked that fix, and the whole stack against those three files, and asked only for one rule citation, which the landing
added and verified locally.

#### Fixes the landing made

- **Tunnels and downloads don't count as activity.** The idle rule listed what keeps a sandbox awake but did not say
  that traffic through a forwarded port or a file download does not. A user relying on a tunnel alone could be surprised
  by a suspension. The rule now says so, and that the tunnel works again after Resume (in #5837, R-AM9XZ). Its list of
  enforcing tests now also names the two tests that cover the live check before suspending.
- **A stuck status keeps the sandbox billing.** The rule on status-driven suspension explained only the risk of a wrong
  "waiting". It now also says the converse: a status stuck at running or unknown keeps a connected sandbox running and
  billing until the status changes or the user suspends it (in #5837, R-0AT2H). This states existing behavior and the
  report's own caveat; it adds no new promise.
- **Typing-delay wording.** This plan, as planned, narrowed the general status promise from "status never gates or
  delays interaction with the terminal" to "status never gates or delays the user's typing". The rule on how status is
  sampled, and its code comment, still quoted the older, broader promise; both now quote the narrowed one (in #5837).
- **Stale code comments.** The sidebar's attention code said a routine suspension is one the user or the provider chose;
  it now includes Farhelm's idle timer. Two comments in the supervisor's status detection called a stale status reading
  cosmetic, which idle suspension makes untrue; they now say auto-suspend reads it (all in #5837).
- **The suspended session's message.** The spec quoted an older version of the suspended session's message; it now
  quotes what the app shows: "… is suspended. This session will continue when it resumes." (in #5840, R-HBM0E).
- **The desktop parity notes.** The notes comparing the desktop app with the old web app still said a paused container
  can only read "Suspension noticed at …", because the helm did not record Farhelm's own container pauses. This plan
  changed that, so the notes now say a container paused through Farhelm's Suspend or Stop and suspend reads "You
  suspended it at …", and one paused outside Farhelm reads "Farhelm noticed the suspension at …" (in #5840).

#### Left over

- **User docs pages are stale.** The Tensorlake sandbox guide, Stop and Resume guidance, restart survival guidance and
  the agent status overview (the executor's list), plus the Hosts settings page, which the landing found, still describe
  manual suspension only or call status cosmetic. The landing did not edit them because code plans leave docs pages to
  the docs flow.
- **One new rule is enforced by review only.** The rule that Farhelm never suspends Podman containers automatically
  (R-655AB) names no test. It holds today because only the Tensorlake provider opts in to automatic suspension; a test
  would make it mechanical. Left for a follow-up because it adds coverage, not a fix.
- **Shell tabs may never count as idle on some kernels.** To confirm a shell tab is idle, Farhelm reads a list of the
  shell's child processes that Linux provides only when the kernel is built with a particular option. Without it, every
  open shell tab counts as busy, so a sandbox with a shell tab open would never auto-suspend and would keep billing. It
  does not affect a sandbox with only agent sessions. Nobody has checked whether Tensorlake's kernel provides the list;
  that needs a live sandbox, which a landing's checks do not use, so the landing left it for a follow-up that checks
  one.

#### Checks

Checks run now, on the rebased stack on the latest main. The runtime suites and Clippy ran at the rebased tip before the
landing's text fixes; the static checks ran again on the final revision that merged:

- `python3 -B scripts/spec-for check` (no errors)
- `cargo fmt --all -- --check`, `dprint check` on every changed Markdown file,
  `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
  `python -B scripts/check-test-sleeps.py` (no delay without a rationale) and `git diff --check`
- on an arm64 Linux test machine: `cargo clippy --workspace --all-targets -- -D warnings`
- on the same machine, through `python3 scripts/record-test-run.py` (four nextest slots, no retries):
  - `cargo nextest run -p farhelm-helm --lib`: 2,297 passed, 2 ignored tests skipped
    (`2d9f3e20-28c8-426b-a530-32e0da3f9c14`)
  - `cargo nextest run -p farhelm-proto --lib`: 377 passed (`2b549eea-9da6-497a-91db-99f3fa3215ae`)
  - `cargo nextest run -p farhelm-supervisor --lib`: 2,127 passed, 12 ignored tests skipped
    (`00afdee4-5122-427c-ada8-8b66dcb62436`)
  - `cargo nextest run -p farhelm-gui --lib`: 4,571 passed (`917b9c26-39e8-46cb-bbd0-43ca348f8f82`)
- locally: `python3 scripts/check-gui-goldens.py` passed (`83952250-f418-4b30-836d-bd3b98583b49`)

After the landing's fixes, `spec-for check --warnings` on the touched files found no error, and a check of which spec
rules apply found none beyond those the reviews covered. Those fixes change only spec text, Markdown notes and code
comments that name no new identifier, so the Clippy and test runs above still cover the merged code. After the merge,
the landing confirmed that main matches the tested tree outside the plan queue's own files.

Reused: none. The executor's runs used its pre-rebase base, and the rebase brought in main's code changes, so the
landing ran the full library suites of the four crates the plan touches rather than reusing narrower selections.

Skipped: browser, end-to-end, installer and live Tensorlake tests. The plan's behavior lives in the helm, the protocol,
the supervisor's listing and the desktop app, which the library suites and the goldens cover, and nothing on main since
the stack's base changes how those interact with a real sandbox. Billing and a real suspend and resume cycle remain
unverified, as the executor's report says. On-demand CI was skipped because landing does not require it.
