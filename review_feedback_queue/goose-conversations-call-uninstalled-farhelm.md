# Goose conversations started by Farhelm still try to run it after an uninstall

Reviewed commit: 938d65a9637a02e21af0f13df8500d18aa3c87ba

## TLDR

A Goose conversation that was started through Farhelm remembers to run Farhelm each time it is resumed. After Farhelm is
uninstalled, resuming such a conversation by hand still tries to run it, and the program is gone. Uninstall doesn't
mention this.

## Details

Bucket: `other`. No data is lost, and only Goose conversations started through Farhelm are affected. It would be `high`
if Goose refuses to resume the conversation when the extension can't start. That was not checked.

Found while planning the triage outcomes and recorded at the maintainer's request on 2026-12-24. Source and contract
reading only; nothing was executed.

Coverage check when recorded: partly covered, and the cover is about to go.
`uninstall-leaves-grok-and-antigravity-hooks.md` mentions this as a related case, but its recorded outcome and
completion criteria name only Grok and Antigravity. The plan `host-uninstall-is-complete` carries out that outcome,
doesn't mention this case, and removes the file. No TODO.md or BUGS.md entry covers it. FILTER.md's filter for agents
without first-class support was not applied, because the maintainer asked for this entry.

Location: `crates/farhelm-supervisor/src/agent_kind/goose.rs:161`

A new Goose launch gets `--with-extension` with `REPORTER_EXTENSION`, which is
`farhelm-reporter:sh -c 'exec "${FARHELM_GOOSE_REPORTER_EXE:-farhelm}" internal goose-hook'`. Goose saves it with the
conversation and starts it on every resume, a manual one included. Farhelm sets `FARHELM_GOOSE_REPORTER_EXE` only for
its own launches, so a manual resume outside Farhelm runs `farhelm` from `PATH`. Local uninstall removes that program:
on a Mac the Terminal link, when it is Farhelm's own (R-92HBN), and on Linux the installed command.

What uninstall says (`crates/farhelm/src/uninstall.rs:152`): the preview names the data folder and says that "agent
tools and dependencies are untouched". The final message says "User data was retained." Neither mentions Goose.

What the rules say:

- R-4XC14 and R-A3KJQ (`crates/farhelm-supervisor/src/agent_kind/CONTRACT.md`) describe the saved command and its
  fallback to `farhelm` on `PATH`, and freeze them for newer Farhelm versions. They say nothing about uninstall.
- R-E9EEE (`CONTRACT/install-local.md`) has uninstall leave agents' own data untouched, so editing Goose's conversations
  is not an option.
- R-S2GM6 says that completion names the retained data locations and never presents itself as erasing all traces.

Verify: start a conversation through Farhelm, uninstall on a disposable machine, then resume the conversation with Goose
itself and see what it shows.

Fix: first find out what Goose shows. If it is only a warning, one sentence in the uninstall's text or in the uninstall
guide may be enough: Goose conversations started through Farhelm still try to run it when resumed. A command that ends
quietly when `farhelm` is missing would help only new conversations, because the old command is already saved, and it
would have to respect R-4XC14.

Confidence: confirmed from source for the saved command, its fallback and the uninstall's text. That Goose replays the
extension is taken from R-4XC14 and was not tested. Not confirmed: what Goose shows, and whether it still opens the
conversation. For a remote host I did not check whether `farhelm` is on an ordinary shell's `PATH` before the uninstall;
if it isn't, a manual resume there fails the same way with Farhelm installed.

Possible cover: the related-case paragraph in `uninstall-leaves-grok-and-antigravity-hooks.md`, while that file is
queued.

The whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9 adds that the same failure can be
expected on remote hosts while Farhelm is still installed, and that the documentation says the opposite.

Remote setup installs the program at `~/.local/lib/farhelm/farhelm`, and the review found no step that links it into a
folder on the `PATH`. A user who starts Goose through Farhelm on an SSH host, later logs in there and resumes the
conversation with Goose's own command therefore runs the saved command without a `farhelm` to find. This repeats on
every resume of that conversation.

The user who looks up the unknown extension is misled.
`website/src/content/docs/docs/how-it-works/agent-hook-injection.md`, "How each agent is wired up", lists Goose among
the agents that receive the tracking extension "through launch arguments for that run only", and names Codex as "the one
small exception". `website/src/content/docs/docs/agents/goose.md` does not mention that the extension is saved with the
conversation, although R-4XC14 says so.

Fix, beside the one above: correct both pages as part of the behavior change. A command that ends quietly when `farhelm`
is missing would help remote hosts as well as uninstalled ones, for conversations started from then on.

Confidence: confirmed from source for the saved command and for the documentation. The missing link rests on a source
search. Still not confirmed: what Goose shows, and whether it still opens the conversation. The installed Goose program
contains the text "Failed to start extension", which suggests a visible warning.

A default Mac meets this too. The saved command falls back to `farhelm` on `PATH`
(`crates/farhelm-supervisor/src/agent_kind/goose.rs:161-162`), and the installer puts the command in `~/.local/bin`,
which is not on a default Mac's `PATH`.

One reviewer read Goose's source and reported that a resumed conversation loads its saved extensions and collects
failures instead of stopping (`goose-cli/src/session/builder.rs`), and that Goose issue 12266 quotes
`Failed to start extension ... continuing without it`. If that holds, the conversation opens and only a warning appears.
This was not checked again.
