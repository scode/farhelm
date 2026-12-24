# Setting a per-host post-clone command needs a host number that nothing shows with the host's name

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The only way to give one host its own command to run after cloning is 'farhelm helm checkout-config set-post-clone
--host NUMBER'. The host list shows names and long IDs, not that number. A wrong number prints only a list of valid
numbers, without names, and a successful change confirms 'host 3', without the name. With several hosts a person has to
guess, and a wrong guess saves a command that will run after each clone on another machine.

## Details

Bucket: `other`. The established problem is a missing lookup in a niche command. The wrong-host write depends on a
person guessing, and it can be undone. `high` is arguable because the saved text later runs as a shell command on the
host it was saved for.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `cli-1/l8`. Source and contract analysis only, unless the text says otherwise.

Coverage check when recorded: R-CNYS2 makes the command line the only route and R-BBSA6 says `--host <id>`; neither
accepts that the number can't be looked up.

Location: `crates/farhelm/src/main.rs:1349`

Every checkout-config verb takes --host as an i64 'Registered host id' (`crates/farhelm/src/main.rs:1341-1403`).
'farhelm agent hosts' prints the entry UUID and the display name (`crates/farhelm-proto/src/lib.rs:3246-3251`,
`crates/farhelm/src/render.rs:77`), and the JSON note in `main.rs` says host IDs are 'the entry UUID rather than the
helm's integer row ID', a change from 2b2216eaf (#2368). `checkout_config_cli` refuses an unregistered number with
'registered host ids: 1, 2, 3' and no names (`crates/farhelm-helm/src/checkout_config.rs:1764-1777`), and both the
confirmation and 'show' identify the host only as 'host N' (1778-1781, 1828-1832). The only place found that pairs the
number with a destination is the helm's log (for example `crates/farhelm-helm/src/manager.rs:2261-2266`). The app code
was searched only for a printed host number, and none was found. `CONTRACT/checkouts.md`, R-CNYS2, makes this command
the only route: 'Per-host post-clone overrides remain command-line only'. R-BBSA6 (`crates/farhelm/CONTRACT.md`)
specifies `--host <id>` without saying which ID or where to read it, which is a gap in the rule.

Fix: accept the display name or entry UUID as other host selectors do, and print the name in the refusal, the
confirmation and show.

Confidence: confirmed by source for the selector and the messages, not executed; likely for the claim that no other
user-facing surface shows the number.

Possible cover: R-BBSA6 and R-CNYS2, as above; neither accepts the missing lookup.
