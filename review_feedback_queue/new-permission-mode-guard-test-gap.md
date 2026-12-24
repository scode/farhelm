# The test that demands a live check for each new permission mode does not notice a missing one

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If Farhelm starts offering another approval mode for an agent, the test meant to demand a live check for it stays green,
and the new mode ships without one.

## Details

Bucket: `other`. Test gap only: the product code is correct today, and test defects are `other`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `e2e-drift-2/f4`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm/tests/e2e/real_agent_capture/drift/permission_modes.rs:400`.

The docstring of `permission_modes_cover_agents_with_permission_choices` says 'New permission choices must get a
deliberate drift case.' The body checks that the set of agents matches, that every listed mode is offered by the agent,
that each has words, and that Custom is listed exactly when offered. It never walks LaunchPermission::ALL to ask whether
every offered permission is listed or deliberately excluded. modes() matches exhaustively on the agent, not on the
permission, so adding a permission to an agent that already has a case (`offers_permission` in
`crates/farhelm-proto/src/launch.rs:827`) produces neither a compile error nor a test failure. For a brand-new
LaunchPermission variant, `footer_reading` fails to compile, but answering it with None is enough and adds no case. The
sibling test `permission_modes_check_every_footer_the_supervisor_reads` covers only YOLO and Guarded, and only for
agents with a footer reader. Current coverage has no hole: the only offered modes missing from modes() are Guarded for
Codex, OMP and Antigravity and YOLO for Goose, which are those agents' omitted permission (`launch.rs:623`) and so are
what the base category launches.

How to verify: compare the assertions with the docstring; source conclusion, not executed.

Fix: for every permission in LaunchPermission::ALL that the agent offers, require a listed mode unless it is the agent's
omitted permission.

Reviewer's suggested bucket: other (a guard test that cannot fail for the reason it states; no missing coverage today).

Confidence: confirmed.

Possible cover: none known.
