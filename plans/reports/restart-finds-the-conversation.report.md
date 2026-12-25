### What this was about

Restart is meant to bring back the conversation a session was in. In several cases it didn't:

- Claude started a new conversation, without a word, whenever Farhelm didn't find the conversation's saved file. The
  file can be out of sight although the conversation still exists: Claude's `/cd` moves it, and a wrapper can give
  Claude another home folder.
- When a process or a conversation file couldn't be read at the moment an agent reported its conversation, Farhelm
  dropped the report. Restart then went back to an earlier conversation or disappeared.
- A Codex conversation that starts with a very large record (over 64 KB) was never recorded, so Restart couldn't bring
  it back. This was found by reading the code; nobody has reported one.
- Restart refused Grok on hosts whose login shell starts slowly or prints a lot, and suggested an upgrade that wouldn't
  have helped.
- A wrapper longer than about 60 words, or a Pi or OMP session file with a path over 128 characters, was refused with a
  misleading message.

On 2026-12-24 you decided that Restart resumes a conversation it once saw, that it names the dropped conversation when
it has to start fresh, and that a read that fails once is tried again. While this was planned you added that Restart
still tries to bring back a Claude conversation whose file is gone, if Claude had finished a turn in it. For long
wrappers you asked that the editor refuse them with the reason or that the limit go away; the wrapper's words no longer
count toward it. For session files you asked for the smallest correction that makes the message true. The plan raised
the limit to 4096 characters as well as correcting the message, because the triage outcome put the larger limit first.

### Things you should know

- **Claude, after a finished turn.** Restart now resumes the conversation by its ID and no longer looks for the file. If
  Claude can't find it, the session ends with Claude's own error, "No conversation found with session ID", and Restart
  does the same until you pick Replace, which starts a new conversation.
- **This was tried with a real Claude** (2.1.358) before it was built. A conversation moved with `/cd` was found by its
  ID from the original folder. For an unknown ID Claude printed that error and exited, without reporting another
  conversation to Farhelm. The finished version was not run against a real Claude; the reason is under Checks.
- **Claude, before a finished turn.** Restart still starts fresh when the file is missing, and the session's bell now
  names the old conversation and says how to try to reopen it. It doesn't try the ID there, because Claude refuses to
  resume a conversation it never saved, and Restart would then fail in every session nobody had used yet. The plan
  settled this. It also applies when the first turn was interrupted, and when a session went back to an earlier
  conversation and hasn't finished a turn there since.
- **Claude sessions already running at the update** are treated as if no turn had finished, until their next finished
  turn. Claude sessions started by a Farhelm that didn't follow finished turns yet have to be restarted once first. If
  the file is missing at that Restart, it still starts fresh, with the notification.
- **When the bell can stay silent.** If the supervisor crashes between dropping the conversation and saving the
  notification, or can't write its database then, only its log names the conversation. The plan accepted this, because
  making the two a single step was not worth it.
- **A turn that ends during a Restart.** The first turn of a conversation can finish while Restart is stopping the
  agent. Farhelm takes that into account. In a short moment right after, while it reads the terminal's history, it
  doesn't: Restart is then refused with the agent already stopped, and a second Restart works. That moment was left,
  because closing it means comparing conversations inside the database step that guards every Restart, which is out of
  proportion to how rarely it can happen.
- **Failed reads** are tried again for up to a minute, for Claude, Codex, Grok, Muse, Antigravity's terminal agent and
  custom agents. If the read still fails then, the new conversation is usually not recorded, and Restart goes back to an
  earlier one or isn't offered, as before. Grok differs when its conversation files are what can't be read: the new
  conversation is recorded at once, but Restart isn't offered for it until a check succeeds, and it never goes back to
  the earlier one. The files of Pi, OMP and Antigravity are checked as before. The plan left them out: for Pi and OMP, a
  related finding had been discarded in triage, and for Antigravity the existing rule already leaves an unreadable file
  to a later finished turn.
- **Codex's first record** may now be up to 1 MB. A conversation with a larger one is still not recorded, so Restart
  can't bring it back.
- **Grok keeps Restart** when the only problem was that its files couldn't be read and the conversation had been checked
  before. Restart checks the files again anyway.
- **Slow shells.** Shell startup gets 10 seconds, then `grok --version` gets 5. A slower shell is still refused, with
  the reason, and nothing is stopped. The limit isn't higher because the app stops waiting for a Restart after 20
  seconds, and the reason would then be lost.
- **Wrappers and session files.** A wrapper may now really have up to 256 words, the most its editor accepts. The rest
  of the command keeps its own limit of 64 words. Session file paths may have 4096 characters and conversation IDs still
  128. Both still refuse characters outside ASCII, now with the reason, so a Pi or OMP session file under a folder with
  an accented name can't be opened this way. The plan kept that limit without giving a reason; allowing such paths would
  be separate work.
- **Other work that landed meanwhile** also touches Restart: a failed Restart now cleans up more processes, and a
  session can continue on a newer run after its database was restored from a backup. Neither changes when this work
  keeps or drops a conversation. Where both had edited the same rule or list, both edits are kept.

### Open questions and possible follow-ups

Nothing here needs a decision before you approve.

- **One notification may push out another.** A session keeps its 10 newest notifications. The new one is saved before
  the new run starts, so that a crash can't lose it, and is taken back if the old conversation is restored. In a session
  that already has 10, the oldest is then gone for nothing. Avoiding that needs a change to how notifications are
  stored, which is out of proportion to the case.
- **A very long value from an agent.** When an agent asks for a launch with `--conversation`, the first check doesn't
  know which agent it is for. So it names 4096 as the limit for a longer value even if that agent's limit is 128. The
  plan accepted this first check; correct wording there would need the agent's kind at that point.
- **User docs.** The pages on Claude, on stopping and restarting, and on the session list still describe the old
  behavior or don't mention the new notification. Code changes may not edit those pages, so a note for the next docs
  refresh covers them.
- **A queued review finding quotes old text.** A finding about limits on template names quotes a sentence this work
  rewrote (`trailing-r-mt5qx-dropped-template-name-bounds.md`, #6221). It still stands, so it was left for its own
  triage.

### The PRs

- #6185: failed reads are tried again, and Codex conversations with a large first record are recorded.
- #6188: Grok keeps Restart for a checked conversation when a read fails.
- #6202: Grok's version check allows for slow and noisy shells.
- #6204: a notification when Restart starts a new Claude conversation.
- #6220: wrappers of up to 256 words, which no longer count toward the 64-word limit on the rest of the command.
- #6221: session files by a path of up to 4096 characters, and refusals that name the rule.
- #6231: Restart resumes a Claude conversation by its ID after a finished turn.

### Checks

Before delivery the work was moved onto the main of 2026-12-25 and the wording fixes were added. Run on Linux after
that, on the delivered code:

- The whole supervisor and protocol unit suites, together with the command line tool's tests of Restart, hooks,
  conversations and wrappers (`cargo nextest run -p farhelm-supervisor -p farhelm-proto -p farhelm`, limited to those):
  3064 passed, none failed. The 857 not run are the command line tool's other tests and helpers that only run by hand.
  Run `4426a4fb-9297-42e0-b8cc-69cf5904392c`.
- Conversation IDs, session files and wrappers in the app and the helm
  (`cargo nextest run -p farhelm-helm -p farhelm-gui --lib`, limited to those): 212 passed; run
  `e46b1df2-5325-4a24-87f5-8161184330af`.
- Clippy for the supervisor, the helm, the app, the command line tool and the messages between them, the spec tree
  check, the changelog format check, the test sleep check and formatting: clean.
- Two tests were proved to catch what they are for, by taking the fix out: the turn that ends during a Restart, and the
  limit on Grok's version output. Both failed, as they should; run `94b5c61e-c54d-415a-87b5-2aa479bf313e`.

Skipped, with the reason:

- The tests against real agents: they cost vendor turns and need their own request. One of them was adapted to the new
  behavior and compiles; it was not run.
- The whole helm and app suites: only their checks of conversation IDs and command length changed, which the runs above
  cover.
- Installer, provisioning and Mac runs: nothing there changed.

### Reviews

- **Code review** (Opus, high effort), once per PR. All findings are settled. The two that mattered most: a supervisor
  stopping normally could lose the new notification, and Restart could stop Claude and then refuse because its first
  turn had just finished. The second is fixed except for the short moment described above.
- **Spec-compliance review**: every PR was reviewed, then corrected in wording and references, with a second look where
  that brought new rules into play. The review of the whole stack found two stale comments and one missing entry in a
  module's list of what it depends on. Those were fixed and a delta review of the fixes was clean. After the move onto
  the newer main and the wording fixes, a delta review of what had changed was clean too. It covered this work's own
  changes and the rules they touch, not all of what main had gained; the landing looks at that. The work also changed
  four rules that the plan didn't list, because the behavior it asked for made them untrue: two on Restart, for the turn
  that ends during it (R-8G7M0, R-31KTP), and two on notifications, for one that is taken back (R-2Q321, R-X3CFR). None
  of them needed your approval. One rule on Claude's saved file (R-F3C0Y) is worded shorter than in the plan, with the
  same meaning, to stay within the size limit.
- **User-facing text review**: done, on Gemini Neon as the rules require. The tool was signed out on the machine this
  work ran on, so the plan blocked and the landing monitor ran the review on its own machine, over the whole stack. All
  six findings were taken as written: both versions of the bell's text, the Grok timeout, the refusal of a reserved
  prefix, and the two parts of the refusal of a command that is too long. Every step the bell's text advises was first
  checked in the app's code: the menu entries, the ID field under More options, the Agent tab, and that Replace with
  keeps the folder. The review was not run again, because nothing beyond its findings changed.
