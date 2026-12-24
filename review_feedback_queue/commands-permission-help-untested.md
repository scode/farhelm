# No test checks the help of 'Run farhelm commands without asking', the widest host permission

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The text under the switch that lets a host's agents act on every host without asking could start saying the opposite of
what the switch does, and no test would notice. The test meant to guard against that checks the other two switches with
changing help. The text is correct today.

## Details

Bucket: `other`. A coverage gap over consent text; the text is correct today.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-hosts-manage-3/f6`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: `trailing-host-own-sessions-help-contradicts-commands.md` is about the neighboring
switch's text being wrong, not about this test.

Location: `crates/gui/farhelm-gui/src/hosts/settings/tests.rs:1532`.

`each_permissions_help_follows_its_switch` (`tests.rs:1532`) gives as its reason that 'each permission's help says what
its current choice does, so a help that kept the words of the other choice would tell the user the opposite of what the
host now allows'. Three permissions have help that changes: YOLO, own sessions and commands (`hosts/settings.rs`,
`Permission::help`). The commands help has three texts: on, off with own sessions on, and both off. The test pushes the
commands setting on in two of its states but asserts only the YOLO words, the own-sessions words and the own-sessions
note about overlap. None of its strings comes from the commands help. A search of crates/ and scripts/ for distinctive
words of the three texts found them only in `settings.rs`, and the host settings goldens were seen to open only
Connection, Credentials and Tunnels. So swapping the on and off texts would pass. The state with own sessions on and
commands off, the only one that shows the third text, is never pushed.

The test's 'Specified' part lists what it checks and does not mention the commands help, so the name and the reason
claim more than the test does. `CONTRACT/agent-cli-approvals.md` R-4WE27, which governs the narrower switch's help, is
enforced by review only.

How to verify: compare the strings in the test's states table with the `Permission::Commands` arms of help. From source;
no mutation was tried.

Fix: assert one distinctive phrase per commands text, and add the state with own sessions on and commands off.

Confidence: confirmed from source.
