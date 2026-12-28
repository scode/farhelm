### What this was about

Can Farhelm keep a Claude permission question alive when its reader disconnects, without answering twice or sending a
prompt somewhere unexpected? This investigation adds developer tests only. Direct Claude remains unavailable. Terminal
Claude is unchanged.

### Things you should know

With a real SDK, dummy credentials and one local provider, a replacement client recovered a live Write request and
denied it once. The provider saw one prompt and one tool error. No file appeared. This replaced the host client, not a
Claude supervisor driver. Cold resume would have no such live callback.

Two direct SDK controls ran without the host or wrapper. Both reported the requested mode and denied one Write. In
`default` the client answered one callback immediately. In `dontAsk` it saw no callback. Only the first tool error
carried the client's denial marker. Neither created a file. This establishes the observed difference for this pair,
without identifying every policy decision behind it.

With a scripted peer, a replacement client could also lose part of the transcript. It kept the gap, discarded the old
question and accepted only a fresh complete snapshot. A withdrawal arriving first prevented the delayed snapshot from
reviving the question. After the helper died the host discarded a late answer. The session owner still had to stop a
surviving descendant. An interrupt worked at the correction limit but couldn't pass bytes queued ahead of it.

An earlier isolated experiment sent synthetic prompts to a second local endpoint. No real account or outside service
received them. The denial test uses overrides a subscription launch would have to reject. Neither it nor the fixture's
startup refusals establishes where later subscription prompts would go.

### Open questions and possible follow-ups

The earlier question was whether to pause or finish denial, recovery and defensive startup without further redirection
attempts. The landing monitor chose the narrower study on the maintainer's behalf. That preserved reconnect evidence
while leaving the route unavailable. The previous routing experiment wasn't published. I recorded the negative result. I
can't provide the requested settings and steps for redirecting prompts or credentials, so the repository alone cannot
reproduce that observation. No additional routing tests ran.

I recommend stopping before conversation work. If the study continues, plan only one design decision next. Can a
supported launch profile constrain the destination through later turns and resume, or must this approach be abandoned?
Changes of settings, credentials, provider and wrapper remain unverified under the narrowed scope. A separate authorized
assessment would need an isolated synthetic environment and evidence of the destination throughout. The maintainer can
commission that separately or stop here. Any subscription use still requires an account-risk decision first.

The published cases keep one input and only the Write tool per SDK query. That left cold resume, composed and slash
input, instruction and settings sources, hooks, external tools, automatic permissions, model changes, real child denials
and real callback withdrawal unverified. A future driver would need independent checks for those and for restoring a
question after history loss, which would change the current rule retiring it. No login, billing, subscription or paid
prompts were authorized.

The designated Mac was unreachable over SSH. It remains unverified and ineligible for rollout. When available, use a
disposable checkout with existing Rust, Python 3.13+ and Deno 2.x and run
`python3 -B scripts/run-harness-drift.py --claude-host-proof --scripted-only`. No installation or substitute host was
used.

### PRs

- [#7184](https://github.com/scode/farhelm/pull/7184/changes) Checks one live Write denial after client replacement.
- [#7192](https://github.com/scode/farhelm/pull/7192/changes) Refuses untrusted fixture startup.
- [#7193](https://github.com/scode/farhelm/pull/7193/changes) Checks recovery, stale answers, limits and helper death.
- [#7194](https://github.com/scode/farhelm/pull/7194/changes) Checks adoption across two SSH connections.
- [#7195](https://github.com/scode/farhelm/pull/7195/changes) Adds the separate drift-runner entry.
- [#7196](https://github.com/scode/farhelm/pull/7196/changes) Checks direct default and dontAsk denials.
- [#7197](https://github.com/scode/farhelm/pull/7197/changes) Records evidence and open questions in the effort brief.

### Checks run, reused and skipped

- Linux x86_64, rootless Podman, SDK 0.3.354, CLI 2.1.354 and Deno 2.9.10.
  `python3 -B scripts/run-harness-drift.py --claude-host-proof` passed the startup checks, both direct controls, five
  scripted cases and the wrapped SDK denial with nonlocal networking unavailable
  (`585adb45-348d-4b9e-9fb9-4d91c61a8360`).
- On a disposable Linux worker with self-SSH,
  `python3 -B scripts/claude-host-proof/run.py --scripted-only --ssh-localhost` passed all six cases including two
  independent SSH connections (`916d83bb-a271-4a72-a533-21d1568921d7`). The SSH case at `05ecda4a` still applies because
  the later changes only touched the SDK path, comments and documentation. The first SSH client exited before reconnect.
  Server login cleanup may still have been in progress.
- All nine selected host and supervisor controls at `784fdc29` passed with
  `python3 scripts/record-test-run.py --runner nextest --kind development --selection 'direct agent restart permission gap wrapper controls' --concurrency '4 slots, no retries' -- cargo nextest run --locked -p farhelm --test e2e --test agent_host_entry -E 'binary(agent_host_entry) | test(/queued_prompts_outlive_their_viewer_and_a_supervisor_restart|a_pending_permission_survives_a_viewer_disconnect|a_pending_permission_survives_a_supervisor_restart|the_protocol_survives_the_launch_scope_wrapper|an_output_gap_while_no_supervisor_reads_is_recovered/)'`
  (`ea462fe4-04a9-4f80-a20f-72a9065690e3`). The 39 drift runner tests with stand-ins passed with
  `python3 -B scripts/test-run-harness-drift.py` at `8d7358ad` (`50466e60-f6a3-4e98-b31f-cf8135164597`). No runtime
  skips. These controls still apply because the fixture doesn't change the host or supervisor. The two runner scripts
  and the proof entry point are byte-identical to that revision.
- Rust and Markdown formatting, Deno type checking, lint and formatting, whitespace, instructions, delay and TODO checks
  passed. Spec checks found 366 warnings and no errors. Targeted Clippy passed with `--no-deps`. With dependency linting
  it stopped at an unchanged size difference between variants of `DirectAgentOutput` in `farhelm-proto`. I left that
  unrelated type alone. The full suite and installed vendor tests were unnecessary for a developer-only fixture and
  vendor use was excluded. Mac and route gaps are listed above.

### Review gate

Independent code reviews led to checks through the real untrusted helper entry, a peer withdrawal during recovery, a
discarded late answer and cancellation during recorder startup. Whole-stack spec review at `0081a1af` led to four
corrected host and launch references. Delta review at `7f789aae` covered those and both direct controls. I verified the
remaining trust comment and evidence corrections locally at `d8d570e8`. No product rules changed. No end-user wording
changed, so the in-app wording review did not apply.

### Landing

This lands developer tests and findings about running Claude directly. Nothing in the app changes, and direct Claude
stays unavailable.

This landed second of three plans in the round, after copy-unavailable-drafts and before folder-choice-feedback. An
independent reviewer read the whole change again and found no bug in the tests. Another compared everything landing
together and found no conflict.

**A decision I made for you.** During the plan I chose to narrow the study and to record that Farhelm can't yet promise
where direct Claude sends prompts, so it stays unavailable. I also asked for the settings and steps that sent synthetic
prompts to a second local address. The executor didn't publish them. The plan's log only says that two setups did it:
one with a redirect in the project, and one that wrapped just the Claude program. I accepted that instead of asking for
more redirect experiments. The findings, in `efforts/direct-agent-experience.md`, now name both setups, say what is
missing, and say to treat the result as unverified until a separately approved study repeats it. If you want that
evidence before deciding on direct Claude, it needs a new study. I'm adding this to "Plan decisions to revisit" in the
TODO.

I made two other documentation fixes. The instructions now say that cancelling the scripted tests outside their
container can leave a test host and helper running until another Farhelm test run cleans up. The list for running all
tests now includes the type check of these files.

I agree with the executor's recommendation to stop before any conversation work. The tests still haven't run on a Mac.

**Run at landing, for all three plans together.** The unit tests of the four parts these plans touch passed on Linux
cloud machines, because the test worker couldn't be reached. Another 43 aren't part of a normal run, such as benchmarks
and tests that need a real Mac, so these runs left them out. The passing tests were 7,618 for the desktop app
(`cf472a1c-ed89-4ba0-8e84-063518299d5b`), 3,393 for the helm and protocol (`cf37502e-d189-4a7d-86fc-6e0e2fd6539c`) and
3,047 for the supervisor (`5436cc5e-5f18-44a8-8af0-77bb583ac317`). Two earlier starts ran out of memory while compiling,
before any test ran. The full Linux screenshot comparison matched (`8f3d37ca-67dd-4664-b1be-7e91dd1c18c6`). After it and
the helm and protocol tests I only corrected two comments and removed the branch that could never run, all in the
desktop part of copy-unavailable-drafts, so I didn't repeat them. A lint of the whole project passed. I turned off three
style rules that earlier landings found main already breaks. All six scripted Claude host cases passed, including the
two SSH connections (`5467ec9f-c74f-41cc-b98b-8442a617a1bb`). The tests of the script that starts them passed too
(`e894a568-38f4-423f-8a71-268c0c4721e8`). The formatting, whitespace, specification, changelog, instruction, test delay
and Deno type checks passed.

**Reused.** The executor's run with the real Claude SDK (`585adb45-348d-4b9e-9fb9-4d91c61a8360`). Landing changed only
documentation around it.

**Skipped.** End-to-end tests, because no host, storage or connection behavior changed apart from one optional field
that the unit tests cover. I ran nothing on a Mac.

```sh
cargo nextest run --locked -p farhelm-gui --lib
cargo nextest run --locked -p farhelm-helm -p farhelm-proto --lib
cargo nextest run --locked -p farhelm-supervisor --lib
python3 scripts/check-gui-goldens.py
cargo clippy --locked --workspace --all-targets -- -D warnings \
  -A clippy::large-enum-variant -A clippy::err-expect -A clippy::cloned-ref-to-slice-refs
python3 -B scripts/claude-host-proof/run.py --scripted-only --ssh-localhost
python3 -B scripts/test-run-harness-drift.py
python3 -B scripts/spec-for check
python3 releasing/check-changelog.py format
python3 scripts/check-agents-md.py
python -B scripts/check-test-sleeps.py
python -B scripts/test-check-test-sleeps.py
deno check --no-config --no-lock --no-npm --cached-only scripts/claude-host-proof/*.ts
dprint check <changed Markdown files>
cargo fmt --check
git diff --check <base> <tip>
```
