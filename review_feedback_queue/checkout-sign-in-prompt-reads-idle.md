# A new checkout waiting for Git sign-in reads idle, as if the agent had finished

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user launches an agent on a private repository with a first message and goes back to other work. The host has no saved
Git credentials, so the clone stops at "Username for https://github.com". After a few seconds the row reads Idle, which
normally means that the agent finished its turn. No waiting mark, bell or phone alert comes. The user returns later to
find that the agent never started. A launch that waits silently behind another clone of the same repository reads Idle
too.

## Details

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Source and contract
analysis only; nothing was run.

Suggested bucket: `high`. Missing credentials are an ordinary first-run event, and the list says the opposite of what is
true. Two of the four reviewers who reported it suggested `other`, because a user who stays on the new session sees the
prompt.

The checkout is prepared in the session's own terminal before the agent starts. Git may prompt there
(`GIT_TERMINAL_PROMPT=1`, `crates/farhelm-supervisor/src/launch.rs`, `git_preparation_command`, about 3119). The sampler
already reads that screen with the reader of the agent that will start later. Git's output matches none of its rules, so
change counting applies: Running while the text changes, Idle after three unchanged samples, never Waiting
(`agent_kind/screen_reader.rs:462`, 312).

Farhelm knows better. A durable record says whether the clone or the post-clone command is still running, and a marker
is written just before the agent takes over the terminal. The status code reads that record only after the terminal has
ended (`service/status.rs`, `interrupted_preparation_detail`, about 819), and `live_status` (about 492) never does.

With the turn-finished sound on, the change from Running to Idle plays it
(`crates/gui/farhelm-gui/src/sounds/rules.rs:251`). A quiet post-clone command looks the same. Agents without a terminal
are not affected: their Git prompts are off and the clone fails instead (R-20EX4).

Verify by reading, or with a session whose stand-in `git` prints a prompt and waits.

Fix: while preparation is unfinished, never list the session as Idle. Show that the checkout is being set up, and read
Waiting once the screen has been still for the usual count, or when its last line is a known credential prompt. A wait
for another clone should say so instead of asking for attention.

Confidence: confirmed from source. Possible cover: R-XBHY2 and R-H041Z say that the generic reader never reads waiting,
because "a blocked agent and a finished one are equally quiet", and R-HSP22 accepts that an agent's screen may be
misread. All three speak of an agent, and here none is running. R-NDD3T defines Idle as an agent "at rest, with no
pending ask". `plans/queue/git-credentials-ssh-hosts.md` makes some of these prompts rarer and leaves the status as it
is.
