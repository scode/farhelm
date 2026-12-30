### What this was about

The template editor could leave an empty list or a blank box where the user expected a choice. It now explains what to
do when no agent is selected or there are no more fields to add. If model suggestions fail to load, you can retry
without leaving the editor or losing what you typed. This works even when you added only Effort.

### Things you should know

Hosts the template can't use now appear with a reason. A saved host with an identity mismatch keeps its name but you
can't choose it again. A deleted host still appears as previously saved. The editor checks whether it can identify the
host. It leaves launch readiness to the launcher.

Pressing Enter in a one-line field saves a changed template and keeps the caret there. Holding Enter won't repeat the
save. Enter in Initial prompt still inserts a line break. When an approval warning gives focus back to the editor, it
can land on the heading so another Enter can't save by accident. Clicking blank space in Templates or Rename keeps the
typing focus.

The number menu scrolls in short windows. New shows the full shortcut instead of just a digit. For a numbered
experimental template, the shortcut sits below the summary so it doesn't hide the name or warning. Unassigned shortcuts
now say which key needs a template. The hint disappears when the assignment becomes usable. For example, press
Ctrl+Shift+X (⌘X on Mac), then 3 while 3 is unassigned. If it gains an assignment before you press Enter, Templates
opens with guidance on using shortcuts. It avoids calling 3 unassigned or launching a template you never chose. Start a
new sequence to use the new assignment.

### Open questions and possible follow-ups

The Launch templates guide still says saving requires clicking Save. This plan leaves guide updates to the docs refresh.
The launcher also still measures long lists as if they were short, which can add layout work for large catalogs. That
existing issue spans more than numbered templates. I left it for separate performance work.

All eight findings are resolved. I recommend one separate review of mistakes in template sequences. For example, type
`buld` instead of `build` and press Space. The sequence queues `buld` and Backspace only edits the unfinished word. That
behavior is specified. Check whether the queued typo looks like a valid choice before deciding whether Backspace should
remove it. This plan covered unassigned shortcuts.

### PRs

- [#7424](https://github.com/scode/farhelm/pull/7424/changes) explains unavailable fields and hosts and lets you retry
  loading model suggestions.
- [#7425](https://github.com/scode/farhelm/pull/7425/changes) keeps the caret in place, adds Enter to save and makes the
  shortcut menu scroll.
- [#7433](https://github.com/scode/farhelm/pull/7433/changes) shows full shortcut names and explains unassigned keys.

### Checks run, reused and skipped

The recorder ran `cargo nextest run --locked -p farhelm-gui --lib -E '<filter>'` for each selection below.

- `test(/templates::/)` passed 564 tests on `22c70ee7` (`6952e95e-6fa2-4548-83c1-96a43de10716`) and 565 after fixing a
  host identity collision on `d75dc5ba` (`ed906462-d966-47f5-a9a7-6339e11233df`).
- `test(/templates::/) | test(/session_list::rename::/) | test(/focus_tests::/) | test(/layers_tests::/) | test(/prompt_tests::/) | test(/components::tests::select::/)`
  stopped at a borrow error on `bf7f63a1` (`8d02e850-3b71-44a7-a765-cdd83e92a85a`). After the fields finished reading
  the store before the heading registered its focus target, all 893 passed on `2a7696ec`
  (`810c3ce2-b106-4b21-b7d1-c7011b0ee386`).
- Adding `| test(/session_list::quick_switcher::/) | test(/launcher::search_view_tests::/)` passed 1,072 tests on
  `bef24758` (`60085796-23f3-4a81-9c91-80f3a8fb8f31`). Review then changed the launcher row layout. I reused the other
  coverage and ran `test(/launcher::search_view_tests::/) | test(a_highlighted_experimental_template_fits)` on
  `9fbabdd7`. All 90 passed, including the new real-text layout test (`8cb7d81f-e50d-474d-a937-bd30a3b5961e`).

After wording review, I repeated the combined selection on `f9e724b3`, the tree of `9fd7983c`. All 1,073 passed
(`1a94e8e2-d9dd-4b0e-bba1-cc86d90dd0bb`). The recorder used `python3 scripts/check-gui-goldens.py --jobs 16 --update` to
update screenshots and `python3 scripts/check-gui-goldens.py --jobs 16` to compare them. The final static checks and
screenshot comparison each stopped once with signal 15 and no diagnostic. The interrupted comparison produced no
recorder ID. Both passed on retry on `f9e724b3`, including the full screenshot comparison
(`d910657c-c1ed-49d6-8fdd-5f06c63a1135`). I reused the scoped lint result because the changes since then only select
wording on existing paths, adjust matching assertions and align the specification.

No selected tests reported runtime skips. I skipped unrelated system and live agent tests because the changes are
confined to the desktop interface. Rust and Markdown formatting, GUI lints, test delay, specification, task index,
instruction and changelog checks passed. The full screenshot update on `9fbabdd7`
(`25870b85-d67f-4c99-85d8-e12b6c701233`) changed 74 launcher pictures. I inspected every changed region, published the
references and ran the full comparison on `b30074be` (`f74a6bdd-5edd-4b19-a430-2528727f9e2e`). It passed. Strict Clippy
stopped on a pre-existing large protocol enum. The GUI all-targets check passed on `929e63a2` without dependencies and
with `large_enum_variant`, `err_expect` and `cloned_ref_to_slice_refs` allowed.

### Review

Individual reviews found that an internal menu key could match a real installation identity, that the specification
overstated when a host becomes unavailable and where focus goes on macOS, and that the longer shortcut could obscure the
Experimental badge. All were corrected. The whole-stack specification review found two gaps. I clarified how saved hosts
appear in the summary and linked the Templates module to the host alias rule. I verified those corrections locally
against the reviewed rules and checked the routing and formatting. The wording review led to six edits, including
describing effort options when the template has no Model field and naming unassigned keys in sequences.

### Landing

The number menu now keeps the keyboard search, Home and End behavior that reached main during this work. I kept the
check that the user hasn't moved focus before the menu scrolls to its opening choice. In a long Host list with just one
usable host, arrow keys could skip every explanation below it. Page Down and Page Up now let you read those explanations
without selecting a disabled host. Paging immediately as the list opens does the same thing as waiting for it to appear.

The model hint now says “Choose an agent type to see model suggestions.” That also works when Agent type is already
visible. The wording review passed on that change. The review also found an older issue with a template that has a
registered custom agent but no agent type. The same agent can appear twice, once as unregistered, and choosing it again
can leave the type unset. I left that for separate work because it needs a decision about how the editor should repair
an inconsistent saved choice.

The host diagnostics and sandbox setup work in this round leaves the editor’s host eligibility checks alone. I also
linked the selector to the existing rule for refusing stale or unavailable choices after scrolling.

The final sandbox startup check is running separately for the provider plan. Those changes are outside this template
stack.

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
