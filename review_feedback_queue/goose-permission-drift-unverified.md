# The live check confirms Goose permission modes without evidence from Goose

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The live check that is meant to notice when an agent stops honoring the approval mode picked in Farhelm would still say
'confirmed' for Goose if Goose ignored that choice, for example after renaming the setting. A maintainer could then ship
with sessions running in a looser mode than the user picked, with no warning from this case.

## Details

Bucket: `other`. A drift check that cannot detect the drift it names. No current mismatch between the chosen and applied
mode is claimed.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `e2e-drift-2/f3`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: `R-RW2D3` (partial integration for other harnesses) is about product features and excepts
security consequences, so it does not cover a check that reports an unverified permission mode as confirmed.

Location: `crates/farhelm/tests/e2e/real_agent_capture/drift/permission_modes.rs:125`.

`check_mode` compares mode.words with launch.start_argv() (`require_start_words`, line 125). That is the output of
Farhelm's own launch compiler, computed before any process exists. The words are never looked for in the live process,
although the comment on struct Mode (line 15) says they 'establish that the intended mode reached the CLI'. After that
the case waits for the composer. Only agents with a footer reader get live evidence: `screen_reader.rs:115-135` gives
one to Claude, Grok, Muse and Cursor and None to Codex, Goose, OMP and Antigravity. Goose offers no Custom flags, so it
also skips `check_custom_restart`. Its three cases therefore consist of a compiler check already pinned by the unit test
`goose_maps_every_permission_without_unsolicited_overrides` (R-K1R78), plus a composer, and execute prints 'permission
mode confirmed' (line 91). Codex, OMP and Antigravity YOLO have the same lack of live evidence, but their modes are
flags, and a removed flag is normally refused by the CLI, which fails the case. Goose's mode is an environment
assignment (GOOSE_MODE=approve), and a program normally ignores a variable it no longer reads, so the main kind of drift
cannot fail the case. Other categories do read the live process: `check_child_words` is used in `base.rs`,
`wrapper_prefix.rs`, `declared_command.rs` and `capture_timing_hooks.rs`. `docs/harness-drift-tests.md:157-159` claims
the live footer check only for Claude, Grok and Muse and does not say the other modes have no live evidence.

How to verify: follow `check_mode` for Goose; source conclusion, not executed.

Fix: check the assignment in the live child's environment, and also require something Goose itself shows about its mode,
or stop calling the mode confirmed and correct the comment.

Not established: how Goose 1.62.0 treats an unknown GOOSE_MODE value, and whether it shows its mode on screen. No
current mismatch is claimed.

Reviewer's suggested bucket: other (a drift check that cannot detect the drift it names; no shipped misbehavior shown).

Confidence: confirmed for the missing live evidence.

Possible cover: none known.
