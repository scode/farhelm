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
