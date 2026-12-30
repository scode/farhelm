### What this was about

When Farhelm couldn't connect, it sometimes named a host by an internal number or suggested an update on the wrong
computer. A dropped connection could leave no explanation by the time you opened Hosts.

### Things you should know

When two entries have the same host ID, Add names the existing entry. After you remove a duplicate, choose Retry on the
remaining entry. Farhelm doesn't reconnect it automatically.

Hosts points you to Update when it can install a compatible version on an older remote host. If this computer's
background process is older than the app or has stopped, quit and reopen Farhelm. The local Update menu item checks for
a newer app release. It can't restart the background process.

A Tailscale offline report can be stale, so Farhelm still tries SSH. If SSH times out or exits with a connection error
before a question or notice, the offline hint follows any specific SSH error. For a configuration error, Hosts and Copy
keep SSH's error text private from agents. A lost connection keeps its reason through retries until a session list
succeeds or another diagnosis or host change takes its place.

### Open questions and possible follow-ups

No decision is needed to land these changes. I recommend continuing the already planned Hosts panel work before
scheduling more. The tests showed why a connection alone doesn't prove the host can list sessions. For the next
diagnostics check, verify the advice with an update in progress as well as before it starts.

The session card can still suggest Update during an automatic update. Showing progress requires tracking that update on
the card, outside this plan's wording changes. A cloned machine can still share the original's ID. Recovery needs a
separate decision about how to give the copy a new ID without risking its data.

One earlier discrepancy remains outside this change. Retry on a connected host can start a fresh round of rapid retries
if the next dial fails. The written rule says it shouldn't (R-AGKEP). I left timing alone because this plan only changes
how Farhelm explains the disconnect. The written rule calls for one immediate attempt followed by the usual slower
checks. That reduces repeated connection attempts. Today's faster retries can restore sessions sooner after a brief
outage.

### PRs

- [#7427](https://github.com/scode/farhelm/pull/7427/changes) names hosts in setup and identity refusals.
- [#7431](https://github.com/scode/farhelm/pull/7431/changes) explains which computer needs attention and what to do.
- [#7435](https://github.com/scode/farhelm/pull/7435/changes) explains SSH failures and keeps the reason for a dropped
  connection visible.

### Checks run, reused and skipped

- Ran focused setup, identity, version and connection tests on Linux. Two compilation attempts stopped before tests ran.
  Splitting the builds worked. A new test initially used the same path for the mock Tailscale program and the host key
  directory. The corrected test passed, as did the Retry and SSH privacy cases.
- All 365 selected helm tests passed together on the third draft, including the connection manager suite. Reused those
  results for unchanged paths. After the review corrections, all three focused session and reconnect tests passed.
- Reused the 98 passing GUI tests from the first draft and 33 from the second for the screens they exercise. The second
  draft's screenshot comparison found no changes. No captured scene uses the revised messages. After the wording review,
  all 23 affected helm tests and 44 GUI tests passed.
- Formatting, instruction links, spec, TODO, changelog and test-delay checks passed with existing warnings. Skipped the
  full platform matrix and live host changes. The tests simulate the SSH client, host replies and connection races
  without needing to disconnect a running host.

#### Linux worker evidence

An initial sync failed before the recorder started. The two interrupted builds exited 143 for an unknown reason. The
worker ran `python3 scripts/record-test-run.py ... -- cargo nextest run --locked -p <package> --lib -E <selection>` for
the test groups below and `python3 scripts/check-gui-goldens.py --jobs 16 --update` through the same recorder. The
revisions identify the tested trees before commit descriptions were set. Both final-message runs at `c66c8afa` match the
delivered tip.

- `72b34f8a` helm + GUI, interrupted · `22289062-e5cf-4b74-bc81-7e9c2fc5d72c`
- `72b34f8a` helm + GUI, interrupted · `9ecac932-b47d-45e4-b1e9-17256f7e1315`
- `f4564fd6` helm, setup and identity · `1ada1cfe-7c81-47b9-9bbb-e5989be795e1`
- `f4564fd6` GUI, setup and identity · `5ed07018-730f-4dfd-96dd-8de317686cb1`
- `1a118e4e` helm, version advice · `92cb55da-a0f3-48d3-ae32-d1b4feea35bf`
- `2c7ff039` GUI, recovery advice · `f10a1495-339a-439a-839a-afc5bddcff69`
- `ea9a766c` helm, SSH and disconnects, one fixture failure · `58946424-2051-4b73-8e49-87c99fcd221d`
- `b8429f28` helm, corrected fixture and Retry · `24b6a058-ace2-45ab-b758-93a2e1d61677`
- `e78712db` helm, connection manager and related cases · `b2a57ede-1ff9-4a55-a8e2-863418863ecc`
- `8183ae73` helm, session refusals and reconnect · `3036a5e6-2209-43eb-a215-d63086024f01`
- `c66c8afa` helm, final messages · `d1926ef1-6f11-41ee-9459-9f35be90ef13`
- `c66c8afa` GUI, final messages · `d12bc619-9b56-418f-9d01-5f2965c58bfc`
- `2c7ff039` GUI screenshots · `6e5fadcb-7797-4e4f-9b39-caec6c0f97ff`

### Review gate

Astra reviewed each draft at medium effort. I added missing setup and Update assertions, clarified the local Update test
and fixed Retry clearing a previous loss before a successful refresh. The combined spec review was followed by local
corrections. The first reconnect now reports the last error without claiming a new attempt failed. I also clarified the
offline hint, removed-duplicate advice and local host state in the specs and linked the identity comparison rule to the
code that keeps raw IDs out of refusals.

Gemini 4 Neon reviewed the combined wording at high effort. I applied all nine suggestions, including removing advice to
retry a stale adoption confirmation and naming the Update menu on the affected host. I verified those corrections
locally.

### Landing

When you open Details after a connection drops, the reason and Copy now stay available even if the host reconnects and
you press Retry before it can list sessions. The desktop can miss the intermediate connection entirely. Comparing error
messages also confused two separate drops with identical wording. The helm now identifies the lost connection in the
failure it sends the desktop. That's an optional field for the desktop, with no change to the supervisor protocol or
stored data.

Main had also changed connection deadlines, launch errors and how Hosts displays long errors. I kept the launch error
separate from the dropped connection and preserved multiline evidence alongside the new local advice. The Tailscale hint
applies to interactive SSH sign-in. It doesn't apply to a background command that happens to exit with the same code.
The template and environment changes leave these checks alone. I left the retry timing discrepancy described above alone
for the same reason as the executor.

Before the first reconnect, a failed retry replaces the old message in place and Copy follows it. I corrected tests that
still expected internal values in adoption refusals and the raw local connection error on the summary line. The latter
now checks the expanding error under Last connection error.

I ran independent reviews against the full specs for each plan and checked how the three plans fit together and interact
with changes on main. Fresh reviewers checked the corrections in smaller passes. I also joined the lines in six release
notes to match the new formatting rule.

I used x86_64 Linux boats because the SSH worker was unavailable. An unsupported build flag stopped one attempt before
recording. The first recorded build stopped before tests (7bed3cfe-26f8-44db-8990-47719cdfcba7, exit 143, cause
unknown). With one build job, `cargo nextest run --locked -p farhelm-gui -p farhelm-helm -p farhelm-proto --lib`
filtered to the affected areas ran 5,751 tests at c25fc7a1 (46d7c94d-94ac-4f80-bba2-89ca98eb3d77). Four failed, the host
menu, two adoption refusals and the sandbox timeout. The menu test still expected the local error on the summary line
after it moved into Details. Two tests still expected internal values in adoption refusals. The timeout test ran out of
simulated failures when a poll fell exactly on the deadline. I corrected those expectations and the fixture.

The host menu test passed alone (08707756-758d-4970-8e0a-4e5885f59a6a). At acf92db3, 1,521 selected GUI tests passed,
including fast paging and reconnects (14eda399-677c-4337-b076-3b7c8c149862). I reused those results because the later
changes only affect sandbox startup in the helm. All 892 pictures matched with `python3 scripts/check-gui-goldens.py` at
fe10959b (c616a711-ca87-4110-987b-68fa3cb0d2e6). The later changes affect live retries, provider status and tests,
leaving those scenes unchanged.

The two adoption tests and the timeout test passed together at acf92db3
(`cargo nextest run --locked -p farhelm-helm -p farhelm-proto --lib` filtered to those tests,
ef3801f6-4586-418b-9d16-fc0e85cea88f).

I ran `git diff --check`, `cargo fmt --all -- --check`, `dprint check` on changed Markdown,
`python3 -B scripts/spec-for check`, `python -B scripts/check-test-sleeps.py`, `python3 scripts/check-agents-md.py`,
`python3 -B scripts/todo-picker.py check` and `python3 releasing/check-changelog.py format`. All passed. Two unrelated
plans still cite an old heading. I skipped manual CI and the full workspace and installer runs because the risks here
were in menu behavior, error display and provider state transitions.

An unrelated planning note on transcript selection landed while the template changes were merging. It affects future
work only.

I reran `cargo nextest run --locked -p farhelm-helm -p farhelm-proto --lib` filtered to diagnostics and recovery. One
run captured the template stack alone (1dda801d-518a-491f-b561-f6756bc69339), so I excluded it. At the combined
b40683da, 2,013 tests passed with no runtime skips (83510b9b-2c71-4e8f-b95a-c2aaf96ec0b1), including setup reruns,
suspension and confirmation timeouts.
