# Uninstalling Farhelm leaves its Grok and Antigravity hooks behind without saying so

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Someone who turned on conversation setup for Grok or Antigravity and later uninstalls Farhelm, on their own machine or
on a remote host, is left with Farhelm's hooks in those agents' own global configuration. The hooks name a program that
is now gone, so each later session of that agent keeps trying to run it. Uninstall neither removes the hooks nor
mentions them.

## Details

Bucket: `other`. It is opt-in and nothing is lost, but it affects the user's other tools for as long as the files stay.
It would be `high` if either agent shows an error each turn or blocks a prompt when a hook's command is missing; that
was not established.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `cli-3/f4`, `sup-agent-kind-2/l9`. Source and contract analysis only, unless the
text says otherwise.

Coverage check when recorded: R-VH2PB accepts that turning setup off leaves the files, not that uninstall does.
FILTER.md's filter for harnesses without first-class support needs a rare trigger, which an ordinary uninstall is not.

Location: `crates/farhelm/src/uninstall.rs:103`

With the opt-in on, each launch writes `~/.grok/hooks/farhelm.json` (or under `GROK_HOME`) with SessionStart,
UserPromptSubmit and Stop (`crates/farhelm-supervisor/src/agent_kind/grok.rs:28-53`), or `plugin.json` and `hooks.json`
under `~/.gemini/config/plugins/farhelm/` with SessionStart and Stop (`agent_kind/antigravity.rs:10-51`), through
`service/core.rs:16352-16357` with `session_farhelm_exe_str`. That is the forwarder in the Mac app layout and otherwise
the supervisor's own program path (`core.rs:6628-6638`). The command does not check that the program exists
(`hook_command`, `agent_kind/mod.rs`, from line 1188). `persistent_hooks.rs` module docs: 'every session of the agent on
the machine runs them, inside Farhelm or not'.

Local uninstall removes the app with the forwarder, or the flat CLI on Linux
(`crates/farhelm/src/uninstall.rs:103-133`), and says `retain data under <state dir>` and 'agent tools ... are
untouched' (`uninstall.rs:152-153`). `uninstall.rs` and its rules never name these files.

Remote uninstall (`crates/farhelm-helm/src/provisioning/plan.rs`, `plan_uninstall` from line 914): the whole plan on
Linux is disable unit, remove unit file, daemon-reload, stop supervisor and its hosts, remove the lib directory, forget
the host; on a Mac, remove plist, stop job, remove lib directory, forget. The host commands (`backend.rs`, disable,
`remove_unit`, stop, `remove_directory`, from line 3517) touch only those paths and the hosts/agents socket directories.
The lib directory holds the farhelm the supervisor must run from (R-8QYT7), which is the program the hook files name, so
it goes. The only kept item the confirmation names is the data directory (`plan.rs:560-566`), pinned word for word by
`uninstall_plans_the_removals_and_names_the_kept_data` (`provisioning.rs`, from line 8008). The planner cannot know of
the hook files: the inspection never looks at them.

Is it accepted? No rule found that does. R-VH2PB (`CONTRACT/agent-integration.md`) accepts that 'turning setup off
leaves the files in place', with the setting naming the path; it does not mention uninstall, and it promises that
outside Farhelm the hooks 'only answer the agent', which they cannot once the program is gone. R-HR0F4 and R-4RW2Y call
the files Farhelm's own. R-D9RM5 (`CONTRACT/hosts-provisioning.md`) lists what goes and says the data directory stays;
it does not mention them. R-YWC78 and R-EZXJ6 accept two other leftovers (an old tmux server, linger). R-S2GM6 and
R-E9EEE (local) do not name them. `HISTORY.md`'s entries for these rules (2026-10-01, 2026-12-08) do not discuss
uninstall. The user guides (`get-started/uninstall.md`; `using/manage-hosts.mdx:135-138`, 'leaves two things alone')
omit them too.

How to verify: compare the plan's actions and kept note with a host whose home has the files.

Fix: have both uninstalls look for Farhelm's own hook files and either name them with how to delete them or remove them
when their content is exactly what Farhelm writes; add a rule.

The agents' documentation pages say that the file persists and how to delete it, but only in connection with turning the
setting off. `website/src/content/docs/docs/get-started/uninstall.md` lists what stays and does not name these files.
The local preview and completion text name only the retained state directory (`uninstall.rs:152`, 205).

Related case: Goose conversations started by Farhelm also keep a command that runs `farhelm`. Goose saves the
farhelm-reporter extension with the conversation and replays it on every resume, including a manual one long after the
Farhelm session is gone (`agent_kind/goose.rs:162`, R-4XC14). Outside Farhelm it falls back to `farhelm` on PATH, which
uninstall removes when it is Farhelm's own Terminal link (R-92HBN) or, on Linux, the installed CLI. That declaration
sits in Goose's own conversation data, so naming it in the uninstall text is the realistic remedy there. What Goose
shows when the extension can't start was not verified.

Confidence: confirmed from source for both uninstalls; the visible effect is unverified.

Possible cover: none that covers uninstall; R-VH2PB is the nearest.

The whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9` adds this. The text that asks for
the user's consent makes a promise that uninstalling breaks. It says that the hooks stay installed and that outside
Farhelm the agent still runs them, `and they quietly do nothing` (`consent()`,
`crates/gui/farhelm-gui/src/hook_setup.rs:103-108`). That holds only while the Farhelm program is there. The text that
says which file to delete (`removal()`, `:114-122`) is in the same app, so it goes with the uninstall.

Naming the files at uninstall, as planned, leaves that sentence as it is. Fix it in the same change: say that the hooks
need Farhelm to stay installed and should be deleted when it is uninstalled. A hook command that ends quietly when the
program is missing, with Antigravity's empty answer, would make the promise true instead.

The two website pages about uninstalling say that coding agents and their settings are kept, without saying that Farhelm
changed those settings. Confirmed from source. What Grok and Antigravity show when a hook's program is missing is still
unverified.
