---
kind: added
---

Experimental: you can now launch Antigravity through the Agent Client Protocol, as the new **Antigravity (ACP)** agent
type beside the existing terminal mode, with its own terminal-styled view, permission questions answered in the
session, and exact Waiting status. It is labeled experimental wherever it appears: in the session launcher, an amber
Experimental badge marks it wherever it is offered, and choosing it shows an amber warning right under the agent
choices; the ordinary Antigravity terminal mode is unchanged.

This is the release note of the plan `directly-integrated-harnesses-acp`, and it covers the whole plan as built, so the
curator should read it against the plan's merged state. The protocol, helm and CLI PR added the agent type, its launch
rules and the protocol messages its view uses. The supervisor PR made a supervisor run it: the agent runs in a process
of Farhelm's own on the session's host, so a turn and a pending permission question survive the supervisor restarting or
updating, and Restart, Restart with (a conversation you name included), Stop and Delete work for it (Restart has the
caveat below). PR 4 added the desktop view and PR 5 the docs (an Antigravity (ACP) section on the Antigravity page, and
notes on the pages it touches).

The plan `acp-launcher-experimental-badge` made the launcher's marking prominent: its first PR replaced the
"· experimental" words on the agent choice with the amber badge and an amber edge, and its second put the same badge on
search results (the agent type, its models and templates that choose it), the model list's rows for it, recent setups
and Restart with's held agent, and moved the explanation from a quiet line under the prompt to an amber callout right
under the agent choices. Open sessions keep their quiet marking.

Caveat: an Antigravity (ACP) session has no terminal of its own, so a managed checkout's clone, or a prepared checkout's
update, for it cannot ask for credentials; one that needs them fails instead of prompting. Shell tabs in the session are
ordinary terminals.

Caveat: when an Antigravity (ACP) session fails after its agent started, it shows error and its agent may stay
running, idle, until you stop, restart, replace or delete the session. Until then it blocks a host's Uninstall, and
Delete and Replace ask first, saying the agent may still be running. Once you stop it, or its agent ends on its own, the
session keeps showing error but counts as ended: Uninstall no longer refuses it, and Delete and Replace treat it like
any other ended session.

Guarded mode caveat — When you start or restart a Guarded Antigravity (ACP) session or open a new conversation with
`/clear`, Farhelm checks that the agent is in a mode that can ask for permission. If Farhelm can't confirm that mode
or the agent reports leaving it during setup, Farhelm sends no prompts, even if the agent switches back. The error
names the agent's mode when known and explains that a YOLO launch runs the agent in that mode. A malformed answer to
the mode switch confirms nothing: Farhelm keeps prompts waiting until the agent really answers.

Caveat: Restart of an Antigravity (ACP) session only ever continues its conversation. If the agent cannot resume or load
it, the Restart fails with an error naming the conversation, keeps the transcript and opens no new conversation;
Replace starts the session over. After a resume or load that failed, Restart stays offered for another try. While the
session's agent can continue no conversation at all (after Restart with such a launch, say), Restart is not offered,
but the session keeps the conversation it had: Restart with a launch whose agent can continue it, naming that
conversation (the failed Restart's error gives its ID), continues it. A new session that names a conversation the
agent cannot open fails the same way, with an error naming it, opens no new conversation and does not send its initial
prompt; Replace starts it over.

After a Restart, a tool call the earlier run left unfinished shows as cancelled above the Restart line.

When a Restart replays a long conversation and the start then fails, the session still shows the output of preparing
the start (such as a login shell's messages) ahead of the newest part of the replay.

When preparing an Antigravity (ACP) session's start prints more than 40 lines (a verbose post-clone command, say) and
the start then fails, the session says how many lines it did not show and shows the last few, which usually hold the
error.

Curator context, not for the entry: after a Restart, the line an answered permission request leaves in the transcript
names the new run's request, never a request the earlier run left waiting under the same ID.

Curator context, not for the entry: after a Restart, a thought the user opened or folded keeps that state when the
session is reopened later, also once the earlier run has aged out of the transcript.

Curator context, not for the entry: an agent that closes its output just as it opens the conversation never reads
as ready, so a queued prompt is not sent only to be refused; its start fails, at once if the agent exits and after five
seconds if it keeps running.

Curator context, not for the entry: an echo of the user's own message from the agent outside a conversation load shows
as a dim "unhandled user_message_chunk" note rather than as a prompt. No current Antigravity version is known to send
one.

The desktop view draws the session as a transcript with a prompt editor: a prompt typed while the agent works goes at
once and ends the turn it was on, while one typed while the agent starts, before the previous prompt reached the agent,
or while a permission question waits, waits in a queue on the agent's host, so it still goes out after you close the
app, switch sessions or lose the connection, and every window shows the same queue; a permission question shows the
whole command or diff and is answered with its buttons, with `y`, `a`, `n` or a digit while the editor is empty, or with
Option and a digit while a draft is typed; files and images you paste or drop appear as removable chips once they finish
uploading to the host. Up and Down recall earlier prompts; a drag across rows copies them as shown; web addresses open
on click (in the Mac app, a remote session's `localhost` address says whose port it is on hover, and Cmd-click opens it
through a tunnel, as in a terminal); file paths offer the same checked download and copy as a path printed in a
terminal. The transcript and the editor follow the terminal text size, and the transcript is a tab stop you can scroll
with the keyboard.

A web address or file path in a reply stays one link even if the agent formats part of it as bold or inline code. An
address or path that contains or touches a visible escape such as `<U+202E>` stays plain text.

For a `localhost` link in a reply, the Mac app refuses both plain clicks and Cmd-clicks until it knows where the
session runs. In a remote session, the preview showing the host and port must already be on screen when you press
the mouse button. If you click too soon, Farhelm explains why the link didn’t open. Each copy of an address in a reply
gets its own preview.

The 4,096-byte limit for tunneling a `localhost` link applies to the address as printed, just as in a shell tab. If the
full destination won’t fit in the preview, Farhelm refuses the click.

Switching to a shell tab while holding the mouse button down on a link in an agent's reply cancels the click, even if
you return to the same link before letting go. Farhelm also cancels the click if you start another click or your Mac
treats the release as a right-click because you pressed Control partway through.

Links in a reply follow a terminal's click rules too. A refused click stays refused until you move the pointer to
another link, the reason shows above any approval card, a file download's result replaces an earlier refusal, and a
link's preview closes when the reply scrolls under the pointer. In a window too small for a preview to fit beside the
pointer, a click explains that the window needs to be larger. A single line longer than 8,192 characters gets no links,
as in a terminal.

Only files that have finished uploading go with a prompt, but waiting and running uploads count toward its limit of 32
attachments. If a drop or paste would put you over the limit, Farhelm uploads none of those files and says so even when
it also shows a note about an unsent prompt.

The cursor starts on the same line as the `›` prompt mark. When the prompt wraps or you press Shift+Enter, the next
line starts under the first character.

Typing `/` at the start of a prompt opens a menu above the editor. Farhelm's `/clear` discards queued prompts and
starts a new conversation if the agent is idle and ready.
`/model` and `/effort` list the agent's models and efforts and switch to the one you pick, and the commands the agent
offers follow, each sent as a prompt. The line under the editor shows the current model and effort beside the mode.
(Added by the plan `acp-slash-commands`.)

Farhelm discards waiting prompts without asking, even if the agent is busy, a question is open or starting the new
conversation fails. The host discards them when it processes the command and reports one count of what it discarded. If
the connection drops, prompts on the host may still go through, including one you took back from the queue; a warning
says so. Uploaded files stay on the host and attachments in the editor stay there.

The app shows the new conversation only once Farhelm has saved it on the agent's host, so a dropped connection can no
longer bring back the conversation you cleared after the app showed the new one, with later prompts and Restart going
to the old conversation. If the connection drops before that save, the clear can still fail with a warning that the
conversation was not cleared. (Added by the plan `clear-and-restart`.)

`/clear`, `/model` and `/effort` never wait in the queue; the agent's own commands queue as prompts do. While the
session is reconnecting, Enter sends nothing: a prompt or command is refused with a note and stays in the editor,
attached files included. There is no `/mode` command yet. A model or effort picked with `/model` or `/effort` lasts
until the agent stops: `/clear` keeps it, but Restart starts again from the session's launch settings, Restart with
opens on them, and the session list and details bar keep naming them.

From `farhelm agent`, the agent type is `--agent antigravity-acp`; it accepts `--prompt` and `--conversation` and cannot
be the declared agent type of a `--command` launch.

When an agent asks to start Antigravity (ACP) in an existing conversation, the approval card shows the full conversation
ID on its own row so you can check where the first message will go.

When an agent asks to restart an Antigravity (ACP) session, the approval card shows the full saved command, including
any wrapper and YOLO flag. Both Launch and Restart cards explain that Antigravity resumes the conversation over ACP
after it starts.

When an Antigravity (ACP) agent stops reading its input while it keeps writing (a flood of requests, say), Farhelm no
longer lets the messages waiting for it grow until the session cannot be reopened after a reconnect or a supervisor
restart: it stops reading the agent's output, refuses new prompts with "the agent is not reading its input", and carries
on from where it stopped once the agent catches up, with viewers still attached and no accepted prompt lost. Caveat: Farhelm now
holds Antigravity (ACP) conversation IDs to 128 bytes, the size `/clear` already required. A new session or Restart
whose agent opens a conversation with a longer ID fails with an error giving its size, and sends no prompt. A session
saved by an earlier build with such an ID keeps its transcript, but takes no further prompt, cancel, mode or setting;
`/clear` or Replace starts afresh. Every warning about a prompt Farhelm dropped unsent now quotes its start.

Context for curation: this came from a review finding, not a report from use. Antigravity has not been seen to return
long conversation IDs, so the 128-byte limit is not expected to stop real sessions.

When an Antigravity (ACP) session's agent switches to a mode that acts without asking, its session row shows the
YOLO shield for the rest of that run and its summary card adds "YOLO observed". The hover and the screen reader
description name the agent's reported switch and still describe the Guarded launch.

Caveat: `antigravity-acp` is now a reserved agent name. A custom agent registered with the ID `antigravity-acp` before
this release keeps its sessions, saved templates and launcher entry and can still be edited, but
`--agent antigravity-acp` now starts the new built-in agent type instead of it, and `farhelm agent agents` may list
both; register it again under another ID to reach it from the agent CLI.

The later plan `antigravity-acp-mid-turn-prompts` amends this entry: Antigravity (ACP) takes a prompt while a turn is
still open (one held open by a command the agent left running in the background, say), so its supervisor PR sends such a
prompt at once instead of queueing it until the turn ends, and its desktop PR sends a prompt typed then at once (the
desktop sentence above already describes this). The open turn then ends as
finished, and the commands the agent left running keep running into the new turn. Nothing goes at once while a
permission question waits or after a cancel. Prompts that arrive while the session is still starting now follow the
initial prompt right away, oldest first. The session's metadata on the stream gains an optional flag for this, absent
when false, with no protocol bump; a session started before the change keeps queueing until its next start or Restart.

The later plan `acp-agent-ready-cue` amends this entry. Its notice PR stops showing the agent's routine usage reports as
an "unhandled usage_update" notice (the transcript showed one after the agent's first turn), and a notice for an update
Farhelm does not handle no longer shows a second dot in front of its text. Its desktop PR shows how the agent's start is
going: the line at the top of the transcript reads `◐ starting…` while the agent sets up and the `›` in front of the
prompt editor lights up once it takes prompts. Once it does, if no turn has started yet the line reads `● ready`, and an
"Agent ready" line shows below the transcript as long as no prompt is also queued or on its way; neither shows when the
session's initial prompt already started a turn (caveat: both can show again on reopening a long-running session with no
turn running whose turns have all aged out of the transcript Farhelm keeps). Prompts typed while the agent starts wait
in the host's queue and go out in order once it is ready. A managed checkout's clone or update notices show while the
agent starts and hide once it is ready, staying if setup fails. When the agent could not be set up to take prompts, or
Farhelm lost its connection to it, a calm line replaces the prompt editor and the transcript stays readable. Its review
fixes also stop a Restart of an agent that had ended from opening on an "ended" line with no prompt editor.

With the editor empty, Ctrl+C can interrupt a turn as soon as you send a prompt, even before the app shows the turn
starting. Escape does the same when no prompt is queued. If another turn has already taken over when the interrupt
arrives, it interrupts that turn; one pressed while the agent starts does nothing when prompts you queued take over its
first turn at once. With a prompt queued, Escape in an empty editor takes the newest one the window shows back into the
editor, attached files included. If you have started a new draft or attached files meanwhile, it goes to the prompt
history (Up) instead, with a note naming it and saying how many files to attach again. If that prompt has just gone out
to the agent before the window caught up, the press does nothing rather than cancelling the turn (and the background
commands it carries); a second press, once the window shows the prompt sending, cancels it. This comes from the plans
`queued-prompt-delivery` and `acp-supervisor-prompt-queue`.

The later plan `acp-viewer-step-order` amends this entry: a warning about something Farhelm refused (a `/clear` sent
right after a prompt, say) no longer lands between a prompt and the turn it starts. Such a warning could make the app
drop an early Ctrl+C or Escape, or leave a prompt sent while the agent started showing as waiting until you reconnected.

A prompt goes only to the run of the agent it was typed for. If the session comes back with another run (a Restart made
while the prompt was on its way, say) and the new run never got it, it is dropped with a note that the agent restarted,
naming it, rather than sent into the new run or put back in the editor. Restart starts the new run with nothing queued
and names each prompt the old run still held in a warning, which shows below the conversation when the agent replays it
on Restart. The draft and its chips stay. This also comes from the plan `queued-prompt-delivery`, and bumps the protocol
to 105: the direct-agent snapshot now names its run.

Queued prompts keep going out while you look at another session, and coming back shows the same queue. At most 16
prompts (128 KiB) can wait; past that the app keeps the draft and says why. A prompt the host does not take (while the
agent's output is backed up, say) comes back to the editor once a later prompt of yours reaches the host; with none
after it, it shows as sending until the app reconnects, and Escape does nothing meanwhile, though Ctrl+C still
interrupts. This also comes from the plans `queued-prompt-delivery` and `acp-supervisor-prompt-queue`.

When a prompt may not have reached the agent, the note naming it now stays beside the editor through a `/model` or
`/effort` change, whether the change goes through or is refused; a refusal shows on its own line under the note instead
of replacing it. The editor's other refusals (a prompt that is too long, say) are no longer hidden while that note shows,
and they too sit beside the editor rather than at the end of the transcript, so they stay in view however far the
transcript is scrolled. This also comes from the plan `queued-prompt-delivery`.

Holding Escape or Ctrl+C in an agent's prompt editor now acts only once: each queued prompt taken back, draft cleared or
turn cancelled needs a press of its own. Before, a held Escape could take back every queued prompt and then cancel the
turn, stopping the commands the agent left running, and a held Ctrl+C could clear the draft and then cancel the turn.
Copying a selection and closing the command menu are unchanged. This also comes from the plan `queued-prompt-delivery`.

The later plan `permission-request-integrity` amends this entry. Its first PR gives every command the agent runs a
details drawer of its own, even when the agent gives a later command the name of an earlier, finished one, including
after a `/clear` or a Restart: each command keeps its own details and its own ending (completed, failed or cancelled),
folding or opening one never folds or opens another, and a permission question about a command shows that command's
details, never those of an earlier, finished one; with none, it shows the question's own title. A command the agent
starts under the name of one that is still running is that same command, as the agent's own messages cannot tell the
two apart. Commands already in a session's transcript when Farhelm is updated keep the names they had, so two of them
the agent named alike can still fold together. Caveat: if the session's host dropped output the agent wrote while
Farhelm's supervisor was down or far behind, a command can come back with its drawer folded or opened as you left another command, or
with your choice for it reset; permission questions still show the right command's details.

Its second PR makes a permission question show the whole action it asks about, exactly as the agent asked: a long
command in full, every file path, and every changed line of a diff, even in a large file, also after you reconnect or
Farhelm's supervisor restarts. If the agent changes the command while the question waits, the question keeps showing
what it asked, and the change shows in the command's details in the transcript. A question Farhelm cannot show in full
(one whose changed lines or text are too large, or with content the app cannot display, such as an image) is turned down
with a warning naming why, instead of shown in part. Caveat: a question that was already waiting when Farhelm was
updated shows its title alone and offers only its deny choices (if the agent offered none, any choice turns it down),
since its details were not kept.

Its third PR stops Enter from answering a waiting permission question when the prompt editor holds only attached files:
Enter sends them as your next prompt, or queues them until the agent can take it, instead of picking the question's
highlighted choice (by default Allow once). With a file attached, `y`, `a`, `n` and a choice's number type as usual and
the arrow keys leave the choice alone; Option and a choice's number still answer, and the question's key hint says so.
Caveat: a file counts once its upload finishes and it shows as a chip, so while it is still uploading Enter, `y`, `a`,
`n` and the choice numbers still answer the question and the arrow keys still move its choice.

Its fourth PR makes every keyboard answer to a permission question take a new keypress: holding a key down never answers,
Option and a choice's number included, and a held arrow key no longer moves the highlighted choice. Before, a key held
while you clicked a choice in the `/model` or `/effort` menu could answer a waiting question with its next repeat, such
as Allow always for a held `a`.

Caveat: on Linux, with an input method that types plain letters for you, `y`, `a`, `n` and the numbers now type into the
editor rather than answer, because Farhelm cannot tell its repeats from new presses; Alt and a number, the arrow keys
and Enter, and clicks still answer.

Its fifth PR makes a permission question's keys and clicks answer only the question as it is on screen. After a
reconnect that brought the question back with its choices in another order, or put a different question in its place,
the number keys, `y`, `a`, `n` and Enter answered with the choices first shown, and the short pause before an answer
counts did not start again. Now the pause, for clicks as for keys, starts again whenever the question changes or the
session reconnects, a click aimed at the question before it changed does nothing, and so does a choice Farhelm cannot
tell apart from another.

Its sixth PR shows a command that runs over several lines in full. Opening a command's row in the transcript now shows
its lines after the first, which used to be dropped, up to the row's usual 12 lines and a count of the rest. When the
agent asks permission for a command under a short title of its own, such as "Run shell command", the question now also
shows the command itself, every line, where it used to show only that title, and keeps showing it when the agent asks
about the same command again. Caveat: a question about a tool call that is too large for Farhelm to keep, that holds
content the app cannot display (such as an image), or that was already running when Farhelm was updated, is turned down
with a warning, even when the agent restates the whole action, until the agent reports that tool call again in full.

Its seventh PR checks that a waiting permission question keeps its whole command or diff, and stays answerable as it was
shown, while a long run of output pushes the command's own row out of the transcript the app keeps (more than 8,192
entries or 2 MiB of text), whether that happens before the question first shows or while you read it. The second PR's
change already does this; before it, the question lost those details while its buttons stayed active. Once the agent has
its answer, the app now lets go of the question's details at once, even for a session out of view.

For the curator, likely no entry: the seventh PR also makes the app treat a question settled and then asked again
identically under the same ID, in one burst of updates, as a new question with its own short pause. Before, it kept the
old pause, and when you had answered the first question in this window, the second stayed busy and could not be
answered. No known path reaches this in normal use: Farhelm numbers questions afresh only for each run, and a Restart
ends the app's connection, whose reconnect already restarts the pause and clears the busy state.

Its eighth PR keeps a command's details in the transcript after Farhelm's supervisor restarts or updates. A command
that touches many files with very long paths, or whose output is full of control characters, could have its row, or
its latest change, skipped when the session came back, so the row disappeared or showed an earlier version. Such a row
now shows the paths and parts that fit, saying how many more it leaves out (except a change that only lists paths,
which shows the ones that fit without a count), the same before and after the restart; the permission question still
shows the whole action. A question that was already waiting when Farhelm was updated, and so offers only its deny
choices, now comes with a warning saying why.

Its ninth PR keeps an earlier run's commands out of permission questions after a Restart. When Antigravity reopened the
conversation by replaying it, a command the earlier run was stopped in the middle of stayed running in the new run, so a
question in the new run that reused that command's name, before the agent announced its own command, showed the earlier
run's command, file paths and diff in place of those it left out, and Allow approved the new request. Such a command now
shows as cancelled once the replay finishes, and a question in the new run shows only what the agent says about its own
command; the earlier run's rows stay readable as they were. A permission question asked while the replay is still
running, or left waiting by a failed attempt to resume the conversation first, is turned down with a warning. A conversation that Restart resumes without a replay already behaved this way.

The protocol, helm and CLI PR bumped the protocol (to 97), and the supervisor PR the supervisor's database schema (to
41): report both for release testing, with no public remote-hosts entry.

The later plan `acp-failed-session-uninstall` amends this entry (it changed the Uninstall caveat above): before it, a
failed session kept blocking Uninstall and kept Delete and Replace asking as if its agent might still run even after you
stopped it, and the only way out was to delete it. The session list now reports when a failed session's agent has
ended, and the desktop app, `farhelm agent delete` (which no longer needs `--stop-if-running` for such a session with no
open tabs) and Uninstall all go by that. A marked Restart/Replace no longer leaves such a session out either. Farhelm
says the agent ended only when it saw the agent's process end or its background process is gone; while it cannot tell
(its connection to the agent is still coming back, say), the session keeps counting as possibly running. This rides on
protocol 105 with no bump.

The later plan `agent-run-cleanup` amends this entry (context for curation, probably too small to list): the supervisor
now checks that the private folder holding the agent processes' connection points (`agents` in Farhelm's state
directory) is a real folder owned by you with mode 0700 before it reconnects to, cleans up or ends an Antigravity (ACP)
agent, the same check terminal sessions already had. While that folder is in any other shape, Farhelm does not connect
to those agents and never treats them as ended: the app may keep showing a session's last known status; Stop, Restart, a
Delete that expects the agent to have ended, and a Replace of several sessions at once are refused with a message naming
the folder and what is wrong with it; and any other Delete is refused too, before it stops anything (since that plan's
PR 03), because it cannot end the agent's background process through that folder. If Farhelm cannot read the folder at
all, the message says so instead. The sessions come back on their own once the folder is private again, and Delete then
completes.

The same plan's PR 02 amends this entry too (context for curation, probably too small to list): if the supervisor stops
abruptly in the moment between starting an Antigravity (ACP) agent and recording that it started, the session no longer
stays without a transcript or questions while its agent keeps working. The next supervisor start, or a retry of that
same create request, finds that agent through what the launch saved, checks it is this session's agent for this
launch, and shows it, without sending the initial prompt again. An agent from an earlier launch of the session is never
taken in its place; if the check cannot be made (the private folder above in the wrong shape, say), the session stays as
it was until a later start or retry, or a Restart or Delete.

The same plan's PR 03 amends this entry too (context for curation, probably too small to list): deleting an Antigravity
(ACP) session now checks every earlier run of its agent that Farhelm recorded before it stops or removes anything. An
earlier run whose agent is still running (left behind by a Restart that could not end it, or a launch that never
finished starting) is ended with the session, its programs included, even by a Delete whose confirmation said the agent
had ended or covered only the failed run on screen, and so is it by a Replace's deletion of the original: the app only
ever shows the latest run, so that run is treated like a leftover background job. The same now holds for an earlier
run's agent left in a terminal session's host. If an earlier run's agent host stops answering, a Delete whose confirmation said
the agent had ended or covered only the failed run still refuses, since whether that run is alive cannot be told, until
the host answers again. (For curation: an earlier draft said a Delete confirmed to stop the agent ends that
host; per the specs, R-JTD92, a guarded Delete still refuses and only an unconditional Delete ends it; from a row
showing an ended agent or a failed run the app's Delete is guarded.) If an earlier run cannot be checked, or
Farhelm's record of it now points at another session's agent or cannot be read, every Delete is refused before it stops
the session's processes or closes its tabs, where before it could do both first and only then refuse. (For curation:
for the last session of a sandbox or container, the earlier unconditional Delete went on to seal and destroy the
environment rather than refuse, as read from the code during review; such a session now refuses before the seal, and
the environment's own Delete in Hosts still removes it.)

The same plan's PR 04 amends this entry too (context for curation, probably too small to list): Stop, Restart and
Delete of an Antigravity (ACP) session now also end the programs its agent started and kept in the foreground, such as a
dev server it ran, where no systemd scope holds the session (on macOS, or on Linux without a usable user session
manager). Before, those programs could keep running after the session was stopped, restarted or deleted. Farhelm finds
them from the agent process it identified when it last connected to the agent; a session whose agent Farhelm has not
yet connected to since it started is cleaned up as before. Caveat: if Farhelm cannot tell whether that agent process
still runs, Stop, Restart and Delete are refused and nothing is stopped; trying again usually goes through. (For
curation: one rare Restart refusal now comes after the agent's processes were stopped rather than before: when an agent
host left by an earlier failed Restart of the session does not confirm its shutdown. The refusal says the agent's
processes were stopped, and trying again usually settles that host.)

The same plan's PR 05 amends this entry too (context for curation, probably too small to list): restarting an
Antigravity (ACP) session whose agent Farhelm could not reconnect to (one whose launch was never confirmed, and that the
supervisor's start or a retried create could not take back, say) no longer leaves that launch running beside the new
agent. The Restart first waits for that launch's start to finish or ends it, then stops its agent and the programs the
agent started, and ends its background process, before the new agent starts; such a Restart carries no earlier
transcript, as before. Caveat: Farhelm cannot see whether that agent is working, so the Restart does not check before
stopping it, as a Restart of such a session never did; the app may still show the session's last known status, and asks
first if that was working. If Farhelm cannot tell whether that launch still runs, the Restart is refused with nothing
stopped and says an agent host this session recorded may still be running; trying again usually goes through. Before,
the Restart started the new agent without looking, so two agents could resume the same conversation in the same folder,
and the old one kept running until the session was deleted.

The same plan's PR 06 amends this entry too (context for curation, probably too small to list): restarting an
Antigravity (ACP) session no longer stops an agent that started working after you clicked Restart without asking. A
Restart can take a few seconds to make sure an earlier run of the session has ended, and a prompt sent meanwhile, or one
held during a `/clear` that finished meanwhile, could set the agent working; the Restart then went on to stop it without
asking for consent, and a prompt sent during that wait could be lost without a word. Now such a Restart is refused and
asks again for consent to stop the working agent, the session keeps running with its viewers attached, and the prompt
goes through. (For curation: when such a Restart was refused for another reason during that wait, the viewers were told
the session had restarted and had to attach again; they now stay attached.)

The same plan's PR 07 amends this entry too (context for curation, probably too small to list): right after you restart
an Antigravity (ACP) session that has shell tabs open, the app no longer forgets those tabs until its next refresh of
the session list. In that moment the tabs disappeared from the session's tab strip, and a Delete then either did not ask
first with Skip session confirmations on (a single Delete of a session with an open tab asks even then) or asked without
naming the running shells, and ended them. The Restart's answer now carries the session's open tabs, the restarted
agent's status, the session's recent activity and notifications, and whether the new agent's background process is still
there, as the session list does. If the Restart succeeds but Farhelm cannot then read the session's checkout details,
the error now says the Restart succeeded and that restarting again would stop the agent it started, as for a terminal
agent.

The plan `clear-and-restart` amends the PR 06 paragraph of `agent-run-cleanup` above: a prompt sent while `/clear` is
still opening the new conversation waits for it, and since the session reads idle meanwhile, Restart asked no consent and
then dropped that prompt without a notice when it stopped the old agent. Now Restart and Restart with refuse while such
a prompt waits, even with consent to stop the agent, and the session keeps running with its viewers attached; try again
once the prompt has gone through, or stop the agent to give it up.

The same plan also keeps a warning that could vanish (context for curation, probably too small to list): if the
connection to the agent's host dropped while `/clear` was opening the new conversation, a prompt sent during that opening
could be lost, and Farhelm's warning that it may not have been delivered disappeared when the new conversation started, so
nothing said the prompt was gone. The new conversation now shows that warning, one per lost prompt or message. Farhelm
still does not send the prompt again on its own; send it again if the agent did not act on it.

The plan `experimental-agent-labels` amends the launcher marking above (context for curation, probably too small to
list on its own): in a narrow launcher window, a search result for an experimental template or model with a long name
used to cut off its end to make room for the Experimental badge, so two long names that differ only at the end could
look identical, and a long model id could lose its "(Antigravity (ACP), past launch)" note. Such a result now keeps
its whole name on screen and the badge moves below it when the line is full.

The plan `launcher-and-template-fixes` drops a stray line (context for curation, probably too small to list): Guarded
help for Antigravity (ACP), in the launcher and on a session's permission shield, ended its explanation with an empty
"Flags:" line, because Farhelm sets its Guarded mode over the protocol rather than with flags. That line is gone.

The plan `direct-agent-runtime-stability` fixes a session list that could break (context for curation): an Antigravity
(ACP) agent that refused to start with a very long error message made the supervisor refuse to list any session on
that host. Farhelm now shortens such a message, as it already did for the agent's other errors, and a session saved that
way by an earlier build shows the shortened message once the supervisor is updated.

The plan `direct-agent-runtime-stability` fixes a session stuck waiting on a question (context for curation): when the
user interrupted a turn just as the agent asked a permission question, or the agent finished a turn without waiting for
its answer, the question stayed open for good, the session read as Waiting, and prompts were held behind it. A question
still open when its turn ends, or asked after the user interrupted the turn, is now withdrawn, and a prompt sent while
the agent's question waits, even between turns, now waits for the answer before it goes to the agent.

The plan `direct-agent-runtime-stability` fixes a session that looked ready too early after the supervisor restarted or
reconnected (context for curation): Farhelm showed an Antigravity (ACP) session as connected before it had read what
the agent wrote while the supervisor was away. Until it caught up, the session could read Idle while the agent waited on
a permission question, a viewer could see a stale transcript, a prompt or `/clear` could go through that should have
waited (a `/clear` then cancelled the waiting question), and an agent that had already exited could be sent its startup
handshake, leaving a warning that a message was not delivered. The session now reads as connecting until it has caught
up.

The plan `direct-agent-runtime-stability` fixes a session that could fail to start (context for curation): when an
Antigravity (ACP) session's launch printed a lot (a large managed checkout being prepared, say) and Farhelm lost some of
that output before it had begun talking to the agent, as when the supervisor restarted early in the launch, the session
failed for good with "the agent's output was lost while its session was starting". The session now notes that output
was lost and starts normally. Output lost once Farhelm has begun talking to the agent still fails the start; that case
is not fixed.

The plan `direct-agent-runtime-stability` fixes how an Antigravity (ACP) session shows a lost connection (context for
curation): while the supervisor could not reach the session's agent host, the session list kept showing the agent's
last state (Idle, say) instead of Unknown, and was not updated when the connection dropped or came back until its
periodic refresh. When the host turned out to be unusable for good (a newer Farhelm had taken it over), open session
views stayed attached to a transcript that no longer moved, and opening the session again showed that stale transcript
instead of saying why it could not be shown. The session now reads Unknown while its host cannot be reached, its views
close when the host becomes unusable, and opening it says the host is unavailable.

The plan `direct-agent-runtime-stability` fixes open Antigravity (ACP) session views that froze when the session's
agent host went away (context for curation): the view stayed open on a transcript that no longer moved, and anything
typed into it was answered with "try again shortly" for good. The view now closes, and opening the session again says
the agent's host is gone, with the way out. A Restart after that starts without the earlier transcript.

The plan `direct-agent-runtime-stability` fixes Antigravity (ACP) session views that an agent advertising very long
settings lists could cut off (context for curation): each time such an agent reported its models, modes or plan, every
open view of the session was disconnected, and after a `/clear` those reports could push the note about discarded
queued prompts out of the view. Very long lists are now shortened in what the view is sent, keeping the current mode
and current choices ahead of the alternatives, and the `/clear` notes stay.

The plan `direct-agent-runtime-stability` fixes Antigravity (ACP) sessions that could stay Starting for good (context
for curation): when the agent stopped reading its input while its session was opening but kept running, the session
never left Starting and held typed prompts it could never send. Five seconds later it now shows Error, saying the agent
stopped reading its input, and the held prompts are reported as not delivered. Unverified whether a real Antigravity
build ever does this.

The plan `direct-agent-runtime-stability` fixes Antigravity (ACP) launch settings and malformed agent answers (context
for curation): a session launched with both a model and an effort now applies the effort after the model change, so it
lands on the efforts the chosen model offers; an agent answer that sends `null` for an optional field is no longer
misread; and a session whose agent opens it without a usable conversation ID now shows an error instead of sending
prompts nowhere. Whether a real Antigravity build ever sends such answers is unverified.

The plan `direct-agent-runtime-stability` fixes three Antigravity (ACP) edge cases (context for curation): a failed
start whose agent keeps running and closes its output no longer has its error, which says what to do next, replaced
five seconds later by a generic one; output from a process the agent left behind after it exited no longer makes the ended session look active
or reopens its prompt editor for a viewer that attaches later; and an agent that lists a mode more than once no longer
risks a session state too large to show.
