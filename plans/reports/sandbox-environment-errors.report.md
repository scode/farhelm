### What this was about

When a new sandbox or container failed to connect, cleanup could remove the only place to see why. The launch error now
includes the last public connection error available at the 30-second timeout. If there was none, it still tells you the
connection timed out and suggests launching again. Cleanup and retry timing are unchanged.

### Things you should know

- Hosts keeps recovery instructions for machines you can still manage. A failed launch leaves out instructions like
  deleting a host that cleanup is already removing.
- A container status timeout names the machine that runs it. If the machine is local or connected, Farhelm says the
  check didn't finish. A slow check alone doesn't mean the machine is offline. Very long SSH destinations are shortened
  to keep the step and status visible.
- Snapshot builds show a plain description and step count. A failure names the step and keeps the original reason.
- Host and build errors now keep their line breaks, including two more places where deleting a recipe can fail. Screen
  readers get one announcement. Other control characters remain visible as codes.

### Open questions and possible follow-ups

The four reports and their TODO are resolved. The same line-break problem turned up in multiple views, so they now share
one way to display errors. Keep names and other single-line values separate so a host can't insert extra lines there. I
recommend stopping here for this group and reassessing the remaining host and container reports separately. They haven't
been verified and these fixes don't establish that they need the same treatment.

Review also flagged two existing issues outside these four reports.

- If Tensorlake accepts the SSH key during setup but refuses it when the session connects, the user may miss the
  registration tip. The setup check still offers it. Handling the later refusal needs a separate look at how SSH
  failures are classified. The launch message just passes on the public diagnosis.
- SSH sign-in questions and approval dialogs still identify some lines by position. Changing their identity could affect
  how the app tracks those lines when text moves. The plan explicitly left both layouts alone.

### PRs

- [#7409](https://github.com/scode/farhelm/pull/7409/changes) explains snapshot progress, failed steps and timeouts.
- [#7416](https://github.com/scode/farhelm/pull/7416/changes) preserves line breaks in host and build errors.

### Checks run, reused and skipped

- On Linux, all 1,528 selected helm tests passed at `1765bc39`, covering build progress, timeout causes and cleanup.
  This rerun covers the final timeout wording, including a long SSH destination and checks against Hosts.
  `cargo nextest run --locked -p farhelm-helm --lib -E 'test(/^(tensorlake|environment|manager|provisioning|agent_requests|hosts)::/)'`
  (run `543a61cf-6942-45d2-9b3c-58952b6246b4`).
- All 3,880 selected GUI tests passed at `4af452ca`, including text direction and control character handling. After the
  recipe deletion changes, all 163 selected tests passed at `c89b5679`, including both new regression cases. All eight
  Linux screenshot jobs passed at that revision. All 892 captures matched the references. Later edits rewrapped a
  comment and changed helm timeout text outside those scenes. GUI logic is unchanged since those runs. The GUI runs used
  `cargo nextest run --locked -p farhelm-gui --lib` with
  `-E 'test(/^(host_text|settings|launcher|notices|hosts|session_list|session_pane|rail_notices)::/)'` (run
  `2591f2cc-0209-4574-9e64-a10ac24614b7`) and `-E 'test(/settings::.*(recipe|delete)/)'` (run
  `f99c8380-0f47-41e4-9158-d4daff4ca676`). Screenshots used `python3 scripts/check-gui-goldens.py --jobs 16 --update`
  (run `6c1c8055-ed60-4be8-8fa1-5cdfbe995681`).
- Spec, TODO, changelog, instruction, test sleep, formatting and whitespace checks passed. The instruction checker
  flagged two unrelated heading references.
- The Linux worker can't run the macOS text rendering test and no Mac worker was configured. Platform rendering code
  didn't change. The focused suites cover the affected modules, so I skipped the full workspace run.

### Review gate

Opus at high effort reviewed both PRs. The changes following review include keeping the two versions of a connection
error together and covering both recipe deletion paths. The second GUI review found only a comment to rewrap.

The whole-stack spec review found that a long machine name could hide the failed step. The fix passed a separate review.
Gemini 4 Neon reviewed the in-app wording at high effort. I applied all four suggestions to match Hosts when Farhelm
isn't running, SSH is waiting for sign-in, a host is disconnected or deletion failed. The deletion cases use simulated
states because a disposable environment can't currently host a container. A final spec review of those changes found no
issues.

### Landing

Main added **Try now** for unreachable hosts. Both changes reset connection state when changing tunnels reconnects a
host. I kept both resets so the next connection starts without an old retry result or launch error. Hosts still gives
recovery advice for an entry you can manage. A launch that cleans up the entry reports the cause without telling you to
act on a disappearing host.

The other plan in this round handles messages inside chat. I kept both plans' removals from the task list and updated
the remaining counts. The executor's caveats about SSH key refusals and sign-in and approval dialogs still apply.

The independent cross-plan review and the full three-part review of this stack found no product conflict. I fixed and
verified line wrapping in the draft release notes locally. No wording changed.

The SSH worker was unreachable. The recorder ran these checks on x86_64 Linux boats at `4ff4b23f`, the combined tree of
`b5039a74`.

- `cargo nextest run --locked -p farhelm-helm -p farhelm-supervisor --lib -E …` passed all 2,530 selected tests for
  environments, connections, hosts, provisioning, agent requests, direct agents and status
  (881353ae-051f-4397-8b85-16d0b111d644).
- `cargo nextest run --locked -p farhelm-gui --lib -E …` passed all 5,396 selected tests for host text, settings,
  launch, notices, hosts, session lists and panes, and chat (9eefdd25-d93c-40f6-8a91-38ee627ce6b2). Neither selection
  reported runtime skips.
- `python3 scripts/check-gui-goldens.py --jobs 16` matched 892 pictures (926c816f-10bd-446a-9c82-6d53418d0306).

I reused these results on `191483d7` and the final `84e4cab9`. The additional changes on main affected instructions, an
instruction checker and records. Both plans’ patches stayed identical until the release note formatting pass. I skipped
the full workspace suite, live agent sessions and native Mac tests because the interaction was in how the app reports
failures. The selected tests inject those failures and exercise the affected views.

`git diff --check`, `cargo fmt --all -- --check`, `dprint check …`, `python -B scripts/check-test-sleeps.py`,
`python3 -B scripts/todo-picker.py check` and `python3 releasing/check-changelog.py format` passed.
`python3 -B scripts/spec-for check` and `python3 scripts/check-agents-md.py` passed with warnings.
