# Empty-field template rows (`launcher-template-{name}`) can collide with sibling `launcher-template-heading` element ID

Reviewed commit: d42f0bf9a615c70f135a107dec69b15bc05803f2

## TLDR

Naming a launch template "heading" makes its row in the wide launcher's Templates list share the same internal element
ID as the "Templates" section heading directly above it, causing the heading and template row to collide in element
state.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Empty-field template rows (`launcher-template-{name}`) can collide with sibling `launcher-template-heading` element ID

Reviewer record `retired-cursor-and-experimental-labels/f2` (finding, log line 15); location:
`crates/gui/farhelm-gui/src/launcher/view/search/start.rs:763`.

Reviewed commit: d42f0bf9a615c70f135a107dec69b15bc05803f2 Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: none TLDR: Naming a launch template "heading" makes its row in the wide launcher's Templates list
share the same internal element ID as the "Templates" section heading directly above it, causing the heading and
template row to collide in element state. Details: In commit d42f0bf9a615c70f135a107dec69b15bc05803f2,
`search_option_id` (crates/gui/farhelm-gui/src/launcher/view/search.rs:1010-1051 at
eb65f30ac97ace103892d916d4adaabb1ef9858b) length-prefixed every free-text template name
(`launcher-search-option-template-{len}-{name}`) specifically to prevent element-ID collisions with fixed suffixes or
siblings (R-VZ0AB), and R-WHFSN (CONTRACT/launcher-composer.md:430-433) was updated to cover both typed search results
and the empty field's templates. However, empty-field template rows in
crates/gui/farhelm-gui/src/launcher/view/search/start.rs:763 (pre-existing code beside start.rs lines modified in this
range) still build `format!("launcher-template-{}", template.name)` without a distinct separator or length prefix. In
`draw_start_rows` (start.rs:286-294 and 372-385), the "Templates" heading
`command_heading("launcher-template-heading", "Templates", palette)` (`option_row.rs:58`, a `Stateful<Div>`) and every
template `OptionRow` (`option_row.rs:180`, also a `Stateful<Div>`) are direct sibling children of `launcher-recents`
(start.rs:258). If a user names a template "heading", both elements share the exact `GlobalElementId`
`(..., "launcher-template-heading")` and collide on `InteractiveElementState` (R-VZ0AB, R-SAMRN). Verification: inspect
start.rs:290, 372-385, and 763 alongside option_row.rs:58 and 180. Fix: namespace or length-prefix empty-field template
row IDs (e.g., `launcher-template-row-{len}-{name}`, or rename the heading ID out of the `launcher-template-` prefix).

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `retired-cursor-and-experimental-labels/f2` (finding), group `retired-cursor-and-experimental-labels`, findings log
  line 15
