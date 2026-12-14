---
kind: breaking
---

Codex sessions now use temporary per-session profiles instead of deprecated command-line overrides. To pass a session's
settings to Codex without modifying your `config.toml`, Farhelm used to pass `-c` overrides; Codex has deprecated `-c`,
so Farhelm now writes a temporary per-session profile file and passes it with `--profile`. New launches refuse `-p` or
`--profile` in Custom permission flags, and an existing Codex session with either saved in its Custom flags fails on
Restart or Replace until you remove the flag with "Replace with…".

The profile carries Farhelm's settings for the launch (its conversation hooks, the reasoning effort and workspace trust
you chose, and the API endpoint a recipe or host selects). Farhelm writes it into Codex's configuration folder,
`$CODEX_HOME` (normally `~/.codex`), leaves your own `config.toml` there untouched, and removes the profile file when
the session is restarted or deleted. Guarded Codex sessions now start with Codex's `--approve-for-me`, and their profile
also carries Guarded's settings, so a conversation you start later in the session (`/new`, `/clear`) stays Guarded too. A Guarded Codex session
started before 0.47.0-rc.6 also gains Codex's automatic review of eligible actions at its next Restart or Replace,
since the profile carries it: actions Codex used to ask you about can then be approved by Codex's reviewer.

Caveats: a Codex session that needs the profile (hooks are on by default, and so is Guarded) now fails to start when
Codex's configuration folder cannot be written, or when Codex cannot be asked where that folder is: an agent wrapper or
`codex` script that does not pass `codex app-server` through, no `codex` on the login shell's PATH for a custom command,
or a Codex that does not answer within 30 seconds. The session's error says which. A wrapper that runs Codex
in a container or sandbox with its own Codex folder used to get Farhelm's settings on the command line and no longer
does: its session runs without them, with no warning (or fails to start when that folder's path cannot be written on the
host), unless the same folder is visible at the same path on the host and inside the container. A custom command that
sets `CODEX_HOME` inline, or runs a program not named `codex` that uses another folder, likewise runs without them; set
`CODEX_HOME` in your login shell instead.

Context for curation: the first paragraph follows the plan's settled release note, which the maintainer approved as a
highlighted Breaking entry. Its wording was: "**Codex sessions now use temporary per-session profiles instead of
deprecated command-line overrides.** To pass session settings to Codex without modifying your `config.toml`, Farhelm
previously used `-c` overrides; because Codex has deprecated `-c`, Farhelm now uses temporary per-session `--profile`
files instead. New launches refuse `-p` or `--profile` in Custom permission flags, and any existing Codex session with
those flags saved will fail on Restart or Replace until you remove the flag with "Replace with…"." The saved session
fails because Codex refuses a second `--profile`, and Codex prints that error in the session's terminal. Reusing such a
session elsewhere: Replace with and the desktop's Clone compose the launch again from the session's choices, and a
template is composed when it launches, so there a saved `-p` or `--profile` is refused with Farhelm's own message; an
agent's clone or inherited spawn reuses the saved command, which then fails at start the same way Restart does. Verify
before using this in the entry.

Context for curation: to find the right folder, Farhelm briefly asks Codex itself where its configuration folder is just
before the session starts, running the session's own `codex` (and any agent wrapper in front of it) once more, so a
wrapper or a `codex` wrapper script that points `CODEX_HOME` elsewhere still gets the profile. A custom command launch
is asked as plain `codex`, so a command that sets `CODEX_HOME` inline or runs a differently named program is not
followed, and such a command now also needs some `codex` on the login shell's PATH that answers. When Codex cannot be
asked, the launch fails with an error naming the reason and what to check, rather than guessing the folder: a guess that
missed would have started the session without the profile's settings and with no sign of it, including Guarded's
settings for later conversations. A trusted project's own `.codex/config.toml` can override what the profile carries, Guarded's
settings for later conversations included; `--approve-for-me` still holds for the conversation the launch opens. A crash
can leave a profile file behind (named `farhelm-<session>-<generation>.config.toml`); nothing sweeps them. Codex 0.172.0
is the oldest version checked to read the profile. Codex documents `--approve-for-me` as applying only to the
conversation a launch opens, where the old Guarded flags applied to the whole process; the profile's copy of Guarded's
settings is what covers later conversations, and that effect was not checked against a live Codex `/new` turn.

Context for curation: sessions started before this release keep their old command, `-c` words included, through a plain
Restart or Replace, which reuse the saved command; a launch Farhelm composes again (Clone, Replace with) gets the new
one. The profile still applies to those plain Restarts, so a Guarded session saved before 0.47.0-rc.6, whose old
flags lack the reviewer, gains it then; the maintainer accepted that on 2026-12-14 rather than adding a stored marker
to keep the old behavior. On a host that asks before YOLO launches, an agent can no longer clone or spawn from any Codex session started
before this release. An agent may copy a session there only when it is not YOLO and its saved commands are exactly what
Farhelm composes now from the session's choices. For Codex that leaves only Guarded sessions (YOLO, Custom and sessions
with no recorded mode were already refused), and every older Guarded Codex session's command differs now: it carries the
old Guarded flags, and also the `-c` words for a reasoning effort or workspace trust it chose. The change bumps the
protocol, so remote hosts need the update (report to the maintainer per the editorial guidance rather than as a public
entry).

Context for curation: the unreleased fragment `codex-guarded-review.md` describes the same Guarded Codex feature (Codex
reviewing eligible actions for you in the workspace sandbox) as it was introduced with the old flags. This change keeps
that behavior and moves it to `--approve-for-me` plus the profile, so the two entries overlap and probably belong
together in the notes.
