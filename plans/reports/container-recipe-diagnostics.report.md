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
