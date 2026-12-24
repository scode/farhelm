# A refused agent create for a new sandbox says 'a flag' instead of --recipe or --cwd

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When an agent (or a user in a session) asks for a new sandbox or container with a mistyped recipe name, or with a folder
other than home, the refusal reads 'a flag names a recipe that is unavailable here' or 'a flag a new environment starts
in its home directory'. It does not say that --recipe or --cwd is the problem.

## Details

Bucket: `other`. Only the message is wrong; nothing is launched.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `proto-launch-1/f2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-64YSH promises 'the same field-naming refusals'; nothing accepts the generic text.
(CONTRACT/agent-cli-launch.md R-64YSH)

Location: `crates/farhelm-helm/src/agent_launch.rs:92`.

The defect is on the caller side of the refusals in `crates/farhelm-proto/src/launcher.rs`. `flag_for`
(`crates/farhelm-helm/src/agent_launch.rs:92-106`) maps a refusal's field to a flag and falls back to 'a flag'; it has
no entry for 'host' or 'folder'. `apply_template` refuses an unknown recipe or place under field 'host'
(`launcher.rs:1322-1333`) and a non-home folder for an environment under field 'folder' (`launcher.rs:1344-1353`).
`farhelm agent create --recipe R --cwd /srv` reaches them as flag edits: `plan_environment_create` sets edits.target
from --recipe/--container-host with no earlier check of the recipe name (`crates/farhelm-helm/src/agent_requests.rs`,
`plan_environment_create`), and `resolve_with` applies the edits last and maps the refusal through `flag_refusal`. The
CLI does not stop it first: the help at `crates/farhelm/src/main.rs:378` only says --cwd accepts '\~' for a recipe
launch. The same text appears for a recipe-target template plus --cwd /srv. Contradicts R-64YSH ('the same field-naming
refusals' as the GUI) and the function's own comment ('name the flag rather than an unnamed template').
`refusals_name_the_template_or_flag_at_fault` covers only --model.

Fix: map 'folder' to --cwd and 'host' to --recipe/--container-host, and reword the folder reason so it reads after a
flag name.

Confidence: confirmed from source, not executed.

Possible cover: none.
