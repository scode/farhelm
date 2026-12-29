### What this was about

A failed container build could leave only an exit code. A freshly prepared image could still have old agents. And when
deleting a leftover container, you had to identify it by name alone.

### Things you should know

- A build failure names the step. If a custom image lacks the configured login account, the error names the account and
  points to **Container login user**. Cancellation and host verification errors keep their own explanations.
- Settings → Recipes shows when each host's software image was built and the agent versions recorded then. Preparation
  can be newer because it doesn't reinstall the agents. After an interrupted preparation, the last prepared image can
  even come from an older build. Rebuild updates the agents and packages for future containers.
- Settings → Containers repeats the row's host, purpose, recipe, creation time and last known state in the Delete
  question, where available. Refreshing the list won't change the question. Cancel gets focus first.
- A container you start by hand can inherit the image's build labels. For example, a temporary build container must have
  a name starting with `farhelm-build-`, a build label and no host entry of its own in Farhelm to get the shorter
  warning. The same check applies to preparation containers with `farhelm-prepare-` and a preparation label. It says the
  temporary container holds no sessions or checkouts and deletion permanently removes its files. All others warn about
  losing sessions, processes, files and unpushed work. Only confirming **Delete container** removes it.

### Open questions and possible follow-ups

No decision is pending. At the next docs refresh, qualify the container troubleshooting advice about reporting exit
status. A missing account now shows its name instead. The plan leaves site pages to the docs refresh. The four findings
are resolved. Sharing host names and the row description kept the list and confirmation consistent. The remaining
reports about Refresh and Delete appearing idle concern a different problem. I recommend checking those two together in
one plan, since the same section already tracks pending requests. The plan left progress feedback out of scope. Check
the separate sandbox Delete report before deciding whether a shared control would help.

### PRs

- [#7318](https://github.com/scode/farhelm/pull/7318/changes) Identify a failed build step or missing login account.
- [#7325](https://github.com/scode/farhelm/pull/7325/changes) Show the software image's build date and agent versions.
- [#7328](https://github.com/scode/farhelm/pull/7328/changes) Identify leftover containers before deletion.

### Checks run, reused and skipped

Recorded Linux x86-64 library tests ran with default nextest slots and no retries. No selected test reported a runtime
skip.

- Two builds (`5f7def9b-d820-4de5-8078-ff66ccc95765`, `f11e371e-20e9-405d-886e-4a683fcc39d2`) stopped during compilation
  and the recorder refused a command-line jobs flag. With serialized compilation, all 117 build and recipe tests passed
  at `d02bd82a` (`0827a5b1-5f36-4c30-a9f9-74bc6d3bf289`).
- All 678 protocol, helm and GUI tests selected for the version display passed at `05e21c4a`
  (`6c82c4f2-dc2d-43d0-b0e5-d163ec4feee2`). The local wrapper stopped, so I verified the worker's complete log and exit
  status directly.
- The extended selection for leftovers passed 691/691 at `21a9ede5` (`a0679143-6a79-4052-a5b1-6652279f7bef`). The 37
  Containers tests passed again at `db92a073` after the title and tooltip test edits
  (`f1bbe5d3-9be9-446a-8a13-403c64d43479`). Other behavior stayed the same.
- Full screenshot runs passed for Recipes (`ef24b6dc-2fb6-470f-a21f-6a7215bc4c25`) and Containers
  (`11e944fd-5913-4844-a596-1bb2eabdbd20`). I inspected and published only the two affected scenes in both themes. Two
  interrupted transfers before the last render produced no test results. After the layout correction, the full render at
  `27081137` matched those images (`f8c44d2d-8272-4d9a-be90-9c3871bf9fe8`). The final wording changes touch no rendered
  fixture.
- After layout review, 60/60 tests passed (`69a03b4f-e683-4041-a7ef-01347b04941e`). After wording edits, all 81 affected
  tests passed on the final tree (`5b4fa87d-4c71-4875-9a27-ee8b7c25e227`). I recovered the render and wording test logs
  directly from the worker after local interruptions.
- Formatting, spec, instruction, changelog, TODO and test-delay checks passed with existing warnings after retrying
  interrupted checks. I used simulated build failures and GUI tests to cover the different failure and confirmation
  paths. These tests cover the changed provider, messages and Settings screens without deleting live containers. I
  skipped the full workspace because no other runtime or protocol changed.

Recorded selections in order, each prefixed with `env CARGO_BUILD_JOBS=1`:

```sh
python3 scripts/record-test-run.py --runner nextest --kind development --selection 'container recipe diagnostics' --concurrency 'nextest default slots, retries 0' -- cargo nextest run -p farhelm-helm -p farhelm-gui --lib -E 'test(environment::podman::) | test(settings::recipe_editor_tests::) | test(settings::recipe_place_tests::)'
python3 scripts/record-test-run.py --runner nextest --kind development --selection 'container recipe diagnostics' --concurrency 'nextest default slots, retries 0' -- cargo nextest run -p farhelm-proto -p farhelm-helm -p farhelm-gui --lib -E 'test(environment::podman::) | package(farhelm-proto) | test(ui_channel) | test(launcher::environment_view_tests::) | test(settings::recipe_place_tests::)'
python3 scripts/record-test-run.py --runner nextest --kind development --selection 'container recipe diagnostics' --concurrency 'nextest default slots, retries 0' -- cargo nextest run -p farhelm-proto -p farhelm-helm -p farhelm-gui --lib -E 'test(environment::podman::) | package(farhelm-proto) | test(ui_channel) | test(settings::containers_tests::) | test(settings::recipe_place_tests::)'
python3 scripts/record-test-run.py --runner nextest --kind development --selection 'container recipe diagnostics' --concurrency 'nextest default slots, retries 0' -- cargo nextest run -p farhelm-proto -p farhelm-helm -p farhelm-gui --lib -E 'test(settings::containers_tests::)'
python3 scripts/record-test-run.py --runner nextest --kind development --selection 'container recipe diagnostics' --concurrency 'nextest default slots, retries 0' -- cargo nextest run -p farhelm-proto -p farhelm-helm -p farhelm-gui --lib -E 'test(settings::containers_tests::) | test(settings::recipe_place_tests::)'
python3 scripts/record-test-run.py --runner nextest --kind development --selection 'container recipe diagnostics' --concurrency 'nextest default slots, retries 0' -- cargo nextest run -p farhelm-proto -p farhelm-helm -p farhelm-gui --lib -E 'test(settings::recipe_editor_tests::) | test(settings::containers_tests::) | test(settings::recipe_place_tests::)'
```

### Review gate

Each draft received independent Opus high review. Corrections covered repeated host error text, tests for host refusals
and cancellation, help before the first build, and the Delete title and tooltip tests.

Whole-stack spec review at `b5f75bb2` found repeated text sizing costs and incomplete summaries and rule references. The
independent follow-up review passed at `0cc6014d`. Antigravity reviewed all the wording. I applied three suggestions for
the login note, removed hosts and helper warning, and verified those changes locally at `cc2ac647`. I retained the two
build error phrases specified in the plan.

### Landing

All three PRs merged. The round also landed launcher-recents-and-waits, host-ssh-error-clarity and agent-cli-ergonomics.
Host-ssh-error-clarity also changes how errors from hosts are written. The two fit together: the Hosts page and its Copy
button can now show several lines, while a recipe's line in Settings still puts its reason on one line.

Since the work began, main had gained a "Working…" line that some confirmation questions show after you confirm, until
the action finishes. The Delete question for leftover containers closes as soon as you confirm, so it doesn't show that
line, and the report's suggestion to look at why Delete appears idle still stands. The only merge conflicts were in the
index of the user experience effort, where I kept every removal and corrected the counts.

**What I changed.** No behavior changed. The specification's list of what the Delete question shows left out some of the
details this plan added, so I completed it. A note in the review queue about failed image builds still called the
missing step an open problem, so I corrected that too. I checked both edits myself without a new review.

**Reviews.** I read the whole change and looked at every changed screenshot. Three fresh reviewers checked it against
the specification, and another compared the round's four plans with each other and with what main had gained. None found
a problem that had to be fixed in this plan.

**Leftovers.**

- **A failure can name the wrong step in a rare case.** If preparing an image fails, and Farhelm then also fails to read
  how far it had got, the message can name the previous step. The real error is still shown below it. I left it because
  it needs two failures in a row and a fix needs new wording for "the step isn't known".

**Run at landing.** Everything ran on one Linux machine, because the test worker couldn't be reached. The machine
restarted once during the round, and I ran everything it interrupted again from the start. The checks covered all four
plans together, on the finished version unless I say otherwise.

- All 7,860 of the desktop app's unit tests passed (`9b2b5613-897b-4317-b18e-b8d76f33dd75`). Another 28 tests run only
  on request. Most are speed measurements, and a few are parts of the screenshot comparison.
- Of 6,925 tests of the protocol, helm, supervisor and `farhelm` command, 6,924 passed
  (`f5dd68a9-5141-4826-81e2-c83317d0328c`). These included the end-to-end tests for host connections, restarts and
  restored backups. The one failure was a test that still expected host-ssh-error-clarity's old wording. After I
  corrected it, all 30 sign-in, grouped Stop and error text tests passed (`eac2352d-dc6b-467f-aa7b-560580e7350e`).
- These two runs were just before my last corrections. Those changed only that test, a type's name, two reference
  pictures and some notes.
- The first screenshot comparison found one picture out of date (`86717a75-a123-42ba-b5f6-d58f267b1bd9`). It showed the
  Hosts page with an unreachable host. Host-ssh-error-clarity had drawn it before main made copy buttons a little wider
  to fit "Copied". I refreshed it in both themes, and the full comparison then passed
  (`c30cea82-ce15-4b6d-b6e5-d8ebd0b6207d`).
- The lint passed for the desktop app, protocol, helm, supervisor and `farhelm` command after I gave one long type a
  name. I allowed three kinds of warning that main already had (`large_enum_variant`, `err_expect` and
  `cloned_ref_to_slice_refs`), because fixing them means changing code these plans don't touch.
- The changelog, instruction, test delay, formatting and whitespace checks passed. The specification check reports one
  error that isn't from this round. The queued plan terminal-input-and-scroll cites a rule that it will add itself. The
  error goes away when that plan lands.

```sh
cargo nextest run --locked -p farhelm-gui --lib
cargo nextest run --locked -p farhelm-proto -p farhelm-helm -p farhelm-supervisor -p farhelm \
  --lib --bins --test e2e --test agent_cli --test spawn_cli \
  -E 'not binary(e2e) | test(host_connection::) | test(restart) | test(restored_backup)'
cargo nextest run --locked -p farhelm-helm --lib \
  -E 'test(grouped::) | test(ssh_sign_in::) | test(/^diagnostic::/)'
python3 scripts/check-gui-goldens.py
cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings <3 older lints off>
cargo clippy --locked -p farhelm-proto -p farhelm-helm -p farhelm-supervisor -p farhelm \
  --all-targets -- -D warnings <3 older lints off>
python3 -B scripts/spec-for check
python3 releasing/check-changelog.py format
python3 scripts/check-agents-md.py
python -B scripts/check-test-sleeps.py
rustfmt --edition 2024 --check <changed Rust files>
dprint check <changed Markdown files>
git diff --check
```

**Reused.** Nothing from the executor. Its test selections ran again as part of the full unit tests.

**Skipped.** I didn't build or delete a real container. Like the executor, I relied on tests that simulate the failures.
