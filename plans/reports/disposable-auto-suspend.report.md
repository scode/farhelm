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
