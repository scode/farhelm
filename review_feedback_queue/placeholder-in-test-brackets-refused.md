# A custom command with a placeholder inside [ ... ] is refused with advice it already follows

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A custom command such as `[ {cwd} = /srv/app ] && agent {farhelm_args}` cannot be saved or launched. Farhelm answers
'write {cwd} unquoted as its own word', which is how it is already written, so the user has no hint about what to
change.

## Details

Bucket: `other`. It fails closed, and `test {cwd} = ...` works around it.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `proto-launch-2/f2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-4Z1DT accepts that the literal splitter may refuse valid Bash, but this refusal comes
from the grammar step after it. (CONTRACT/session-creation.md R-4Z1DT, R-14MQV)

Location: `crates/farhelm-proto/src/command_shell.rs:289`.

`is_argument` (`crates/farhelm-proto/src/command_shell.rs:289-296`) accepts a marker only as an 'argument' field of a
command or `heredoc_redirect` node, or as a command name. The pinned grammar (tree-sitter-bash 0.25.1,
`grammar.js:439-451`) parses `[ ... ]` and `[[ ... ]]` as `test_command` holding expressions, and a for list as the
'value' field (`grammar.js:200-209`), so a marker there is never collected. The later count comparison
(`command_shell.rs:270-274`) then finds one literal word and no accepted marker and returns `placement_error`.
`CONTRACT/session-creation.md` R-14MQV asks only that each placeholder be 'its own unquoted Bash word and a whole word
of the literal split', which these are; for `[` it is an ordinary argument that Bash would receive as a single-quoted
value.

Route: launcher Command tab, agent CLI command create, and template save through `CommandLaunch::validate`
(`session_launch.rs:186-189`) and `check_template_shape` (`launcher.rs:749`). No test covers these forms: the refused
list (`command_shell.rs:374-398`) has assignments, redirects and case patterns but neither tests nor for lists.

Verify by reading the grammar nodes against `is_argument`.

Fix: accept word operands of `test_command` and for-list values, or give these positions their own refusal text (for
example, use `test` instead of `[`).

Confidence: confirmed from the code and grammar source; not executed.

Possible cover: R-4Z1DT accepts that the literal splitter 'may refuse valid Bash source', but this refusal comes from
the grammar step, not the splitter.
