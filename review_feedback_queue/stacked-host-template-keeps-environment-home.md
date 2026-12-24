# A host template stacked over a sandbox template starts the agent's session in the home folder

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

An agent creates a session from two templates: one for a new sandbox or container, then one that names an ordinary
machine. Neither sets a folder and the agent gave none. The session starts in that machine's home folder instead of
being refused for a missing folder. A folder set by an earlier template is silently replaced by the home folder too.

## Details

Bucket: `other`. The session runs on the host the last template named, in the wrong folder. No data loss or consent
bypass was established, and an ordinary card shows the folder; a host that lets agents act without asking shows none.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `helm-agent-requests-2/f4`, `helm-agent-requests-4/l3`, `proto-launch-1/l4`.
Source and contract analysis only, unless the text says otherwise.

Coverage check when recorded: R-GGHZ4 (templates stack, later wins on overlap) does not describe or accept the implied
folder. No rule found that accepts it.

Location: `crates/farhelm-helm/src/agent_launch.rs:283`

`apply_template` sets destination to Folder("\~") when it applies a recipe or target, unless the destination is a GitHub
repository (`crates/farhelm-proto/src/launcher.rs:1334-1339`, the folder at :1337-1339). A later host template clears
recipe and target only (`launcher.rs:1301-1303`), so "\~" remains. `resolve_with` folds the templates and takes any
nonempty Folder as the cwd (`crates/farhelm-helm/src/agent_launch.rs:237` and :283-284), so the refusal below it, '--cwd
or --gh is required unless a template sets the destination', is not reached.

Route: farhelm agent create --template box --template on-host, with launch choices from either template or flags.
`create_for_agent` sees a recipe template, `plan_environment_create` returns None because the final target is a host,
and `resolve_agent_create` resolves the same stack again for the ordinary create (`agent_requests.rs:2173-2182`,
:2660-2696); `dispatch_agent_create` passes that cwd on (:3305). Rule contradicted: R-RWJSJ
(`CONTRACT/agent-cli-launch.md`) lets --cwd be omitted 'when an applied template sets it'; no applied template sets it
here. Two comparisons show it is unintended: with an explicit --host the templates' recipe and target are dropped before
the fold (`agent_launch.rs:211-215`), so the same box template then gives the missing-folder refusal; and [folder-only
template /work, box, on-host] silently turns /work into "\~".

Callers: only the agent path uses the folded destination. The GUI folds for checks but replays each template's own
fields (`crates/gui/farhelm-gui/src/templates/apply.rs`, replay step 5), and `choose_host` reseeds an untouched folder
when the host changes (`crates/gui/farhelm-gui/src/launcher/draft.rs:1134-1159`).

Tests: none relies on the home folder surviving. `launcher.rs:1416-1418` checks host and recipe after the later host
template, not destination. `agent_launch.rs:657` gives its host template an explicit /work, and the test does not check
cwd in that order. `apply_tests.rs` `a_template_host_leaves_the_environment` checks target and host only. So clearing an
implied "\~" when a host replaces a target would break no caller or test read.

How to verify: extend `placement_templates_stack_and_the_last_one_decides` with a target template and a host template
that both omit destination; the fold's result has cwd "\~". Not run.

Fix: when a host replaces a recipe or target, drop the destination that placement implied, while keeping one a template
set explicitly; the state has to record which it was.

Precondition: the environment template must itself carry no folder. One that saves the folder "\~" explicitly gives "\~"
as its own choice, with or without `--host`, and is not this defect. Templates may omit the folder; shipped tests of
both `launcher.rs` and the GUI apply recipe templates without one.

Other rules it contradicts: R-EPJHB (the resolved launch needs a folder), R-64YSH ("remembered GUI defaults never fill a
gap", and a gap is a refusal that names the field) and R-WVAEC (a required field no applied template set must be filled
in by hand).

More on the tests: `recipe_template_placement_is_exclusive_and_never_reuses_an_old_folder` (`launcher.rs`) returns to an
installed host without asserting the destination. In `placement_templates_stack_and_the_last_one_decides` the
environment template sets "\~" explicitly.

An alternative fix is to keep the implied home out of `destination` and derive it only while a target is set.

Confidence: confirmed by source; the target expands the home folder when it creates the session
(`crates/farhelm-supervisor/src/service/core.rs:9905`).
