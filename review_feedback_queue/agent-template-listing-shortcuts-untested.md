# The test that agents see a template's quick-launch mark and key checks only a template with neither

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Agents list templates to see which one holds the quick-launch mark and which number key opens it. If the app stopped
reporting those, no test would notice, although one says it checks exactly this.

## Details

Bucket: `other`. Test gap, no current misbehavior.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-agent-requests-3/f1`. Source and contract analysis only, unless the text
says otherwise.

Location: `crates/farhelm-helm/src/agent_requests.rs:15597`

`agent_template_shortcut_only_edit_and_listing` (15591-15651) says 'The listing must report the current assignment'. It
creates template 'fast' with quick launch and key 3, asserts only `AgentOutcome::Ok`, then clears both and only then
lists, asserting `!row.quick_launch` and `row.key == None` (15627-15636). Those are the values `AgentTemplate::listed`
starts with (`crates/farhelm-proto/src/lib.rs:3021`), so deleting the binding projection in `template_listing`
(`crates/farhelm-helm/src/agent_requests.rs:4176-4183`) leaves the test green. The bindings in the create reply
(3655-3660) are not asserted either. Other listing calls in this file (10080, 16599, 16964) do not look at bindings by
the grep for `quick_launch`; the CLI test at `crates/farhelm/tests/agent_cli.rs:729` supplies `quick_launch`: true in a
hand-built reply, so it covers rendering only. The promise itself is R-W5QJT (`CONTRACT/agent-cli-core.md`): the listing
shows 'each template's name, ⚡, number key and set fields'. Its two enforcing tests are
`the_templates_listing_withholds_command_text` (10066) and that CLI test, so the helm's half of the ⚡ and key promise
is unenforced. R-FZ48T names the test at 15597 as its enforcement.

Fix: list (and check the write reply) between the create and the clear, expecting `quick_launch` true and key '3', with
a second unmarked template expecting neither. The production code reads correctly today; this is a coverage defect only.

Confidence: confirmed by source; no test was run.
