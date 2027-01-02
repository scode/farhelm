# Set up Claude (Farhelm) from the app, with its own Node.js and Agent SDK

Claude (Farhelm) is the experimental Claude Code session type that shows the conversation in Farhelm's own pane. It runs
a small helper program on the session host. The helper needs Node.js and Anthropic's Claude Agent SDK, and today the
user installs both by hand on every host from a terminal. This plan replaces that with one **Set up** click per host.
Farhelm downloads its own copies, keeps them current and uses no others.

## Before anything else: the checkout

Run this goal inside a checkout of the GitHub repository `scode/farhelm`. The checkout is the nearest Git worktree or jj
workspace containing the session's working directory. First confirm that one of its remotes points at `scode/farhelm`
(SSH and HTTPS URLs both count). If not, stop before the resume protocol, write nothing (no log either) and say that the
goal must start from a checkout of the project. Don't try an enclosing checkout. Every project path below is relative to
that checkout's root.

## Goal

A user who picks Claude (Farhelm) on a host that isn't set up clicks **Set up**, watches the download finish and presses
Launch. They never open a terminal for Node.js or the SDK, on this host or after later Farhelm updates.

Acceptance criteria:

1. On a supported host with Claude Code installed and signed in but no Node.js, npm or SDK, a user can go from choosing
   Claude (Farhelm) in the launcher to a running session without a terminal. This holds for the local machine and for an
   SSH host.
2. Nothing is downloaded before the user clicks Set up for that host. No agent, template, import or automatic action can
   make that first click, and a click applies only to the machine the card was showing.
3. A new or restarted session runs exactly the Node.js and SDK versions built into the running Farhelm release, from
   Farhelm's own folder. It never falls back to another copy, and refuses with a clear reason when its own copy isn't
   ready.
4. Farhelm's Node.js ignores the user's Node settings. Claude Code and every command it runs see the user's own `PATH`,
   Node.js and Node settings exactly as they do now, and can't see Farhelm's.
5. After a Farhelm update that pins newer versions, or when Farhelm's copy is missing or damaged, a host that was set up
   downloads what it needs without asking. Sessions already running keep the helper, Node.js, SDK and Claude Code they
   started with. Only Restart or Replace moves a session to the current versions, and Restart checks they're ready
   before it stops anything.
6. Versions nobody uses are deleted.
7. The launcher and the setup card in a session match "What the user sees" below, in all their states.
8. The release process has a step and a tool for choosing the next pinned versions and testing that exact pair against
   the oldest supported, stable and latest Claude Code.

## What the user sees

The maintainer agreed to this design and its wording on a mock drawn with the app's own components. It is part of the
definition of done. A small copy fix from the user-facing text review is fine. A different layout, an extra step or a
missing state is not. Compare every rendered state with this section before finishing.

The card sits in the launcher where the "Set up Claude on the session host" toggle and its install steps are now, below
the agent choices. It replaces the toggle, the nvm and npm steps and the retry sentence. It appears only when Claude
(Farhelm) is chosen on a local or SSH host that supports it. From top to bottom the agent section reads: the agent
choices, the Experimental note, the sentence about folder trust (both as today), the card, then the line about Claude
Code.

The card spans the section's full width, with a one-pixel border, rounded corners and everything left-aligned in one
column: a semibold title, the progress bar if there is one, the text in the small dimmed size, then the button. In the
first three states it has the accent border (`accent_edge`) on the `bg_1` background. Failed uses the warning border and
its dim background (`warn_border`, `warn_bg_dim`). The progress bar is a thin full-width line, filled in the accent
color. Set up and Try again are Neutral-tier buttons, never the filled primary one, which stays Launch's alone. The line
about Claude Code sits below the card, outside its border, in the same small dimmed text, with Installation guide as a
Neutral-tier button beside it that wraps below on a narrow window. ‹host› is the host's display name, or "this machine"
for the local one.

- **Not set up.** Title: "Set up Claude (Farhelm) on ‹host›". Body: "Farhelm will download Node.js from nodejs.org and
  Anthropic's Claude Agent SDK from npm, about 60 MB, into its own folder on ‹host›. Only Farhelm uses them. Your own
  Node.js and Claude settings stay as they are. When a Farhelm update needs newer versions, it downloads them
  automatically." Button: **Set up**. The size is what's left to download on that host, in the app's usual decimal
  units.
- **Setting up.** Title: "Setting up Claude (Farhelm) on ‹host›…". A progress bar. Text: "Downloading Node.js, 22.4 of
  58.5 MB. You can close this. The download continues." Then the same for the Claude Agent SDK, then "Checking the
  download…". No Cancel.
- **Updating.** The same card with title "Updating Claude (Farhelm) on ‹host›…" and the extra line "This Farhelm version
  needs it. Sessions already running aren't affected."
- **Failed.** Title: "Couldn't set up Claude (Farhelm) on ‹host›" (or "Couldn't update …"). The reason and what to do
  about it, in one or two sentences. Button: **Try again**.
- **Ready.** No card. When setup finishes while the launcher is open, show "Claude (Farhelm) is ready on ‹host›." in its
  place until the launcher closes or the choice changes. In Restart with… on a draft nobody changed, add "Close this and
  choose Restart.", because that form can't be sent unchanged (R-RXD4A).

A click holds the launcher until its answer arrives, at most the host reply bound. The button is busy, the form can't
change, and Cancel, Close and Escape wait, as during a conversation-tracking save (R-5BEXS), so a refusal is always
seen. As there, Set up and Try again are unavailable, with the reason, while Save as template is open or a picked
template waits for the model list (R-4VP47), and the red YOLO banner's Undo doesn't run out during the click. If the
click itself is refused (the host disconnected, say, or the entry now points at another machine), show that inside the
card, where a failure's reason goes, with the host's name and what to do, and keep the card's button. While the status
is unknown, show it alone in the card's place. It stays until the next click, a change of host or agent, or the launcher
closing. If the answer was lost or came too late, say that the launcher will show whether setup started, not that it
failed. The status the helm pushes replaces that message as soon as it covers that click. The app sends no read of its
own (R-B403W).

Below the card in every state but Ready: "You also need Claude Code ‹minimum› or later on ‹host›, signed in." with an
**Installation guide** link to the same page as today. Nothing else about signing in. When a launch is refused because
Claude Code is missing or too old, show this line and link again beside the refusal, since the card is gone by then. If
the host's status is unknown, leave the version out of the line. The refusal's own text names it.

Whenever an update takes away Set up, Try again or the Installation guide link (the download starts, setup finishes, the
host disconnects), name a safe control for keyboard focus, as the recipe build row does, also while another dialog
covers the launcher. That is More options, or Cancel in Restart with…. Focus must never land on Launch or on a field
where Enter launches, and a card that appears never takes focus. Set up and Try again act only on a press that began
after they were shown. Draw the host's name and everything the host reports as host text (R-07RYQ, R-7KPFS).

Launch is disabled while the card shows, with the reason where the launcher already puts the reason for a disabled
Launch ("Set up Claude (Farhelm) on ‹host› first." or "Claude (Farhelm) is still downloading on ‹host›."). The draft
stays. Launch never starts by itself when setup finishes. The same card appears in Clone, Replace with and Restart
with…. A quick launch on such a host opens New with the card and the usual "Not launched." alert. Check setup before the
account consent, in a quick launch as in New, so the alert names Set up and not a Launch button that is disabled. The
consent question comes on the Launch press after setup. In Restart with… the card's reason comes before "Change a
setting before restarting".

**In a session.** A plain Restart or Replace, alone or in a bulk action, that is refused because the host isn't ready
shows the same card in the open session, in the place of its refusal line: below the header, or on the recovery card
while that stands in for the header's lines. Nothing was stopped, so the old agent carries on. The progress is live. It
has the same states, look and buttons, with these differences:

- **Not set up.** The body begins: "Nothing was stopped. To restart this session, Farhelm will download …", then goes on
  as above.
- **Setting up and Updating.** After the progress: "Nothing was stopped. You can restart this session when the download
  finishes." Updating also says "This Farhelm version needs it." There is no "You can close this".
- **Failed.** The reason and what to do, and **Try again**.
- **Ready.** The card stays, with the title "Claude (Farhelm) is ready on ‹host›." and a Neutral-tier **Restart**
  button. It is the ordinary Restart, with its ordinary questions. Nothing restarts by itself.
- After a refused Replace, "restart" reads "replace" and the last button is **Replace**.
- No line about Claude Code. A refusal for it is a different one and keeps its own text.

Two refusals show no card in the session. A refused Restart with… or Replace with… keeps its ordinary line there,
because the card's button would send a different request and drop the edits. The launcher shows its own card and keeps
them. A refusal that arrives after the host reply bound goes to Notifications, like any other late failure (R-W9SPS).

The card is that session's outcome line (R-FYHV7). It has the line's Dismiss button in every state, and stays when the
user switches sessions until they dismiss it, start another operation on the session, or the window resets. Dismissing
it doesn't stop the download. The session's row in the sidebar keeps one line, without progress. Each session of a bulk
Restart or Replace that was refused gets its own. Below its text the card keeps what the line would add: a skipped bulk
action, and that the host now starts YOLO sessions without asking (R-WCVME, R-Y0FQK). While the host's status is
unknown, show the refusal's text, then a refused click's if there is one, and no button but Dismiss.

Set up and Try again there are busy until the answer arrives. The click changes nothing about the session, so nothing
else has to wait. All these buttons for one host are one control (R-KJ5VF): while a click is out they are busy on every
card for that host, in sessions and in the launcher. Only a click made in the launcher holds the launcher. A refused or
lost click shows on the card that was clicked, as in the launcher, where a lost one says that this card will show
whether setup started. When a focused button goes away, focus goes home as for any other control on the page (R-S0XCJ,
R-KE5VJ, R-C6Q1P), so never to Restart, Replace or Dismiss. Each button acts only on a press that began after it was
shown.

The download is long-running (about 60 MB, minutes on a slow line), so it isn't modal. What may overlap with it is
closing the launcher, editing the draft and every other action in the app. A second Set up or Try again click joins the
running download.

## Requirements and where they come from

**The maintainer's request**, in their words:

- "The next step is to make it so that you don't have to manually install the SDK and all of that jazz."
- "Now we need to make sure that that version of the SDK and Node is 100% isolated from the user. Farhelm will use
  precisely that version, no other version, and nobody else is going to use that version unless somebody intentionally
  adds a private Farhelm directory to their path environment variable or similar."
- "I'd love to have a specific version that we pin for every Farhelm release so that we know precisely which version is
  getting used. At the same time, obviously, these agents are longer running, so it's not like we can actually force an
  upgrade whenever Farhelm upgrades."
- "Agree with pinning whatever stable channel supports, and nothing newer."
- "Once you have opted into setup, we will automatically do updates and re-downloads."
- "We're not trying to run authentication for the user."

**Decisions already made with the maintainer.** Don't reverse these silently.

1. Farhelm downloads Node.js and the SDK itself, from nodejs.org and npm, after the user clicks Set up on that host. It
   ships neither, so it redistributes neither.
2. The user installs Claude Code and signs in themselves. Farhelm still runs the user's own unmodified Claude Code.
3. Copies the user installed by hand for the old instructions are left alone and no longer used.
4. A host with no internet access can't be set up for now.
5. Each Farhelm release pins one Node.js version and one SDK version. The SDK is the one matching the Claude Code
   version on Anthropic's stable channel (SDK `0.3.N` goes with Claude Code `2.1.N`), never newer.
6. Running sessions keep what they started with. Nothing restarts a session by itself. For a feature an older session
   lacks, show the action with "Restart this session to use this."
7. New versions download beside the old ones. An old version is deleted once no session uses it.
8. Before the pins change, test with the oldest Claude Code Farhelm supports, the stable version and the latest.
9. A session whose Restart or Replace was refused because the host isn't ready shows the setup card itself, with live
   progress and its own Set up button. When the download is done it offers a Restart button. It never restarts by
   itself.
10. Each session records the Node.js and SDK versions it runs, so a later release can say "Restart recommended" when one
    has a serious bug. The notice itself is built by the first release that needs it, not here.

**Binding repository rules** are in `## Spec compliance`.

**Planner's choices**, each replaceable if the executor finds a simpler way that keeps everything above:

- The session host downloads for itself. The alternative is for the helm to download and push over SSH, as it does for
  Farhelm's own host program. That would work on a host without internet, but it needs a second path for the local
  machine, doubles the transfer over a home uplink, and lets the helm's pins and the host's disagree. Claude needs
  internet on the host anyway.
- The supervisor downloads in its own process, not in a child. Its state-directory lock then already guarantees a single
  writer, including across a crash and a restart, and the running supervisor's own pins are the ones used even while an
  update is replacing the program file. A child would need a progress protocol, a way to die with its parent and a
  version check.
- `.tar.gz` rather than the smaller `.tar.xz`, because Farhelm already links gzip and tar code and no xz code.

## Implementation outline

Build on what exists:

| Need                                                    | Existing mechanism to use                                                                                                                     |
| ------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------- |
| Verified download                                       | The client settings and the capped, hash-while-writing loop in `crates/farhelm-helm/src/provisioning/` (`payloads.rs`, `release_payloads.rs`) |
| Reading the login shell's network settings              | `check_grok_restart_version` in `crates/farhelm-supervisor/src/launch.rs`: `GroupChild::spawn_silent` with `finish_after_marker`              |
| Private files and folders                               | `farhelm-common`'s private directory and durable publication helpers                                                                          |
| Helper program publication                              | `materialize_asset` in `crates/farhelm-supervisor/src/pi_extension.rs`                                                                        |
| Launch preparation                                      | `prepare_claude` in `crates/farhelm-supervisor/src/service/core/direct_agents.rs`, shared by create and Restart                               |
| A Farhelm step inside a chat agent's launch             | `farhelm internal agent-stdio` and `launch::protocol_stdio_command`                                                                           |
| A request only the app's own helm may send              | `SyncCredentialFile` in `crates/farhelm-supervisor/src/service/credential_files.rs`                                                           |
| Binding a click to one machine                          | `incarnation_holds` in `crates/farhelm-helm/src/precondition.rs`                                                                              |
| Host status shown in the app                            | The Podman check's field on `HostView`                                                                                                        |
| One host button drawn in several places                 | `crates/gui/farhelm-gui/src/settings/containers/lingering.rs`: one operation key per host, one module that draws every surface                |
| Keyboard focus when a control of the card disappears    | `crates/gui/farhelm-gui/src/launcher/view/recipe_build.rs`                                                                                    |
| A session's outcome line that stays through host pushes | `Tone::RecoverSuspend` in `crates/gui/farhelm-gui/src/operations.rs`, drawn by `session_list/outcome.rs`                                      |
| Progress bar and "X of Y"                               | `crates/gui/farhelm-gui/src/layers/downloads.rs` and `components/size.rs`                                                                     |

Build the card as one component that takes the surface it is drawn on. PR 05 adds the session's. The click has its own
operation key per host. Under the host's key it would block Update, and under the session's it would clear the card it
came from. Only the plain senders turn a refusal into the card: `start_request` in `session_list/restart.rs` and
`settle_sent` in `session_list/replace.rs`, which bulk actions use too. `Operations::settle` can't do it, since Restart
with… and Replace with… share the source session's key and kind of work. Nor can the request's body: a plain Replace
answered Guarded sends `with` too.

Keep one failure on the session's key, with its ordinary tone and prefix and a field saying that it offers setup. Store
no status or progress in it, so Dismiss doesn't change under a press. Include it in `follows_pushes`, so a queued bulk
action that is then skipped adds to the line instead of removing it. Both places that draw the card watch the host's
view. The operation key only says that a click is out. The launcher keeps its own click's refusal, and a session keeps
one in its outcome line. An answer that arrives after that line was dismissed or replaced is dropped, also when the new
line has the same words. A click sends the `incarnation` that was drawn when the press began, so a press across a
reconnect does nothing.

**Restart** and **Replace** on the ready card go through the surface that drew it, with its availability check (R-08Z5Q)
and its own questions: `act_from_header` below the header, `restart_from_card` and `replace_from_card` on the recovery
card, whose Restart never permits stopping work. They start that one session's action afresh and never repeat a bulk
request or an earlier answer.

Whether an agent needs this setup is one exhaustive question on the harness, like `requires_claude_consent`. Shared code
never compares with Claude directly (R-48XTJ).

### What gets downloaded and where it goes

One pins file, JSON, owned by `crates/farhelm-supervisor/src/direct_agent`, compiled into the supervisor and readable by
the Python tooling. It holds, for Node.js on each supported platform and for the SDK, the version, archive URL, archive
size and SHA-256, and the size and SHA-256 of each extracted file. It also holds the minimum Claude Code version. These
values were right when the plan was written. Look them up again with the pin script below:

- Node.js 24.24.0. linux-x64 `.tar.gz`: 58,536,341 bytes, SHA-256
  `dde10a3a9dc4b3a942ecd0aef322dd9ed3ad869eebe7988cfba8101efd6ea937`. darwin-arm64 `.tar.gz`: 53,188,409 bytes, SHA-256
  `a729e07b7a04780eaf657544ab0a6d6c25a64a06f835cbc4caf50d9fe4126e14`.
- `@anthropic-ai/claude-agent-sdk` 0.3.352, for Claude Code 2.1.352, which was both Anthropic's stable channel and npm's
  `stable` tag. 1,621,902 bytes, SHA-256 `0f2bb5cbd896f27b81e5487d437542e7e6a8e65f4f8c0e119092fc0a9bd96ffb`. npm
  publishes only a SHA-512, so the pin script checks that and records the SHA-256 of the same bytes. `sdk.mjs` is the
  package's public entry and imports only Node's own modules, so no dependency install is needed. The pin script checks
  both facts.
- Minimum Claude Code 2.1.352.

NOTE: Node.js 24, not 26. Both are long-term support lines, and 24 is supported until April 2028. Node.js 26's Linux
build needs `libatomic.so.1`, which bare Ubuntu 24.04 doesn't have. Checked in the proof's own image: 26.15.1 fails to
start and 24.24.0 runs. Moving to 26 would mean some hosts need a package installed from a terminal.

On the host, under `<state_dir>/integrations/claude/`:

- `node-<version>/` with `bin/node` and Node's `LICENSE`. Nothing else from the archive.
- `sdk-<version>/` with `package.json`, `sdk.mjs` and `LICENSE.md`.
- One fixed staging folder. The next attempt clears it (R-CH45P).
- A small file recording that the user clicked Set up here, written durably before the first download starts, and later
  that a setup has finished here once. Only after that does the app say "Updating" and "Couldn't update", so a first
  setup that stopped halfway still reads as setup. Deleting Farhelm's state makes the host ask again. The helper
  programs already in this folder don't count as a click. An older Farhelm ignores the file. A record this build can't
  read counts as not set up, and the next click replaces it. Without a readable record the host isn't ready either, even
  if both versions are there.

Folders are 0700. Don't take modes or owners from the archives. Each version folder is built in staging, synced and
renamed into place. A version is installed when its folder and required files are real folders and regular files, not
links, readable, with the pinned sizes, and `bin/node` is executable. Anything else counts as missing and is downloaded
again. Repair a folder that exists file by file: stage and check the whole version first, then rename each staged file
over the one in place. The bytes are those of the same version, so a running session never finds a file missing, and a
failure at any point leaves every file there (R-KGEXY). If something other than a file or folder is in the way, report
that the folder can't be written and remove nothing.

Starting below the state directory, which may itself be a link (R-4RH4T), check every folder on the way (`integrations`,
`claude`, the staging folder, the version folder and `bin`) before creating, changing the mode of, running, clearing or
deleting anything in it. Refuse a link or anything that isn't a folder. `ensure_private_dir` follows links, so use the
check in provisioning's `ensure_private_extracted_dir`, one level at a time, and share it if that stays small. Cleanup
uses the same check.

A damaged file can keep its size, and the helper can't tell a broken copy from a wrapper that hides it. So when the
helper gives no answer, or says that the SDK can't be read or loaded or has another version, compare the installed files
with the pinned SHA-256 before refusing. Do this outside the wrapper and the readiness deadline, off the runtime's own
threads, and for at most five seconds. A mismatch means the version is damaged. It counts as missing until it has been
replaced, so the host isn't ready and the ordinary repair runs. If everything matches, or the check doesn't finish, the
cause is the wrapper or the host: leave the host ready and refuse the launch with the reason. The ordinary installed
check is a few `stat` calls and runs at every launch. Hash only after such a failure. Node.js and the SDK are separate
so an SDK change alone doesn't download Node.js again. Nothing adds either to `PATH`.

Before the rename, run the staged `bin/node --version` with a deadline and no Node variables, and require the pinned
version.

### The download

Move two parts of the release downloader into `farhelm-common` (the GUI links that crate too but never calls them,
R-APDH7): the client settings, and the function that streams a response to a file under a byte cap while hashing it, now
also reporting progress. Provisioning keeps using both and keeps its own URLs, retry, signature checks, caches, redirect
policy and messages unchanged, and its own tests of them stay where the specs cite them (R-Q86B5). R-8F135 and R-MVW53
hold.

The supervisor fetches the two pinned HTTPS addresses directly. Both answered without a redirect at planning, so refuse
redirects. Keep the connect and stalled-read limits and add no overall limit. Check size and digest before extracting.
Then extract the wanted members by exact full path. Skip every other entry. Refuse the archive if a wanted member is
missing, appears twice or isn't a regular file. Don't generalize the release extractor for this. It finds one file by
base name, and Node's archive has a folder called `node` that it would refuse.

A supervisor started by systemd or launchd doesn't see proxy settings a login file exports, though Claude Code itself
does. Before each attempt, read just `HTTPS_PROXY`, `ALL_PROXY` and `NO_PROXY` (either case), `SSL_CERT_FILE` and
`NODE_EXTRA_CA_CERTS` from the login shell, in the home folder, with a ten-second limit. Use them for this download only
and never log or show them, since a proxy address can hold a password. If the shell fails or takes too long, carry on
with the supervisor's own settings. If it answers, use its answer alone, unset variables included, with the client's own
proxy discovery turned off. Ignore a value that can't be used (a proxy scheme the client doesn't support, an unreadable
or empty certificate file), log only the variable's name, and continue. Read both certificate files as bundles.
`SSL_CERT_FILE` takes the place of the system's certificates, as it does for other programs, so it also works on a host
that has none. `NODE_EXTRA_CA_CERTS` adds to them. A startup file that waits for input, prints a banner or leaves a job
running must not block setup or spoil the answer. The Grok check in the table already handles all three.

The supervisor runs one attempt at a time and keeps it marked as running until any blocking extraction has finished,
shutdown included. Cancel the attempt when an orderly stop begins, alongside the other stop work. The cancellation has
to interrupt a network wait, the shell, the version check and the unpacking of one large file (copy it in small pieces
that check for it), not only take effect between downloads, because a stalled read can last a minute and the next
supervisor waits 20 seconds for the state directory (R-JDFW5, R-WV8T7). Extraction stays off the runtime's own threads
(R-T7TZV). An attempt starts when:

- the user clicks Set up or Try again;
- on a host that was set up, a pinned version is missing when the supervisor starts (once it holds the state directory),
  or when the status is read and no attempt has failed in the last ten minutes;
- on a host that was set up, a create, Restart or Replace that reached the supervisor needs a missing version. This one
  starts an attempt even after an earlier one failed.

There is no retry timer, no cancel, no new lock and no startup sweep. Never wait for a download inside the launch's
eight-second readiness check or while holding a lifecycle or working-copy lock. The launch queues the attempt and
refuses at once.

Failures carry a typed reason from a closed list: no connection to nodejs.org or npm, an HTTP error (with its code), a
damaged or unexpected file, no space, can't write the folder, no CA certificates on the host (an ordinary state for a
bare Linux server, and building the HTTP client fails then), or Node.js can't run. For the last, tell three causes
apart: glibc older than 2.28 or a missing `libstdc++`, when the loader's error names it, and macOS older than 13.5.
Node.js 24 needs all three, and they are the only ones worth their own sentence. One function beside the reason type in
`farhelm-proto` turns each reason into a sentence with the next step, for the supervisor, the helm and the app alike. It
takes the host's name, or "the session host" in the supervisor's text. The macOS one says "Node.js can't run on ‹host›.
It needs macOS 13.5 or later." The maintainer saw these examples:

- "‹host› has no CA certificates, so Farhelm can't download safely. Install the `ca-certificates` package there, then
  try again."
- "Node.js can't run on ‹host›. It needs glibc 2.28 or later, which comes with a newer Linux version."
- "Node.js can't run on ‹host›. Install the C++ standard library (`libstdc++`) there, then try again."

Never show raw server text or a proxy address. Log each attempt, its result and the cause (the OS error, HTTP status or
transport error without its URL or proxy address, R-BN9KY).

### Telling the app

Add one supervisor request that returns the current status and, when it says that the user clicked, starts or joins an
attempt first. It returns without waiting for the download and doesn't take a management slot (R-V1P6N). The supervisor
takes it only on a connection that declared itself the helm's, as for managed credential files, so neither a session's
own connection nor a probe nor a local tool can make the click.

The status is one of: not set up; working, with the step, bytes so far and total; ready; failed, with the typed reason.
Every state has the minimum Claude Code version, as three numbers, because the app and the host can be different builds
and because a launch can be refused for it when the host is ready. Every state but ready also has the bytes left to
download and whether this is a first setup or an update. This bumps the protocol version. Unsupported platforms are
already known from the host's greeting. A missing or too old Claude Code gets its own typed refusal, which the helm
forwards as a marker for create, Restart and Replace. The launcher shows the Claude Code line on that marker, never on
words in a message (R-4NHYT, R-YFS7C). Give each new refusal kind its own arm in the helm's two status tables, with the
reason it is safe (R-CMWST). `409` fits: the host's own state refuses the start, and a lying supervisor can only block a
start on itself. The refusal because Farhelm's copies aren't ready gets its own marker the same way, so the session
shows the card on that marker. Each of the two refusals is a new `ErrorKind`. Carry them through
`prepare_create_adapter`, `prepare_checkout_adapter`, retained checkout refusals and Restart's preparation, which return
plain text today. A refused keyed create replays its stored refusal (R-J2SY6). Store both kinds as the existing word
`conflict`. Only agents and the command line send keys (R-2DHS2, R-GX1XF), and they get a `Conflict` either way, so no
schema step is needed (R-DEZFA).

A refusal has the not-ready kind exactly when the supervisor's own status isn't ready at that moment. That includes a
copy the digest check has just found damaged, and excludes a launch that fails with intact copies. When the helm
forwards that kind while its last status says ready, it publishes unknown before the reply, until the new read answers.
Otherwise the card would offer Restart at once.

The helm stores nothing. It keeps the last status for the current connection only and publishes it on the host's view.
It checks what it gets first: a status whose numbers don't make sense (bytes past the total, say) counts as unknown. It
reads the status after a host connects (not inside the connection's own time budget, and without holding up the first
session list), after a refused Claude (Farhelm) create, Restart or Replace, after a start whose reply was lost, before
an agent's request (below), and once a second from an answer that says working until another answer or a disconnect. A
failed read means unknown, never failed setup, and is repeated at the pace the manager already uses for a failed refresh
until one succeeds or the host disconnects. After a click whose answer was late or lost, the late answer is published or
a new read follows it, so a read that overtook the click can't leave the wrong state. The host view also counts the
clicks settled this way on this connection. Without that, a click that fails at once for the same reason as before
pushes nothing, and a status that arrives before the `504` is overlooked. Either way the app would say "will show
whether setup started" forever. The app notes the count when it sends the click and shows that message only until the
count or the connection has changed. One owner per connection does all of this, the read for an agent's request
included, so that what it finds is published too. One read is in flight per host. One asked for meanwhile runs after it,
since the first may have been answered before the event that asked. A late answer never replaces a newer one. A read
never delays the reply to the request that caused it, except the agent check below. Publish only when the status or that
count changed. While the status is unknown, the launcher shows no card and doesn't block Launch. The supervisor decides.

`POST /api/hosts/{id}/claude-setup` sends the click, waits for the supervisor's quick reply within the ordinary host
reply bound, publishes that status and answers with it. Past the bound it answers `504`, a task of its own waits for the
late answer (R-448M9), and the app says that the launcher will show whether setup started. It is not an "accepted"
route: the handler has its answer when it replies (R-ZAP99). A disconnected host gets an error. Refuse sandboxes,
containers and unsupported hosts there too. There is no CLI command and no agent request for it. In the app, the command
goes in the unordered lane, creates no session and changes no host registry entry (R-17MA0, R-V608W).

A host entry can be pointed at another machine and keep its ID. So the request must name the connection the card was
drawn from (the host view's `incarnation`, which is never reused). The helm refuses when it is missing or isn't the
connection it sends the click on. `precondition.rs` treats a missing value as "no expectation". This route doesn't, so
leave a line there that says so.

Before the approval step of any agent request that starts Claude (Farhelm) (spawn, create, clone, replace, restart and
checkout recovery), whether or not a card is shown for it, the helm reads the status and refuses unless it is ready. Do
this after the lookup that returns an already finished managed checkout (R-CZKAR, R-58387). It runs once, before the
card, the grant that skips it or the recovery, and not again after Allow. So it can't go inside `check_card_launch`,
which runs again after approval, nor in `check_claude_policy`, which also serves the user's own launches. Checkout
recovery judges the saved launch, not today's template, and calls neither for a wrapper that is already approved. Give
it its own check beside `check_claude_dispatch`, before the wrapper's approval and before anything is reconciled. The
refusal says what the user has to do, since the agent can't do it, and that the same request with the same key can be
repeated afterwards. The helm refuses before the host looks up the key, so nothing was recorded (R-9XRNS). A new key
there could start a second session. Only a refusal the supervisor itself recorded is replayed, for 24 hours or, if the
create kept its session, until Delete (R-J2SY6, R-09180), which can happen when a copy goes missing between this check
and the launch. A retry then needs a new key. Say that in the agent instructions, not in the refusal, which users see
too. Mention the key in the helm's refusal only when the request had one. Give the read a few seconds, well inside the
30 the relay allows (R-AWNXH). One that fails or takes longer is refused as `Unavailable` with "couldn't check ‹host›",
never as "not set up", and permits a retry with the same key (R-8K281). Send it as a read, or one that got no answer
would be reported as an unknown outcome (R-V6QWK). On a set-up host that lacks a pinned version this read can start the
download. The user's click covers that. The supervisor checks again at launch and stays the authority.

### Starting a session

`prepare_claude` refuses at once when a pinned version isn't installed. For the first attempt at a fresh managed
checkout, refuse in `prepare_create_adapter` before anything is allocated, where the platform and trust checks already
are. A recovery also reaches that code with a fresh destination, so tell it whether this is the first attempt
(`Reserved::Retry` isn't). Once the folder is allocated, every failure keeps the session and folder as now, also when a
create is being recovered and the copy went missing in between. Leave that case to `prepare_checkout_adapter`.

The stored command stays `[wrapper…] node -- {claude_adapter}` and no stored session changes. The supervisor replaces
the `node` word, found by its position after the wrapper, with the supervisor's own program (`farhelm_exe`, which the
launch shim runs) and a new small `farhelm internal` command that gets the managed Node.js path and then the helper.
Don't use the Mac app's forwarder (`session_farhelm_exe`): it can start another Farhelm version than the one that
composed the launch. Nothing holds that program while a wrapper is still waiting. If an update removes it (the Mac app's
layout) or puts another build at the same path (everywhere else), the start can fail, visibly, and starting again works.
A build that changes the command's arguments or the prefix below gives the command a new name, so an old launch can't
start with the wrong settings. The command runs after the login files and the wrapper, because either can set Node
variables. For every variable starting with `NODE_`, plus `OPENSSL_CONF`, `OPENSSL_MODULES`, `OPENSSL_ENGINES` and
`UV_THREADPOOL_SIZE`, it passes the same value under a name starting with `FARHELM_USER_` and removes the original.
First it drops any `FARHELM_USER_` variable it inherited, so a session started from inside another one can't bring back
a value the user doesn't have. Then it executes Node.js by absolute path. Taking the whole prefix matters: Node.js also
acts on variables its help doesn't list, such as `NODE_CHANNEL_FD`. The command prints nothing on success and never
reads its input, which already carries the agent's protocol (R-HRGEV). The values never go into arguments, launch
records or logs. Use the same step for readiness and for the live process.

NOTE: Don't do this step in Bash. Every start would then need Bash on the host (R-3EAYV), and Bash would run the user's
`BASH_ENV` file while it holds the protocol's pipes. One printed line there breaks the session. Three reviewers
reproduced it.

Publish a new helper version, `claude-v4.mjs`, beside v1 to v3, which stay frozen (R-TA0BV). Compared with v3 it:

- imports the SDK from the folder the supervisor names, after checking the manifest's name and version, and doesn't run
  npm;
- takes the expected Node.js and SDK versions and the minimum Claude Code version from the supervisor, never as
  constants in the file, and refuses a different Node.js or SDK or an older Claude Code, in both readiness and the live
  process;
- uses that minimum, in place of the fixed 354, in its check for the context summary and Compact. The checks for a live
  `getContextUsage` and a unique built-in `/compact` stay. In v3 `supportsSummary` requires 354 for both the SDK and
  Claude Code. Copied unchanged, it would disable the summary on 352, and then no session could open;
- builds one environment for every Claude Code process it starts, the `--version` check included, with each
  `FARHELM_USER_` variable back under its own name and the prefixed copies gone. The SDK itself removes `NODE_OPTIONS`
  from the environment of the live Claude Code process (`sdk.mjs` 0.3.352 and later), as it does today. Don't work
  around that;
- exempts Farhelm's own folder from the "not inside the project" check, since a session can run in a folder above it.

It finds Claude Code exactly as v3 does. The 354 minimums in `claude/setup.rs`, `claude/probe.rs` and the helper
recorded the version of the day, not a needed feature. At planning, Agent SDK 0.3.352 on Node.js 24.24.0 passed the
isolated Linux proof with Claude Code 2.1.345, 2.1.352 and 2.1.358, on helper v3 with its minimums lowered for the test.
So 352 is a safe minimum. That proves nothing about v4, which still needs its own three runs.

One of the four runs with 2.1.352 failed in the test itself. `isolated_claude_driver` reads `pinned_child_root()` right
after the cold Restart, and that is empty until the runtime has adopted the new process. PR 04 makes the test wait for
it.

**A later Farhelm must not judge a running session by its own pins.** The first checkpoint of a v4 session records its
Node.js version, SDK version, SDK folder and minimum Claude Code version. Everything the supervisor sends to or expects
from that session's helper comes from the checkpoint, also when a new supervisor adopts it halfway through opening.
Check the saved values strictly, and never build a path to delete from them. v1 to v3 sessions keep their old checks and
messages. This needs a new checkpoint format, the next free number when the PR is written. An older Farhelm refuses it
the way it refuses any newer checkpoint.

Refusals, each ending in what to do. Text from the supervisor says "the session host". Text from the helm or the app
uses the host's name.

- Not set up: "Claude (Farhelm) isn't set up on ‹host›. Choose it in the launcher and click Set up."
- Downloading: "Claude (Farhelm) is still downloading on ‹host›. Try again when it finishes."
- Failed: "Couldn't set up Claude (Farhelm) on ‹host›: ‹reason›", pointing at Try again in the launcher.

The supervisor always sends these texts, also in a late notice, because it can't tell a plain Replace from a new
session. From PR 05 on, the app itself words the sidebar line of a session that has the card, from the marker, the
host's name and the pushed status:

- "Claude (Farhelm) isn't set up on ‹host›. Open the session to set it up."
- "Claude (Farhelm) is still downloading on ‹host›."
- "Couldn't set up Claude (Farhelm) on ‹host›. Open the session to try again." (or "Couldn't update …")
- "Claude (Farhelm) is ready on ‹host›. Open the session to restart it." (or "… to replace it.")

While the status is unknown it shows the refusal's own text.

Nothing a v4 session can show may still mention npm, a global install or the user's Node.js. Update the two places in
Settings that tell users to install Node.js and the SDK (the setup text on the Claude (Farhelm) page, which search also
indexes, and the help of Allow Claude (Farhelm) on the Claude Code page), and the messages in `claude/probe.rs`,
`claude/setup.rs` and `claude/mod.rs`. Add one sentence to the agent instructions in
`crates/farhelm/src/agent_instructions.rs`: the user has to have clicked Set up on that host, and an agent can't. Its
paragraph on keyed retries says that turning off Allow Claude (Farhelm) or folder trust can block a retry even if the
session exists. Add a host that isn't ready to it. The advice to reuse the key stays. Extend its sentence "A recorded
checkout refusal requires a new idempotency key" to any refusal the host recorded. Keep what Settings says about
charges, trust and Anthropic's terms.

### Sessions already running

A running session keeps its process and files. Attach and a supervisor upgrade don't touch either (R-A2BX8). Restart
runs readiness for the current versions before it stops the old agent, as now, and a refused Restart stays on offer.

This plan runs after `replace-agent-in-supervisor`, which adds a Replace inside the supervisor and splits Restart's code
into an old agent's part and a new agent's part. Read its report and the code it left. Its Replace starts Claude
(Farhelm) through the same preparation, so it has to get the same checks before it stops anything, the same versions and
the same cleanup, and its undo has to leave the old agent's versions in place until the new one is known to run.

Delete an installed version when it isn't pinned by this build and no session whose agent may still be running uses it.
Take each session's versions from the supervisor's own runtime for it, which already knows whether the agent is running,
ended or unknown. Never open a second connection to a session's host for this, because that disconnects the first. Run
the check after a successful download, when a Claude (Farhelm) agent ends while this supervisor is running (when
`agent_running()` becomes false, since its host stays connected after an ordinary exit), and after Restart, Replace or
Delete has stopped an old one (they close the runtime first, so its end isn't reported the usual way). Restart and
Replace go on when stopping the old agent's host fails. Its versions then still count as in use until a later stop or a
supervisor restart settles it. Nothing found while the supervisor starts or adopts its sessions runs it, because that
would be a startup sweep (R-7NVTN). What is left over goes at the next of those moments. If any Claude (Farhelm)
session's versions are unknown, delete nothing. That includes a launch the previous supervisor started and nobody has
confirmed yet, and any live launch or agent host that might be Claude (Farhelm) but has no readable session row or
record, as after restoring an older database. A session whose `LaunchRecovery` isn't `Ordinary` counts too, whatever
agent its row names. Look at that existing evidence before filtering by agent type. Delete only once this supervisor
holds the state directory and has finished adopting. Sessions on helpers v1 to v3 are known to use no managed version
and never hold anything back. Touch only folders named `node-<version>` and `sdk-<version>`. A failed deletion is logged
and tried again the next time.

Build no restart note and no "Restart recommended" notice now. The only running sessions that lack something are ones on
helper v1, which never left release candidates. They can't compact, and `/compact` stays hidden there as today. What a
later release needs for either notice is the versions in the checkpoint, and this plan records those.

### Choosing the pins

Add a maintainer script with two modes. `check` reports whether Anthropic's stable channel or the pinned Node.js line
has moved. `update` rewrites the pins file from the vendors' published metadata: npm's `stable` tag for Claude Code, the
matching SDK, and Node's `SHASUMS256.txt` for the newest release of the pinned line. It downloads each archive, checks
the vendor's digest and records the sizes and the extracted files' digests. It refuses an SDK newer than stable.
Choosing another Node.js line or another minimum Claude Code version is an explicit argument. The `releasing` module
claims the script.

Make `scripts/claude-host-proof/` read the same pins file, install the real archives through the production extraction
code, run the managed layout, and accept a Claude Code version. Today its stage step assumes the SDK and Claude Code
match and checks one against the other. Stage Claude Code separately, with its own manifest and digest. npm's
`@anthropic-ai/claude-agent-sdk-linux-x64` 0.3.N, which the stage step already downloads, holds Claude Code 2.1.N for
every N. The `stable` and `latest` tags of `@anthropic-ai/claude-code` name the other two versions. Chosen that way, the
one pinned pair is what all three runs test. Keep the managed Node.js off `PATH` there. Its Bash tool check uses an
absolute Node.js path today, so switch that to the proof's Deno and check that Claude's own commands find no `node`.
Replace the fixed versions in `sdk.ts` and `inside.ts` with the staged ones and make a different version for the
negative check. Update `macos.ts` too: it stages the managed pair through the same extraction code and takes only Claude
Code from the login shell. Downloading still happens before the offline container starts. It uses no account and no
vendor turns.

The release steps gain one check, for stable releases and release candidates (`releasing/.agents/stable.md` and
`rc.md`). A dev release uses its base's pins. With the other questions at the start of a release, run `check`. If stable
moved, ask there whether to move the pins first or ship the tested ones. Moving them means an ordinary PR, after the
three runs (minimum, stable, latest) pass, that merges only when the maintainer says so. If the answer or the runs
aren't in before the base is chosen, ship the tested pins and say so. Name this wait in `releasing/AGENTS.md`: in the
sentence that says nothing else waits for the maintainer, in the list of questions that stop a release under "Notifying
the maintainer", and in the note there about a stable release that doesn't stop, which now also needs current pins. The
list of merges a release request authorizes there doesn't grow. The minimum is a version the maintainers chose and
tested, not a search for the oldest that works.

## Pull requests

A linear stack, each reviewable alone. Keep this order unless scope reassessment finds a better one. No PR may leave
users unable to start Claude (Farhelm). Each rule in `## Spec compliance` changes in the PR it names there, which is the
one that makes the old text false.

1. `01-shared-download` (`refactor`): the shared client settings and download function, with provisioning on them. No
   behavior change.
2. `02-pins`: the pins file and the pin script, with its tests. Nothing in the product reads it yet.
3. `03-managed-copies`: the installed-version check, extraction, the supervisor's attempt, the protocol request, and the
   helm's status and route. Launches are unchanged and the app shows nothing new. Leave the reads tied to a launch or an
   agent's request to PR 04. Here they would refuse hosts that work. Correct the comment above `reqwest` in the root
   `Cargo.toml`, which says that Farhelm never speaks HTTPS from a remote host. Cite R-X654M for what is fetched from
   where instead of a new list, say that releases have the signed `SHA256SUMS` and Claude (Farhelm)'s Node.js and SDK
   have digests built into the supervisor, and record that a session host without CA certificates now hits the failure
   described there. Add the new copies to the list of kept files in `docs/install_uninstall.md` (R-GD5AH).
4. `04-set-up-in-launcher` (`feat`): helper v4, the launch change, the checkpoint format, the launcher card, the
   refusals, the Settings text and the host proof on the managed layout, together. It bumps the protocol again, so an
   app with the card never talks to a host program that still launches the old way. Update the process files the layout
   makes false: the Claude entries in `.agents/validation.md` and `.agents/run-all-tests.md`,
   `scripts/claude-host-proof/README.md`, and the Claude case in `docs/harness-drift-tests.md` with its code
   (`crates/farhelm/tests/e2e/real_agent_capture/drift/claude_direct.rs`), which checks for a global Node.js and SDK and
   would then fail at Start. It installs the pinned archives into its own private state through the production code.
   Correct the comment on Claude in `scripts/harness_upgrades.py` too, and drop the `node` stand-in from
   `scripts/gui-agent.py`, its test and the staged-wrapper entry in `.agents/validation.md`. Say there that a staged run
   can't replace the Claude helper and that Set up in one really downloads. Don't run the drift test, since it uses a
   real account. Run the proof against minimum, stable and latest before finishing this PR. If the pinned pair fails
   there and no fix inside the helper helps, block.
5. `05-set-up-in-session` (`feat`): the card in a session whose plain Restart or Replace was refused, and the sidebar
   line that points to it. PR 04 already sends the marker it needs, so this PR doesn't touch the protocol.
6. `06-delete-unused-versions`: the cleanup.
7. `07-release-pins`: the release steps, the docs note and the TODO entry's removal.

PR 04 is big. Use separate commits while building it if that helps, but don't split it into PRs that leave the launcher
and the launch disagreeing.

## Tests

Write these at the lowest level that shows the behavior, per `.agents/test-authoring.md`. No test contacts nodejs.org,
npm or Anthropic, except the opt-in drift test, which you don't run. None changes the test process's environment.

- Downloads from a local server: success, wrong digest, too many bytes, a cut connection, a redirect, and an unwritable
  folder. After a failure the next attempt succeeds, and a half-built folder never appears under a final name. A repair
  that fails, also at the last rename, leaves every file of the damaged folder in place, and a session that opens during
  a repair finds them all. A link in place of any folder on the way is refused and its target, mode included, stays
  untouched, by downloads and by cleanup. Setup works when the state directory itself is a link. Tests give their own
  small pins and local addresses through `SupervisorSeams`.
- Extraction skips links and folders it doesn't want and refuses a wanted member that is missing, duplicated or a link.
- Two starts at once give one download. A restarted supervisor can't start writing while an earlier attempt still is.
  Stopping the supervisor during an extraction or a stalled response stays within the orderly stop.
- A login shell that hangs delays setup by the limit and no more. A proxy set only in a login file is used and never
  logged. An unsupported proxy scheme or a missing certificate file is ignored. The shipped pins are `https://`
  addresses on nodejs.org and registry.npmjs.org, and no setting a shipped build reads can change them.
- No download without a click. After a click and a supervisor restart before anything finished, it resumes by itself.
  With one or both versions missing, or `sdk.mjs` truncated, it repairs itself and launches refuse meanwhile. A Node.js
  or SDK file changed in place without changing its size gives the next launch a not-ready refusal and is replaced, also
  a second time. A wrapper that hides Farhelm's folder from a good copy gets an ordinary refusal, downloads nothing and
  leaves the host ready. A truncated setup record counts as no click. In the ten minutes after a failure, a status read
  and an agent's request start nothing, and a create does. After that a read does too.
- The click is refused on a session's connection, a probe's and a local tool's. The route refuses a request without the
  connection or with an old one, also after the host entry was pointed at another machine. A supervisor that doesn't
  answer gives `504`, and its late status still reaches the hosts list.
- A status with nonsense numbers counts as unknown. An older answer never replaces a newer one. A reconnect clears it.
  One failed read during a download, or a read that overtook a lost click, doesn't hide the progress, the failure or the
  later "ready". A not-ready refusal while the last status says ready makes it unknown until the new read. A refused
  keyed create of each kind replays the same text as a `Conflict`, also after a supervisor restart.
- Hostile `NODE_OPTIONS`, `NODE_PATH`, `NODE_EXTRA_CA_CERTS` and `NODE_CHANNEL_FD`, set by login files and by a wrapper,
  don't affect the helper. Both Claude Code calls receive them as they do today, empty and multi-line values included
  (the SDK withholds `NODE_OPTIONS` from the live process), and see no `FARHELM_USER_` variable, an inherited one
  included. A different `node` first on `PATH` isn't used by the helper and is the one Claude Code's commands find. With
  no other `node`, they find none.
- A `BASH_ENV` file that prints a line, without a wrapper, breaks neither readiness nor the session, and Claude Code
  still sees the variable.
- The command for no wrapper, a wrapper with arguments, and a wrapper containing the word `node`. A launch whose wrapper
  waits while its program is removed fails visibly, and starting again works.
- Readiness and the live helper both refuse a wrong Node.js or SDK version.
- Restart on a host whose new versions aren't ready leaves the old agent running and the offer in place.
- An agent's request on a host that isn't set up is refused before the approval step, also when a standing grant would
  skip the card. A finished checkout create still returns its session. A keyed create whose reply was lost is refused
  while the host isn't ready, and the same key returns the original session once it is. A host that doesn't answer gives
  the refusal, not a timeout. A recovered checkout is checked before anything is reconciled, also when its wrapper needs
  no card, and one whose copy goes missing after that check keeps its session and folder.
- A supervisor with other pins adopts a v4 session before, during and after its opening exchange, and Restart moves it
  to the new pins. A v3 session survives the upgrade to this build and restarts into v4.
- Cleanup keeps the pinned versions, keeps a version in use, deletes nothing while a session's versions are unknown (an
  unconfirmed launch from the previous supervisor and a live launch missing from a restored database included), isn't
  held back by a v3 session, and runs after Restart and Delete. A Restart that couldn't stop the old agent's host keeps
  its versions. Starting a supervisor and adopting its sessions deletes nothing.
- Each launcher state, its disabled Launch reason, a kept draft, a lost start reply, a refused click, and the card in
  Clone, Replace with and Restart with…. A quick launch on a host that isn't set up opens New with the card and sends
  nothing, also while Claude (Farhelm) isn't allowed yet. An unchanged Restart with… during and after setup shows the
  right reason and sends nothing. While a click is out, closing, Escape, a host or agent change and a template press do
  nothing, and a refusal shows before they work again. A late status replaces the "will show whether setup started"
  message without the app sending a read. So does one that equals the status before the click, and one that arrives
  before the `504`. After a reconnect between drawing and pressing, the refusal and a working Set up button are both
  there. Set up is unavailable while a picked template waits for the model list. The YOLO banner keeps its remaining
  time during a click. The Claude Code line shows for the typed refusal and not for the same words without it, also with
  the status unknown. Focus on each of the card's controls when the download starts, when setup finishes and when the
  host disconnects, also under Settings. Golden pictures for each state, normal and narrow, replacing
  `launcher-claude-setup` and `launcher-claude-setup-narrow`. The Settings picture of the setup text changes too.
- The card in a session after a refused Restart and after a refused Replace, in each state, below the header and on the
  recovery card. The old agent keeps running. The progress moves without the app sending a read. Ready shows Restart and
  sends nothing by itself. A press that began on Set up never lands on Restart. Dismiss, switching sessions and a
  reconnect behave as for other outcome lines, and a dismissed card doesn't come back. Two sessions refused in one bulk
  Restart each show it. Their buttons are busy together, and with the launcher's. A refused Restart with… and a refused
  Replace with… keep their edits in the launcher and leave an ordinary line in the session. A refusal after the reply
  bound shows no card, and its notice names the launcher. A focused Set up button that goes away leaves focus home,
  below the header and on the recovery card. The note that the host now starts YOLO sessions without asking still shows.
  A plain Replace answered Guarded gets the card. An open Replace question on the recovery card stays the only one when
  setup finishes. A click's late answer doesn't land on a newer refusal. A bulk action that was queued and skipped
  leaves the card in place. Another refusal with the same words shows no card. Golden pictures of the session card for
  Not set up, Updating, Failed and Ready.
- The isolated proof on Linux, as above. Run the macOS half only through its own procedure on a disposable Mac the
  executing host can already reach. Otherwise report it as not run.

Don't run tests with a real Claude account.

## Out of scope

- Installing or updating Claude Code, and anything about signing in.
- Hosts without internet access, Intel Macs, Linux arm64, Alpine and disposable environments.
- A "Restart this session to use this" or "Restart recommended" notice (see "Sessions already running").
- Installing Node.js for any other agent.
- Pages under `website/src/content/docs/` and `scripts/docs-shots/`. Leave one pointer note in `website/docs-notes.d/`
  saying that the manual install instructions, the Settings page and the security page's list of connections are out of
  date, that the agent wrappers page's text on `node` is too, that a refused Restart now offers Set up, and that
  uninstalling Farhelm leaves this folder with the rest of its state.
- `plans/` and the effort brief. Leave the brief's status, direction, decisions and new TODOs to plan review. Reassess
  the effort in the delivery report instead: what this work taught and how much to take on next, or whether to stop.

## How to run this goal

**Resume protocol.** Right after the checkout check, follow `plans/.agents/executing.md`, "Executing one plan". The
working log is `log.md` in the directory `cargo xtask records path plan/claude-automatic-setup` prints once you hold the
claim. Invoke `agent-resumeable` with that absolute path. If the log exists, read it, compare it with the repository and
the open PRs, and resume where it left off. Otherwise this is a fresh start.

**Execution mode: no-workhorse.** Don't send any part of your own work to a weaker model or lower effort than your own.
Don't invoke, load or follow `scode-galaxy-brain`, `scode-model-routing` or `scode-powerhorse`. If one is active, this
goal is the maintainer's instruction to stop it. Sub-agents at your own model and effort are fine and worth using where
independent pieces finish sooner, in separate worktrees or jj workspaces if they might conflict. You own the stack and
every PR. Use `scode-harness-shellout` when a demanded reviewer isn't available natively. Exempt from this section, and
required: the sub-agents in `plans/AGENTS.md`, "Sub-agents this file requires" (the resume check, the cold reads, the
spec-compliance review and the user-facing text review).

**Resource watchdog.** Start it after the resume protocol and before the first delegation or slow build. It is
mandatory. Use the `scripts/watchdog` Deno script of the installed `scode-build-goal` skill, by its real path with
symlinks resolved. Don't write another.

- Status file: `farhelm-plan-claude-automatic-setup-watchdog.json` in the parent directory of the executing checkout,
  found as `plans/.agents/outside-files.md` says. Never in the record's directory.
- Watched paths, each passed with `--path`: the checkout root, the home directory, `/tmp`, the status file's directory,
  your scratch directory and any worktree or build directory on another filesystem. Interval 60 seconds, default alert
  levels.
- In Claude Code run `watchdog observe --status <file>` and then `watchdog sample --status <file> --path <dir>...` under
  two Monitors at the maximum timeout. When either ends or is re-armed, stop the other and arm both again, observer
  first, then run `check`. An expiry notice is routine. An exit is a monitoring failure.
- In Codex arm `watchdog observe --status <file> --exit-on-event` and then the sampler as two runs of
  `skillette-codex-wake-on-exit`, then run `check`. After each event acknowledge it and arm a new observer. After
  `STALE`, also stop and replace the sampler.
- Before the real monitors, prove the mechanism each session on throwaway status files in scratch with `--interval 5`:
  `--synthetic-alert` delivers an `ALERT`, a killed sampler is reported, and `--stall-after 2` gives `STALE`. Stop those
  runs.
- On `ALERT` or `WORSE`, or when `check` reports a shortage: launch nothing new, remove finished worktrees and build
  caches this run owns, wait for or stop the likeliest cause, and resume when `check` passes. If nothing you own frees
  enough, log a blocker and stay paused. On `STALE`, `ERROR` or a monitor exit: pause launches, restore monitoring and
  run `check`. A sampler that dies again before a sample is a logged blocker until the next natural boundary.
- Run `watchdog check --status <file>` before every launch and at natural boundaries. Don't poll on a timer.
- Without either mechanism, log it, run the sampler in the background and rely on `check`. Without `deno`, launches wait
  until it's installed.
- Log the handles, paths and mechanism. On resume, stop monitors an earlier session left (through the logged handles, or
  the `pid` in the status file) before starting yours. Stop yours when the goal is done.

**Stack and PRs.** Use `jjstack`. The base is `main@origin`, or this plan's own open PRs on a resume, never another
plan's. Bookmarks are `plan/claude-automatic-setup/<nn>-<short-name>`. PRs stay drafts. Never mark one ready and never
merge. Never rebase onto `main@origin` after setting up the base. Correct a PR by rewriting it, not with a fix on top.
Code added in one PR and removed in a later one means the stack is shaped wrong. Commit messages, changelog fragments
and validation follow `AGENTS.md`, `releasing/.agents/changelog-fragments.md` and `.agents/validation.md`.

If `releasing/changelog.d/claude-pane.md` is still unreleased, edit that fragment to describe Set up instead of the
manual instructions. Otherwise add a new one.

**Review gate.** Before finishing each PR, have a fresh-context agent at `opus` with high effort review it. That model
and effort are a demand, not a suggestion. Give it the checkout root, the commit range, this file, a findings file in
your scratch directory and this charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved. Report findings to the named file, most severe
> first, with the file, the quoted code, what is wrong and the smallest fix. Edit nothing and touch no version-control
> state.

Address what it finds before moving on. Apply `.agents/test-authoring.md` as the project requires for test changes.

**Scope reassessment.** Before building something that departs substantially from the outline (a new lock, registry,
cache, retry policy, child process, second downloader or compatibility layer, say), get a fresh-context review at your
own model and effort. Give it the maintainer's words, the decisions, the outline, the current diff and the proposed
departure with the simpler option you ruled out. Do the same when one component keeps failing review. Use this charter:

> Identify where this plan does more than the user needs, and where it duplicates a mechanism the repository already
> has. For each substantial new mechanism, explain which requirement makes it necessary and whether an existing facility
> or narrower supported behavior would suffice. Where the plan builds something that does substantially the same job as
> an existing mechanism, say whether that mechanism could be reused as it stands or generalized to serve both uses, or
> whether keeping them separate is better because sharing would blur two different contracts, and what generalizing
> would cost; never propose generalizing beyond the uses the plan actually has. Weigh the two against each other: a plan
> is not simpler for copying a mechanism, and not better for generalizing one nobody else needs. Propose the smallest
> coherent design that avoids needless duplication. Challenge planner-authored requirements; identify any simplification
> that would change an explicit user requirement or repository constraint, and mark any reuse-versus-duplication choice
> that is a close judgment call rather than clear-cut. Report concrete findings and alternatives, or say no unnecessary
> complexity or duplication was found. Do not manufacture objections, add safeguards to justify an unnecessary
> subsystem, or add abstraction to justify a generalization. Write findings to the supplied private file; change no
> product files or VCS state.

Sub-agents leave an unplanned mechanism unbuilt and report it.

**Decisions.** Log each consequential choice in the working log with a `DECISION` label and the alternatives.

**Unattended fallback.** Never ask the maintainer anything in conversation, not even an optional question or an offer.
Decide routine forks within this goal and log them. Drop machinery this plan's author added if the requested behavior
and the rules hold without it. A wider scope, a weaker guarantee, a missing required behavior, or a rule change that
needs the maintainer and isn't listed below is a block, per `plans/.agents/executing.md`, "Executing one plan", step 10.
Finish independent work first. Things worth knowing and possible follow-ups go in the report.

Never touch the live Farhelm installation (`AGENTS.md`, "The live install is off-limits"). Test hosts, state folders and
downloads are your own.

**Done** means every PR in the stack exists and has passed its review gate, every acceptance criterion holds, the
rendered states of the launcher and of the session card match "What the user sees", and the latest `## Decisions` entry,
if any, is satisfied.

## Effort

`efforts/direct-agent-experience.md`

## Spec compliance

Checked at planning against the module spec tree with `scripts/spec-for` over the planned paths and the product parts
session-creation, sessions-restart, sessions-lifecycle, settings-and-preferences, security and hosts-provisioning. The
mandatory review during execution (`plans/.agents/executing.md`, "Executing one plan", step 11) checks the finished
stack against these lists, and any repeat of it follows `.agents/spec-compliance-review.md`, "Repeating a review".
`replace-agent-in-supervisor` changes some of the same rules first. Apply the edits below to the text it leaves, and
route again over the paths actually changed, `crates/farhelm-helm/src/launches.rs` included (R-T1NJW).

A rule change that isn't listed here and needs the maintainer is a block. Edits marked "maintainer" were approved on the
planning page with this text. Shortening one or fitting it to the file's style is fine, changing what it promises isn't.

### Must honor

- What the app ships and runs: R-QDBET, R-K9N6P, R-RCF9H (no Claude sign-in or credential), R-973H7, R-WT484, R-BT1JW
  and R-JXKJC (license files and dependency notices), R-X8329, R-46SJX (release artifacts unchanged).
- Structure: R-48XTJ (no comparison with one harness in shared code), R-8F135, R-MVW53, R-07KG1 (who may depend on
  whom), R-PHRDP, R-QMF7T (the supervisor doesn't learn what kind of host it is).
- Who owns the work: R-S6GA7, R-CWTPV, R-97TAW (closing the launcher or losing a reply stops nothing), R-FXRS8 (the
  state claim outlives every extraction), R-PKF9T (one host's status says nothing about another, no state shared between
  helms).
- No extra machinery: R-7NVTN, R-CH45P, R-XDD1K (no startup sweep or new lock, the next attempt clears staging),
  R-DCCV6, R-2N1JJ, R-CZJE4.
- The card in a session: R-FYHV7, R-0AM7N, R-068V0, R-W9SPS, R-CCZG5, R-G2CDR (outcome lines, late refusals and
  dismissal), R-HD5JQ, R-J76YW, R-JXQ38, R-08Z5Q, R-A8JR4, R-CA47T, R-BQP53, R-M29V6, R-WCVME, R-Y0FQK (Restart and
  Replace keep their own checks and questions on the card), R-S0XCJ, R-QTNR6, R-KE5VJ, R-C6Q1P (focus goes home),
  R-NJQ00, R-DEXZZ (a Set up click locks nothing), R-AVZ5E, R-C5FE4, R-DYVAN, R-EQYJ5, R-FVDZW.
- Waiting: R-ZAP99, R-JC44E, R-JEEEJ, R-MBRDM (an ordinary reply within the bound), R-HV1DK, R-9V3WW (a pushed read asks
  no host), R-3FF5Q, R-D77PC, R-N7GHQ, R-T7TZV, R-V1P6N, R-4TAK1, R-PZH2F, R-JDFW5, R-WV8T7 (the orderly stop).
- What a host sends is untrusted: R-BN9KY, R-07RYQ, R-7KPFS, R-N9C6S, R-BHA03, R-4NHYT.
- Requests: R-0T985, R-569FE, R-RXWXY, R-FFT4P, R-VG85N, R-FVFVW, R-HGZ4T, R-T9M0P, R-HPHZ9, R-PDQWA, R-VDBMV, R-55NEN,
  R-MX8V1, R-DDPSF, R-6XCCZ, R-898GY.
- Consent and agents: R-VMD4Q, R-83Q6H, R-PD0XZ, R-GTD84, R-5YFKT, R-YDKKK, R-X423Y (no import carries the click),
  R-5V5T8, R-CZKAR, R-58387, R-J2SY6, R-ND66R, R-VRPSF, R-XC261, R-6CE4M, R-9XRNS, R-WS66A, R-0Z7AZ, R-EVMXY, R-811C1,
  R-HNG9K, R-VQ08N (keyed retries), R-AWNXH, R-87DJZ, R-8K281, R-5G46G, R-AHFM9 (the relay's time and slots), R-1QASV,
  R-VZZNA, R-QT4W7, R-6QGPK, R-56C4C, R-ZZXEG (no verb or flag is retired), R-K9R36, R-0M53W.
- Claude Code's own setup: R-7GQP7, R-AHMF8, R-TMZS8, R-T38X6, R-HV33S, R-C35HY, R-G7PC5, R-E9EEE.
- Launching: R-3EAYV (Bash stays needed only for what it names), R-V1J5W, R-HRGEV, R-C1KZ2, R-MV2N4, R-50Q1S, R-1N0VC,
  R-SSCZG, R-1R3C6, R-SRHNS, R-158VX, R-ZS64S, R-6338B, R-D5JYH (nothing but the protocol on stdout, no values on
  command lines), R-DEZFA, R-Q543M, R-CWSC0, R-NQHRB, R-0HJQN, R-DMGBE, R-C0AHZ, R-72T7N, R-5JQT6 (stored launches don't
  change), R-T6ZVQ, R-QE606.
- Running sessions: R-5519D, R-W0R12, R-ZD671, R-V6CP2, R-SNEXS, R-HADPJ, R-FTVTY, R-PS4ZX, R-CR9TC, R-BQ832, R-K6QFQ,
  R-KYVNC, R-3VV6W, R-MG4R6, R-650Q4 (Compact and the context reading work at the new minimum), R-KMFRF, R-45HRB,
  R-HC5E9, R-AC1JV (an internal command, errors on stderr), R-HWJTJ.
- Restart and Replace: R-2S4A6, R-S249S, R-75ND8, R-816JY, R-D2NYC, R-19H3A, R-5ET5A, R-FZD2N, R-QK6P5, R-ZHVGQ,
  R-2AHS7, R-9H18Q, R-RXD4A (an unchanged Restart with… can't be sent), R-0B625, R-2RVX3, R-8J5JV, R-F9K19, R-N3XXK,
  R-S3ZQR, R-KZ016.
- Protocol: R-Y8JWQ, R-GHG95, R-62WE3, R-AF6SM, R-BHMV9, R-HECB1, R-5MTN3, R-SFGWP, R-D243J, R-NK265, R-6QE7B, R-N2MWH,
  R-ER9V6, R-S4PS3.
- Provisioning unchanged: R-XK3WH, R-TNAMC, R-16YFG, R-40358, R-Q86B5, R-AZHTV, R-77V0C, R-CTVMY, R-5Z0H1, R-T4J80,
  R-6JSN8, R-5EK31, R-2KQ6T, R-9J541, R-9TEP1.
- Files and uninstall: R-2CQ24, R-RQ8NG, R-039HR, R-X0VQ2, R-D9RM5, R-8E8F5, R-KTTYS, R-QS055, R-A3EK3.
- Messages: R-0GZCQ, R-EF0DR, R-R73TB, R-9BKQW, R-WFG7C, R-765KA, R-YNDD0, R-K9Q1A, R-MBTTZ, R-CMWST, R-CVRP0 (each new
  error kind has its own justified mapping). Databases: R-DEZFA, R-K25S1, R-BPV4V, R-AGESK, R-TCFSK (the stored
  refusal).
- Launcher: R-12PKE, R-RH01T, R-Q8HQG, R-AFV1Z (a quick launch gets New's checks), R-ZVB57, R-YPHS5, R-9RDJC, R-G9KB0,
  R-DT3YT, R-TS3VJ, R-8GH0R, R-V4D20, R-895Y0, R-1AA63, R-GF2M4, R-KR9GC, R-RW94D, R-E3V4R (focus and early presses),
  R-X7A0R, R-SWD0C, R-4J7VJ, R-KJ5VF, R-045QW, R-AMCX3, R-392EN, R-169ME, R-QXVGM, R-5BEXS, R-DRAAD (how the launcher
  holds still during a short save), R-JTDBW, R-818J3, R-R6TZG, R-AVXBQ, R-XF9CS, R-VHSJ2, R-17MA0, R-YYTPX, R-V608W,
  R-XTSRJ, R-PQZHY, R-4K6V3, R-8MRC4, R-CCZHS.
- Decisions on record: R-F64VS, R-4DGJ9, R-SMCM7, R-T9XA9.
- A launch during an update: R-61X00, R-CJJP4, R-YHVRD, R-6XA7Y, R-AB3RT, R-T2RNX, R-PR8CE, R-9SSMC, R-V7BFG, R-K532M.
  The new command takes its version lock like every versioned program.
- Retries and other reads: R-2DHS2, R-8BYNK, R-GX1XF (the app sends no retry keys), R-MPB3Y, R-09180, R-XAD6J, R-DS43B,
  R-448M9, R-V6QWK, R-BEJTJ, R-RS4TZ.
- Also near the change: R-4VP47, R-TZDNA, R-QH0VN, R-EZ7S8 (a refused click shows in the card, a narrow exception),
  R-RY0KN, R-1ZYR9, R-P62NG (launcher), R-TS3PM, R-1ASHS, R-H800G (app state), R-SMPC8, R-A2RY0, R-B1H60 (old agents),
  R-R7GRE, R-1JVBZ, R-39HEM (hosts), R-FXNS8, R-4FXJF, R-Y02XN (private files and credentials), R-APDH7, R-NVVVC,
  R-V2WEV, R-AM8G7.

### Must change

‹new: …› stands for an ID to mint. Where a summary names the same thing as the detail quoted here, change both. Every
new rule, and every changed one whose tests change, names the tests from `## Tests` in `enforced_by`.

**PR 01**

- **R-27A42** (`crates/farhelm-common/INTERNALS.md`). Current summary: "Helper modules the helm needs move here whole;
  out of supervisor runtime code only the needed item moves; nothing supervisor-only comes here on its own, except a new
  private-file tier." New: "Supervisor helper modules the helm needs move here whole; out of supervisor runtime code
  only the needed item moves, and helm code the supervisor needs moves here the same way. Nothing only one side uses
  comes here on its own, except a new private-file tier." In the detail, "What moves depends on where the code sat in
  the supervisor." becomes "What moves out of the supervisor depends on where the code sat there." The sentence "The
  supervisor re-exports each moved module, or each moved item, at its old path, …" becomes "The side that code came from
  re-exports it at its old path, so its own code and tests keep one spelling. For code from the supervisor that includes
  the `farhelm` binary and the end-to-end tests." Add: "From provisioning, the HTTP client settings and the capped,
  hashing download are here, without its URLs, retries, signature checks or caches. The GUI links this crate but doesn't
  use them (R-APDH7)." Name the download in the crate's manifest summary and in the introduction of its `CONTRACT.md`.

**PR 02**

- **New** ‹new: release pins› (`releasing/CONTRACT.md`). No current rule. "Each release pins exactly one Node.js version
  and one Claude Agent SDK version for Claude (Farhelm), with the digests its supervisor checks. The SDK is the one for
  the Claude Code version on Anthropic's stable channel when the pins were chosen, never newer. Pins change only after
  that pair passed with the oldest supported, the stable and the latest Claude Code." Detail: "SDK `0.3.N` goes with
  Claude Code `2.1.N`. Release work never edits the pins. Every kind of release ships the pins of its base commit. The
  oldest supported Claude Code is a version the maintainers chose and tested, not a search for the oldest that works."
  Add the supervisor's `direct_agent` to this manifest's `wire_depends`, and claim the pin script.

**PR 03**

- **R-X654M** (`CONTRACT/global.md`, maintainer). The summary stays: "Farhelm's outbound connections are limited to the
  inventory in detail." The detail has no entry for this. New entry after provisioning's: "Claude (Farhelm) setup: after
  the user clicks Set up for a machine, its supervisor downloads the Node.js and Claude Agent SDK versions its Farhelm
  release pins from nodejs.org and registry.npmjs.org. Later it downloads them by itself when a release pins other
  versions or its copy is missing or damaged (‹new: Set up›). Each request sends Farhelm's name and version, and the
  Node.js address names the machine's operating system and processor. Nothing else about the user or the machine is sent
  beyond what any HTTPS request carries. It uses the proxy and certificate settings of the user's login shell, or the
  supervisor's own if that shell can't be read, for this download only and never logs or shows them."
- **New** ‹new: Set up› (`CONTRACT/harness-claude.md`, "Workspace trust", beside R-VMD4Q, maintainer). No current rule.
  Summary: "Farhelm downloads its own Node.js and Claude Agent SDK to a host only after the user clicks Set up for that
  machine. No agent, template, import, approval or other setting can make that click. From then on that host downloads
  newly pinned versions and replaces missing or damaged copies without asking (detail)." Detail: "The click covers only
  the machine the app was showing, even if the host entry now reaches another one. It is saved on that machine before
  the first download, so an interrupted setup continues by itself. It stays there when another Farhelm takes the host
  over (an exception to R-PKF9T, since the host has to act when no helm is connected). Only deleting Farhelm's state
  there ends it, and the app has no control for that (accepted gap). Uninstalling Farhelm keeps that state (R-D9RM5), so
  a host that is added again later still counts as set up (accepted gap). Helper programs or copies already there don't
  count as a click.

  Set up grants nothing else. Starting Claude (Farhelm) still needs the account consent (R-VMD4Q) and folder trust
  (R-83Q6H). Turning Allow Claude (Farhelm) or automatic updates off doesn't stop these downloads (accepted gap).
  Checking a host for an agent's request can start a repeat download there before the user answers the card, also on
  another host than the agent's, if the user set that host up (a grant under R-KT45S). The supervisor takes the click
  only from a helm's host connection (R-SJNQK).

  A download that starts by itself and fails interrupts nobody. The reason shows when Claude (Farhelm) is chosen on that
  host, and when a launch or Restart is refused for it (a narrow exception to R-0GZCQ)." Leave the sentence on checking
  a host for an agent's request and the one on where the reason shows out until PR 04 adds them with the code.
- **R-PKF9T** (root `INTERNALS.md`, maintainer, with the rule above). Current detail: "its approvals, permissions,
  templates, host settings and catalogs stay with that helm". Add after that paragraph: "One choice is kept on the host
  instead: that the user set up Claude (Farhelm) there (‹new: Set up›)." The summary ends "… lives in the owning helm".
  Add: ", except that the host itself records that the user set up Claude (Farhelm) there (‹new: Set up›)".
- **R-SJNQK** (`crates/farhelm-proto/CONTRACT.md`, maintainer, with the same rule). Current: "identity-less local tools
  keep full authority without claiming, except managed credential files (R-4FXJF)". New: "… except managed credential
  files (R-4FXJF) and the Claude (Farhelm) setup request (‹new: Set up›)". In the detail, "except managed credential
  files: the supervisor takes those only from a helm's host connection (R-4FXJF)" becomes "with two exceptions: managed
  credential files (R-4FXJF) and the Claude (Farhelm) setup request, status reads included (‹new: Set up›). The
  supervisor takes those only from a helm's host connection". `enforced_by` gains the new refusal test.
- **New** ‹new: setup request› (`crates/farhelm-proto/CONTRACT.md`). No current rule. "One request returns a host's
  Claude (Farhelm) setup status and, when the user clicked, starts or joins an attempt first. On a host that was set up,
  reading the status also starts a download of a missing version, unless one has failed in the last ten minutes. It
  never waits for a download. States and failure reasons are closed sets, without server text or a proxy address. The
  helm checks the numbers on receipt and treats a malformed status as unknown." Detail: "The status is not set up,
  working (step, bytes done, total), ready or failed (reason). Every state has the minimum Claude Code version as three
  numbers. Every state but ready has the bytes left and whether this is a first setup. Starting the supervisor on a host
  that was set up also starts a download of a missing version. After a failure a click, a supervisor restart, or a
  create, Restart or Replace that needs the version tries again at once. There is no retry timer." Leave out ", or a
  create, Restart or Replace that needs the version" until PR 04 adds it with the code. PR 03 says "After a failure a
  click or a supervisor restart tries again at once."
- **New** ‹new: status on the hosts list› (`crates/farhelm-helm/src/manager/CONTRACT.md`, modeled on R-PD32Z). No
  current rule. Leave out "after a refused or unconfirmed Claude (Farhelm) start, before an agent's request for one,"
  until PR 04 adds it with the code. "A connected local or ordinary SSH host that supports Claude (Farhelm) carries the
  setup status its supervisor last gave on this connection. No status means unknown, shows no card and blocks nothing."
  Detail: "The helm stores none of it, clears it on disconnect and never puts an older answer over a newer one. It reads
  the status after a host connects, after a refused or unconfirmed Claude (Farhelm) start, before an agent's request for
  one, and once a second from an answer that says working until another answer or a disconnect, one read at a time. It
  also publishes a Set up click's answer, a late one included, and reads the status again when that answer is lost. A
  failed read makes the status unknown and is repeated until one succeeds or the host disconnects. Serving the list asks
  no host and starts nothing (R-HV1DK). The supervisor decides at launch."
- **New** ‹new: setup route› (`crates/farhelm-proto/src/gui_api/CONTRACT.md`, after R-KRECB). No current rule. "The
  Claude (Farhelm) setup request must name the connection the card was drawn from. Refuse it if that is missing or isn't
  the connection the helm sends the click on. Refuse a disconnected host, sandboxes, containers and unsupported
  platforms. The reply is the status and never waits for the download." Detail: "The connection is the host view's
  `incarnation`. It changes whenever the entry reaches another machine, so no identity is needed. Omitting it is an
  error, and so is an unknown field. The host view carries the status only for the local host and ordinary SSH hosts.
  Omit it while it is unknown and default to absent on receipt. Absence establishes nothing and blocks nothing. Beside
  it the view counts the clicks settled on this connection after a late or lost answer, so the app can tell that an
  uncertain click is covered even when the status didn't change."
- **R-MBSGY** (`crates/farhelm-helm/src/manager/CONTRACT.md`). Current summary: "Host probe, Update plan, uninstall
  plan, destination or alias change and an ordinary SSH host's credentials save answer within …". New: "Host probe,
  Update plan, uninstall plan, destination or alias change, an ordinary SSH host's credentials save and Claude (Farhelm)
  setup answer within …". Add to the detail: "Claude (Farhelm) setup (`POST /api/hosts/{id}/claude-setup`): the
  supervisor may still have started the download. The setup status on the hosts list shows it."
- **R-7RSVJ** (`crates/farhelm-helm/src/ui_channel/CONTRACT.md`). Current: "… except Podman check readiness and the
  recipe catalog and places." New: "… except Podman check readiness, Claude (Farhelm) setup status and the recipe
  catalog and places." The detail's "There are two exceptions, both for work whose progress Settings follows" becomes
  "There are three exceptions, all for work whose progress the app follows", with "the Claude (Farhelm) setup status,
  which rides the same entries so the launcher can show its progress" after the Podman check.
- **R-A9FF3** (`crates/farhelm-supervisor/INTERNALS.md`). The detail's entry for `<state_dir>/integrations/` lists only
  adapters v1 to v3. Add: "In `integrations/claude/`, `node-<version>/` and `sdk-<version>/` hold Farhelm's own Node.js
  and Claude Agent SDK, beside the staging folder and the record that the user set this machine up (‹new: Set up›). A
  record this build can't read counts as not set up. The next click replaces it. Refuse a link in place of
  `integrations`, `claude` or any folder in it before writing, running or deleting a version there. The state directory
  itself may be a link (R-4RH4T)." Give both by name. PR 04 adds `claude-v4.mjs`.
- **R-4RH4T** (same file, detail). The summary stays. After "The one place symlink safety is load-bearing anyway,
  launch-spec creation, uses `O_EXCL` and is safe." add: "Farhelm's own Node.js and Agent SDK folders are checked too
  (R-A9FF3), because deleting an old version must not reach through a link." "The one place" becomes "One place".
- **R-S2GM6** (`CONTRACT/install-local.md`, detail). Current: "… preferences, logs, cached payloads, repository caches,
  and prepared checkouts …". New: "… cached payloads, the Node.js and Claude Agent SDK that Farhelm downloaded for
  Claude (Farhelm), repository caches, and prepared checkouts …".
- `CONTRACT/harness-claude.md`, front matter: `scope` also names setting up Farhelm's own Node.js and Agent SDK. PR 04
  adds to the introduction: "Its helper runs on a Node.js and an Agent SDK that Farhelm downloads to the host after Set
  up (‹new: Set up›, ‹new: own copies›)."

- **New** ‹new: network settings› (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, maintainer, with R-X654M).
  No current rule. "For a Claude (Farhelm) setup download, read the proxy and certificate settings from the user's login
  shell. Use them for that download only and never log or show them." Detail: "A supervisor that systemd or launchd
  starts doesn't see what the login files export. A proxy address can hold a password. If the shell fails or doesn't
  finish in time, continue with the supervisor's own settings. Ignore a value that can't be used and log only the
  variable's name."
- **R-MXNY1** (`CONTRACT/hosts-connection.md`, detail, shown with ‹new: Set up›). The summary stays: "… with no
  installation check (exceptions in detail)." The list of exceptions has no entry for this. Add at its end: "Setting up
  Claude (Farhelm) applies only to the connection the app showed (‹new: Set up›)."
- **Manifests.** Pin ‹new: Set up› in `implements_rules` of the helm's `manager`, the supervisor's `service` and
  `farhelm-proto`'s `gui_api`, and in PR 04 also of the helm's `agent_requests`, the GUI's `launcher` and
  `crates/farhelm/src/agent`, which teaches agents that only the user can click. In PR 04 add the supervisor's
  `direct_agent` to `wire_depends` in `scripts/CONTRACT.md`, since the host proof reads the pins and the layout. Add
  R-2CQ24 to the supervisor's `direct_agent`, which creates the private folders and the record, and name Claude
  (Farhelm)'s own Node.js and Agent SDK in its manifest summary.
- `spec-lore/HISTORY.md`, dated when the maintainer answered: "(R-X654M, R-PKF9T, R-SJNQK, R-MXNY1, ‹new: Set up›, ‹new:
  network settings›) In plan `claude-automatic-setup` the maintainer approved one Set up click per host, after which
  that host downloads Farhelm's pinned Node.js and Claude Agent SDK and keeps them current. The click applies only to
  the connection the app showed, and is recorded on the host because it has to act when no helm is connected. The
  download uses the proxy and certificate settings of the user's login shell, which are never logged or shown." PR 04
  adds its own entry, since `spec-for check` refuses an ID that doesn't exist yet: "(R-AXJCJ, R-5HAG9, R-XAMK5, R-6W088,
  R-KT45S, ‹new: own copies›) In plan `claude-automatic-setup` the maintainer replaced the 2026-12-28 decision to leave
  Node.js and the Claude Agent SDK to the user. Farhelm runs its own pinned copies and no others, so nobody installs
  them by hand and every release knows which versions it runs. Farhelm ships neither. The user still installs Claude
  Code and signs in. Checking a host for an agent's request can repeat the download there before the user answers, if
  the user set that host up." PR 05 adds: "(R-AXJCJ, R-FYHV7, ‹new: setup card›) In plan `claude-automatic-setup` the
  maintainer chose that a session whose plain Restart or Replace was refused because its host isn't ready offers Set up
  itself, shows the progress and then offers a Restart button. It never restarts by itself." Each entry names the gaps
  the maintainer accepted in its rules. Keep the old entry.

**PR 04**

- **R-AXJCJ** (`CONTRACT/global.md`, maintainer). Current summary: "Standard operation never requires SSH or a separate
  command line except for transport, bringing up the helm's machine, recovery from below the upgrade floor and
  installing Node.js and the global npm Claude Agent SDK for experimental Claude (Farhelm). Farhelm installs neither.
  The launcher names the session host and missing prerequisites, offers platform-specific installer links and copyable
  commands and keeps the draft for retry." New: "Standard operation never requires SSH or a separate command line except
  for transport, bringing up the helm's machine and recovery from below the upgrade floor. For experimental Claude
  (Farhelm), one Set up click per host makes Farhelm download its own Node.js and Claude Agent SDK there. The launcher
  names the host, shows progress and failures and keeps the draft. The user installs Claude Code and signs in. Some
  hosts need a fix from a terminal first or can't be set up at all (accepted gaps in detail)." Current end of the
  detail: "For experimental Claude (Farhelm), the user installs Node.js and the Claude Agent SDK globally with npm on
  the session host. Farhelm installs neither. The launcher names the session host and offers installer links and
  copyable commands for the supported platform. Closing the instructions leaves the draft ready to retry." New, with the
  words about a session added in PR 05: "For experimental Claude (Farhelm), the launcher, and a session whose Restart or
  Replace was refused for it, offer Set up for the session host (‹new: Set up›, ‹new: own copies›). Closing the launcher
  doesn't stop the download, and nothing launches by itself when it finishes. Installing Claude Code and signing in stay
  the user's own steps. Accepted gaps: a host that can't reach nodejs.org and npm can't be set up. A Linux host without
  CA certificates, or whose C or C++ library is missing or too old for Node.js, needs the user to fix that first, which
  can take a terminal." In `enforced_by`, the new test that the draft survives setup replaces
  `claude_setup_keeps_the_launch_draft`.
- **R-5HAG9** (root `INTERNALS.md`, detail, maintainer, with R-AXJCJ). Current: "The session host supplies the runtime
  for each asset in R-QDBET. The desktop app never evaluates those assets." New: "Each asset in R-QDBET runs on the
  session host, and the desktop app never evaluates one. Pi and OMP run their reporters themselves. The Claude adapter
  runs on the Node.js that Farhelm downloaded to that host, which no Farhelm release contains (‹new: own copies›)."
- **‹new: Set up›, ‹new: setup request›, ‹new: status on the hosts list›** (from PR 03). Add the clauses held back
  there.
- **R-KT45S** (root `INTERNALS.md`, detail). Only brings its list in line with the approved ‹new: Set up›, which names
  this grant. After "… are in part `agent-cli-approvals`." add: "One more: checking a host for an agent's request to
  start Claude (Farhelm) can start a repeat download on that host before the user answers, if the user set it up (‹new:
  Set up›)."
- **New** ‹new: own copies› (`CONTRACT/harness-claude.md`, "Launch and credentials", maintainer). No current rule.
  Summary: "A new or restarted Claude (Farhelm) session runs exactly the Node.js and Claude Agent SDK versions its
  host's Farhelm release pins, from Farhelm's own folder, never another copy. Each archive must match the size and
  SHA-256 built into the release before it is unpacked. If the copies aren't ready, refuse before creating anything new
  or stopping anything, and say what to do. Nothing else uses them: Claude Code and its commands see the user's own
  `PATH`, Node.js and Node settings as if Farhelm's weren't there, except `NODE_OPTIONS`, which the Agent SDK withholds.
  Accepted gaps on downloading and checking are in detail." Detail: "A managed checkout allocated before the copies went
  missing keeps its session and folder (R-T6ZVQ). Fetch only the pinned HTTPS addresses and refuse redirects. Farhelm's
  Node.js ignores the user's Node settings, including those from login files and a launch wrapper. The Agent SDK itself
  withholds `NODE_OPTIONS` from Claude Code. Farhelm never adds its copies to `PATH`. A user who adds the folder gets
  what they asked for. Copies the user installed are neither used nor changed.

  A running session keeps the versions it started with through Farhelm updates. Only Restart or Replace moves it.
  Farhelm deletes a version only when this release doesn't pin it and no session may still be running it.

  Accepted gaps: a host prepared by hand under the earlier instructions needs one Set up click after the update that
  brings this. Until then Claude (Farhelm) can't start or Restart there, for agents too. If that host can't reach
  nodejs.org and npm, it can't be used for Claude (Farhelm) anymore, although the hand-installed copies worked. Running
  sessions carry on. After an update that pins new versions, a host that can't download them can't start or Restart
  Claude (Farhelm), although the previous versions are still there. Later launches check the files' sizes, not their
  contents, since only the same account can change them (R-0T985). A file that is damaged in place is found when it
  fails to load, and is then replaced. The checksums come from nodejs.org's and npm's own published metadata when the
  pins are chosen, without checking a vendor signature, so a vendor site compromised at that moment isn't detected."
  Leave the sentence on deleting out until PR 06 adds it. Pin this rule in the supervisor's `service`, the helm's
  `agent_requests`, the GUI's `launcher`, `crates/farhelm/src/agent`, `crates/farhelm/CONTRACT.md`, which holds the new
  internal command, and `crates/farhelm-common/CONTRACT.md`, which checks the archives' size and digest.
- **New** ‹new: setup card› (`CONTRACT/harness-claude.md`). No current rule. "Choosing Claude (Farhelm) on a supported
  local or SSH host that isn't ready shows a setup card under the agent choices in New, Clone, Replace with and Restart
  with…. Set up or Try again starts or joins the host's one download, which goes on if the launcher closes. Until the
  host is ready, Launch is unavailable with the reason and the draft stays. Setup never launches anything. While the
  status is unknown, show no card and let the host decide." Detail: "The card tells a first setup from an update, shows
  progress and, after a failure, the reason and what to do. Announce a change of state, never the progress numbers. It
  names the Claude Code version the host needs, signed in, and links to its installation guide. A launch refused because
  Claude Code is missing or too old shows that line beside the refusal.

  A click holds the launcher until its answer arrives, so a refusal is always seen. Set up and Try again are
  unavailable, with the reason, while Save as template is open or a picked template waits for the model list (R-4VP47),
  as in R-5BEXS. Show a refused click inside the card, where a failure's reason goes, and keep its button (a narrow
  exception to R-EZ7S8). While the status is unknown, show it alone in the card's place.

  A quick launch takes New's path and reveals New with the card (R-12PKE). If Allow Claude (Farhelm) is off too, give
  the setup reason first. Plain Restart and Replace are refused before anything stops." Pin it in the GUI's `launcher`,
  `launcher/launch`, `launcher/search`, `launcher/recents`, `launcher/model` and `templates`, which all hold still
  during the click.
- **The launcher's other holds.** These rules name only the two Restart setup saves as what freezes the form. Add the
  click to each, as "or a Claude (Farhelm) Set up click waiting for its answer (‹new: setup card›)", fitted to the
  sentence: R-B589R (`crates/gui/farhelm-gui/src/templates/INTERNALS.md`, summary and detail), R-Y78T9
  (`CONTRACT/templates-quick-launch.md`, detail), R-NJ651 (same file, summary and detail), R-A5CD9
  (`CONTRACT/checkouts.md`, detail), R-V6FWR (`crates/gui/farhelm-gui/src/launcher/launch/INTERNALS.md`, summary) and
  R-2456G (`CONTRACT/launch-agent-options.md`, summary and detail). The last two pause the YOLO banner.
- **R-RY5HT** (`crates/gui/farhelm-gui/src/store/CONTRACT.md`, detail). The summary stays. After "turning on lingering
  for a container host (R-8A4M7)," add "setting up Claude (Farhelm) on a host (‹new: Set up›),". "(tunnels, tabs, trash,
  lingering, warning dismissal)" becomes "(tunnels, tabs, trash, lingering, Claude (Farhelm) setup, warning dismissal)".
- **R-X6YMD** (`CONTRACT/hosts-supported-setup.md`, detail). The summary stays true of provisioning. Add: "Claude
  (Farhelm) needs more: Farhelm's Node.js needs macOS 13.5 or later. A setup that fails for that reason says so (‹new:
  own copies›)." The number follows the pinned Node.js.
- **R-8K281** (`crates/SHARED/agent-relay.md`, detail). After "The helm passes that on." add: "The helm answers with it
  too when it can't read whether a Claude (Farhelm) destination is ready (R-MGFDA). It has then shown no card and sent
  no start, so the same key stays usable."
- **R-B403W** (`crates/gui/farhelm-gui/src/store/CONTRACT.md`, detail). The closed list has no case for this. Add before
  the host row's line: "A Claude (Farhelm) Set up or Try again click whose answer is lost or passes the host reply bound
  says that the launcher will show whether setup started. The setup status pushed with the hosts list settles it (‹new:
  status on the hosts list›)."
- **New** ‹new: setup card focus› (`crates/gui/farhelm-gui/src/launcher/INTERNALS.md`). No current rule. "When an update
  takes away a control of the Claude (Farhelm) setup card, or the Installation guide link beside a refusal, name **More
  options**, or **Cancel** in Restart with…, for focus recovery (R-RW94D), as build rows do." Detail: "Setup can finish
  with focus on the card's link, and Launch becomes available in that same frame. The first update that removes the
  focused control names the fallback, also while another layer covers the launcher. A template applied since the card
  was drawn owns recovery (R-ESBSE)."
- **R-06JRG** (`CONTRACT/session-creation.md`). Current end of the summary: "Claude (Farhelm) looks for npm and Claude
  Code outside the project." New: "Claude (Farhelm)'s helper runs on Farhelm's own Node.js and Agent SDK. Claude Code is
  found outside the project." Current detail: "Claude (Farhelm) uses the wrapper's launch environment but looks for npm
  and Claude Code on absolute paths outside the project and uses the global SDK (R-A6JEC says what that means in home,
  where the user's own tools are)." New: "Claude (Farhelm) uses the wrapper's launch environment and looks for Claude
  Code on absolute paths outside the project (R-A6JEC says what that means in home, where the user's own tools are). Its
  helper is a deliberate exception. It runs on the Node.js and Agent SDK that Farhelm downloaded, without the user's
  Node settings. Farhelm passes those on to Claude Code unchanged, and the SDK withholds `NODE_OPTIONS` (‹new: own
  copies›)." Keep the sentence about the SSH endpoint.
- **R-WN0VK** (same file). Current summary: "Precondition failures (nonexistent directory, unknown template, unreachable
  host or failed Claude (Farhelm) readiness check in an existing folder) fail the create with a visible error and no
  session. Check under the authorized launch wrapper. For a fresh managed checkout check in the verified allocation
  before cloning, including on recovery. On failure keep the session and checkout (R-T6ZVQ)." New: "Precondition
  failures (nonexistent directory, unknown template, unreachable host, failed Claude (Farhelm) readiness check in an
  existing folder, or Farhelm's Node.js or Agent SDK not ready at the first attempt at a fresh managed checkout) fail
  the create with a visible error and no session. Check under the authorized launch wrapper. For a fresh managed
  checkout, refuse that first attempt before allocating anything. Check the rest in the verified allocation before
  cloning, and everything there on recovery. Once the folder is allocated, every failure keeps the session and checkout
  (R-T6ZVQ)." Current detail: "For a fresh managed checkout, run the same check in the verified allocation matching the
  preview before cloning, including on recovery." New: "For a fresh managed checkout, refuse a first attempt before
  allocating anything if Farhelm's Node.js or Agent SDK isn't ready on the host (‹new: own copies›). Run the remaining
  checks in the verified allocation matching the preview before cloning. On recovery run all of them there, and keep the
  session and checkout even if the copies went missing in between."
- **R-4YZGR** (same file). Current: "An agent launch without a wrapper and a legacy session keep direct exec. For an
  explicit OpenCode model the compiled program may be a fixed shell command that checks the target environment and execs
  OpenCode. It never interprets launch data as shell source." Add before the last sentence: "For Claude (Farhelm) the
  supervisor replaces the stored `node` word at launch with a step of Farhelm's own program that sets the user's Node
  settings aside and execs Farhelm's Node.js (R-9GVWJ)." "It never interprets" becomes "Neither interprets".
- **R-3XDE5** (`CONTRACT/sessions-restart.md`). Current summary: "Restart is offered only when Farhelm knows the agent
  type, has captured the conversation and can resume it; otherwise Restart is unavailable, …". Append: "Claude (Farhelm)
  keeps the offer while its host still needs Farhelm's Node.js and Agent SDK, and refuses Restart before anything stops
  (‹new: own copies›)." Add to the detail: "Claude (Farhelm) keeps its Restart offer while the host still needs
  Farhelm's Node.js and Agent SDK, because the conversation can still be resumed. Restart is then refused before
  anything stops and says what to do (‹new: own copies›)."
- **R-AP3N5** (`CONTRACT/settings-and-preferences.md`). Current detail: "The searchable **Claude (Farhelm)** page
  explains what to install on the session host and links to …". New: "The searchable **Claude (Farhelm)** page says that
  the launcher sets up Farhelm's own Node.js and Agent SDK on each host and that the user installs Claude Code there and
  signs in, and links to …". Searching for "Node.js" or "SDK" still finds it.
- **R-XAMK5** (same file, maintainer, with ‹new: Set up›). Current: "Folder trust and YOLO stay separate." New: "Folder
  trust, YOLO and setting up a host stay separate." Add to the detail: "Set up only downloads Farhelm's Node.js and
  Agent SDK to one host. It neither asks nor answers this question, and turning Claude (Farhelm) on downloads nothing by
  itself. Turning it off doesn't stop later downloads on a host that was set up (‹new: Set up›)."
- **R-QWGG7** (`CONTRACT/agent-cli-launch.md`). Add to the summary before "Approval grants none of these": "Also refuse
  before asking, and before recovering an approved checkout, unless the destination says Farhelm's Node.js and Agent SDK
  are ready there (‹new: own copies›)." Add to the detail: "Once those checks pass, and before a card, the grant that
  replaces one or a recovery that needs no new card, ask the destination whether Farhelm's Node.js and Agent SDK are
  ready there. If not, refuse and say what the user has to do, since an agent can't click Set up (‹new: Set up›). Say
  separately when the host couldn't be asked. The refusal leaves the key usable (R-9XRNS). The destination checks again
  at launch."
- **R-MGFDA** (`crates/farhelm-helm/src/sessions/CONTRACT.md`). Add to the summary after "including retries, Restart and
  Replace.": "Before an agent's card, the grant that skips it or recovery of an approved checkout, also require the
  destination to report Farhelm's Node.js and Agent SDK ready (‹new: own copies›)." Detail: "Ask on the connection the
  request will use (R-VRPSF). The user's own launches skip this check, and so does a retry of a managed checkout whose
  create already has an outcome (R-CZKAR). Any other keyed retry is checked first, even if its session exists, and can
  be repeated with the same key (R-9XRNS). The supervisor decides at launch."
- **R-KC3RE** (`crates/SHARED/agent-relay.md`). Current summary: "… acting agent verbs also pass user approval and, for
  create/clone/spawn/replace, the YOLO rule." New: "… acting agent verbs also pass user approval, for
  create/clone/spawn/replace the YOLO rule, and for any start of Claude (Farhelm) a check that the destination is ready
  (R-MGFDA)." Add to the detail: "A request that starts Claude (Farhelm), restart included, is also refused unless the
  destination reports Farhelm's Node.js and Agent SDK ready (R-MGFDA)."
- **R-YFS7C** (`crates/farhelm-helm/CONTRACT.md`, detail). The list has no entry for this. Add: "The markers that Claude
  Code is missing or too old, and that Farhelm's Node.js and Agent SDK aren't ready, come only from the supervisor's
  typed refusal kinds, and only on its reply to a Claude (Farhelm) create, Restart or Replace. In a Replace the helm
  composes, that is the create, never the Delete. On any other reply the kinds carry no marker." The closing sentence
  stays true.
- **New** ‹new: Claude Code refusal kind› (`crates/farhelm-proto/CONTRACT.md`). No current rule. "A dedicated
  `ErrorKind` marks a Claude (Farhelm) create, Restart or Replace refused because Claude Code on the host is missing or
  older than the minimum. The helm maps it to HTTP 409 with the supervisor's text and its own marker for the app. An
  agent gets the same text as a `Conflict`." Detail: "No other Claude (Farhelm) refusal uses this kind. The text names
  the minimum. The launcher shows which Claude Code the host needs on the marker, never on words in a message (R-4NHYT).
  A refused keyed create stores it as an ordinary conflict, since only agents and the command line send keys (R-2DHS2)
  and they get a `Conflict` either way."
- **New** ‹new: not ready refusal kind› (`crates/farhelm-proto/CONTRACT.md`). No current rule. "A dedicated `ErrorKind`
  marks a Claude (Farhelm) create, Restart or Replace refused because Farhelm's Node.js and Agent SDK aren't ready on
  the host. The helm maps it to HTTP 409 with the supervisor's text and its own marker for the app. An agent gets the
  same text as a `Conflict`." Detail: "Use it exactly when the supervisor's own setup status isn't ready at that moment.
  The supervisor's text points at the launcher, since it can't tell a plain Replace from a new session. The app shows
  the setup card in the session on the marker, never on words in a message (R-4NHYT), and words the pointer to the
  session itself. A refused keyed create stores it as an ordinary conflict, since only agents and the command line send
  keys (R-2DHS2) and they get a `Conflict` either way."
- **R-9GVWJ** (`crates/farhelm-supervisor/src/launch/CONTRACT.md`). Its sentence on Bash stays true. Current detail:
  "Only the supervisor fills that final argument with the absolute path of the private versioned adapter." Add: "It also
  replaces the `node` after the wrapper, found by position, with the supervisor's own program (the versioned one in the
  Mac app's layout, R-08R88) and an internal command that gets the absolute path of Farhelm's Node.js. That command
  drops inherited `FARHELM_USER_` variables, moves the user's Node settings to that prefix and execs Node.js. It prints
  nothing, reads no input and runs for readiness and launch alike. The stored command keeps the word `node`. The
  settings' values never enter arguments, launch records or logs. Refuse the launch if Farhelm's copies aren't
  installed.

  Accepted gap: nothing holds that program while a launch wrapper is still waiting to run it. If an update removes it or
  puts another build in its place, the session can fail to start, visibly. Starting it again works. A build that changes
  the command's arguments or the prefix gives the command a new name, so an older launch fails instead of starting with
  the wrong settings."
- **R-08R88** (`crates/farhelm-supervisor/src/installation/CONTRACT.md`, detail). After the first sentence add: "So is
  the step after a launch wrapper that starts Claude (Farhelm)'s Node.js (R-9GVWJ), because the forwarder could start
  another version than the one that composed the launch."
- **R-ND8DR** (same file). Current summary: "Everything a session keeps beyond its supervisor's life (hook command
  lines, reporter variables, the first `PATH` entry) names the forwarder." Add: "The step that starts Claude (Farhelm)'s
  Node.js doesn't (R-08R88)." Add the same sentence to the detail.
- **R-BBM85** (same file). Current summary: "Accepted: a terminal not yet `held` at the stop, or whose keeper dies
  before the shim locks, is unprotected; …". New: "Accepted: a terminal not yet `held` at the stop, one whose keeper
  dies before the shim locks, or a Claude (Farhelm) launch between the shim's exec and Farhelm's own step (R-9GVWJ), is
  unprotected; …". Add to the detail: "A Claude (Farhelm) launch is unprotected once more after the shim. The shim's
  lock ends when it execs the wrapper or Farhelm's own step (R-9GVWJ), and that step takes its own lock when it starts.
  A wrapper that waits makes this longer. The outcome is the same." Update "What stays open, by design" in the docs of
  `session_hold.rs`.
- **R-8373X** (`SHARED/running-sessions.md`). Current summary: "… runs the new shim against the old supervisor's launch
  description; this window is not covered (accepted gap)." New: "… runs the new shim against the old supervisor's launch
  description, and a Claude (Farhelm) launch still in its wrapper at the rename runs the new binary's step with the old
  arguments (R-9GVWJ); these windows are not covered (accepted gap)." In the detail, "This file does not cover that
  window." becomes "A Claude (Farhelm) launch still in its wrapper at the rename runs the new binary's step with the
  arguments the old supervisor composed. If that fails, it fails visibly, and starting it again works (R-9GVWJ). This
  file covers neither window."
- **R-TP897** (same file). The summary stays true. Add to the detail after "keep direct exec (no `bash -c`).": "An
  unwrapped Claude (Farhelm) launch does too. The shim execs Farhelm's own step, which execs Node.js (R-9GVWJ), with no
  shell between them."
- **R-EMBB6** (same file). Current summary: "The environment a launch sets (every `FARHELM_*` variable and the `farhelm`
  directory first on PATH) keeps its names, …". New: "The environment a launch sets (every `FARHELM_*` variable except
  the `FARHELM_USER_` ones of a single launch, and the `farhelm` directory first on PATH) keeps its names, …". Current
  end of the detail: "and so does any `FARHELM_*` variable a launch sets later." Add: "The exception is the
  `FARHELM_USER_` names that carry the user's Node settings from one launch step to the adapter it starts (R-9GVWJ).
  That adapter is their only reader, and Claude Code never sees them. A change to them gives the step a new name."
- **R-T1NJW** (`crates/farhelm-helm/src/launches/INTERNALS.md`). Current: "Only the supervisor fills the single adapter
  argument." New: "Only the supervisor fills the single adapter argument and replaces the `node` word (R-9GVWJ)."
- **R-CDEEH** (`crates/farhelm-proto/src/launch/CONTRACT.md`, detail). After "The command alone cannot establish what
  the supervisor will ask the SDK to do." add: "The `node` in that command stands for Farhelm's own Node.js. The
  supervisor replaces it by position and never looks it up." Fix the docs of `claude_adapter_command` the same way.
- **R-7PZ55** (`crates/farhelm-supervisor/src/agent_kind/INTERNALS.md`, detail). After "Its final argument is the host's
  slot (R-CDEEH)." add: "The supervisor replaces its `node` word by position, never by searching for the word
  (R-9GVWJ)."
- **R-TA0BV** (`crates/farhelm-supervisor/src/agent_kind/CONTRACT.md`, detail). Current: "Use claude-v3.mjs for new
  launches and preserve claude-v1.mjs and claude-v2.mjs for running sessions." New: "Use claude-v4.mjs for new launches
  and preserve claude-v1.mjs, claude-v2.mjs and claude-v3.mjs for running sessions." After "(R-A2BX8)." add: "The
  Node.js and Agent SDK folders beside these files aren't frozen assets. Don't keep them for every shipped version." PR
  06 appends a pointer to their deletion rule. Give version 4 golden fixtures of its commands and frames, as version 1
  has. Record the change in that module's history file as version 2's was.
- **R-A2BX8** (`SHARED/running-sessions.md`, detail). After "Version 3 keeps both with `v: 3` and adds the message when
  a hook blocks a prompt (R-S4ME6)." add: "Version 4 keeps these with `v: 4`. In readiness and the live process the
  supervisor names the Agent SDK folder, the exact Node.js and SDK versions and the minimum Claude Code version. Judge a
  running version 4 session by the versions in its checkpoint, never by this build's pins." Add to the list after the
  launch environment: "The internal command that starts Claude (Farhelm)'s Node.js is not part of this surface. A launch
  still in its wrapper during an update is an accepted gap (R-9GVWJ)."
- **R-KGEXY** (same file). Current list: "(hook program, reporter variables, PATH entry, `-e` asset, Claude adapter,
  supervisor socket)". New: "(hook program, reporter variables, PATH entry, `-e` asset, Claude adapter, Farhelm's own
  Node.js and Agent SDK, supervisor socket)". The summary's "nothing may move or remove one while a session can reach
  it" gains ", except that a checked copy of the same version may replace a damaged Node.js or Agent SDK file in one
  step (accepted launch windows in detail)". Extend the detail's list too, and add: "A damaged file of Farhelm's Node.js
  or Agent SDK may be replaced while a session holds it, but only by renaming a checked file of the same version over
  it, so the path never stops working. A launch whose wrapper hasn't handed over yet is an accepted gap (R-9GVWJ), as
  are the windows in R-BBM85 and R-8373X."
- **R-6W088** (same file, maintainer, with ‹new: own copies›). Current summary sentence: "Old Grok Restart also requires
  proof of compatibility (R-SMPC8)." Add after it: "Restart of a Claude (Farhelm) session on adapters 1 to 3 requires
  Farhelm's own Node.js and Agent SDK on its host (‹new: own copies›)." Add to the detail: "Claude (Farhelm) sessions
  from before adapter 4 used the Node.js and Agent SDK the user had installed. Their stored command is still accepted,
  but Restart starts adapter 4 and is refused, before anything stops, until the host is set up."
- **R-J5SR4** (`CONTRACT/agent-integration.md`). Current summary: "An agent harness version is supported until a newer
  release has been out for two weeks. Grok Build 1.x is excluded." Add: "Claude (Farhelm) supports Claude Code from the
  minimum its release names (‹new: release pins›)." Add to the detail: "Its Agent SDK follows Anthropic's stable
  channel, which can trail the latest release by more than two weeks. So its oldest supported Claude Code is a chosen
  and tested version, not this window."
- **R-A6JEC** (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`). Current summary: "Check Node, the global SDK,
  executable and resume target through the wrapped adapter without opening a Query." New: "Check Farhelm's own Node.js
  and SDK, the executable and the resume target …". Current detail: "Require stable releases of Node.js from 20, the
  Agent SDK from 0.3.354 and Claude Code from 2.1.354. Resolve the global npm root and installed CLI outside the project
  in the wrapper's environment. Never use a project package as a fallback." New: "Require exactly the Node.js and Agent
  SDK versions this release pins, from Farhelm's own folder, and a stable Claude Code release from the pinned minimum.
  Never fall back to another copy. If the helper doesn't answer, or says that the Agent SDK can't be read or loaded or
  has another version, compare the installed files with the pinned SHA-256 before refusing, outside the wrapper and the
  readiness deadline and for a few seconds at most. A mismatch means that the version is damaged and has to be replaced.
  Otherwise the wrapper or the host is the cause, so leave the host ready and refuse the launch with the reason. Resolve
  the installed CLI outside the project in the wrapper's environment. Farhelm's own folder never counts as the
  project's, even below the session's folder. Judge an adopted session on adapter 4 or later by the versions in its
  checkpoint (R-AE47K), and one on adapters 1 to 3 by the checks it started with (a stable Agent SDK from 0.3.354 and
  Claude Code from 2.1.354)."
- **R-AE47K** (same file). Current summary: "Write format 18. It adds steers Codex accepted …". New: "Format 18 adds
  steers Codex accepted …", and after the format 18 sentences: "Write format N. It adds the Node.js version, Agent SDK
  version and folder and minimum Claude Code version of a Claude session. Require all four on adapter 4 or later. Refuse
  them under earlier headers, on adapters 1 to 3 and in other drivers." N is the next free number. In the detail, "This
  build writes format 18. It keeps each steer" becomes "Format 18 keeps each steer". Add: "This build writes format N.
  An adopting supervisor uses its four values in place of its own pins, even halfway through opening. Refuse the
  checkpoint if one is missing, a version isn't three plain numbers or the folder isn't an absolute path. Never build a
  path to delete from them." Add golden blobs for N and change none that exist.
- **R-KJKNC** (same file, detail). Current: "Require format 17 or later for version 2 and its context state, and format
  18 or later for version 3." New: "Require format 17 or later for version 2 and its context state, format 18 or later
  for version 3 and format N or later for version 4. Version 4 compares the live Claude Code with the minimum and the
  live Agent SDK with the exact version the supervisor names, not with versions fixed in the adapter. Every other
  condition for the summary and Compact stays."
- **New** ‹new: protocol floor› (`crates/farhelm-proto/CONTRACT.md`, like R-V2WEV, with the protocol number). No current
  rule. "The hello rejects a supervisor older than this PR's protocol, which would start Claude (Farhelm) with the
  user's own Node.js and Agent SDK."
- **Routing** (`CONTRACT/index.md`, trigger `running-sessions`): add `USER_[A-Z_]+` to the `FARHELM_(…)` pattern and the
  new command's name to the `internal (…)` pattern.

**PR 05**

- **‹new: setup card›** (from PR 04). Add to the detail, after the paragraph on a quick launch: "After a plain Restart
  or Replace, alone or in a bulk action, that is refused for this within the host reply bound, the open session shows
  the same card in place of its outcome line, on the refusal's marker and never on its words (R-4NHYT). The card keeps
  what that line would add, such as a skipped bulk action. It follows the host's pushed status. When the host is ready
  it offers the refused action again, as an ordinary press with its ordinary questions, and never repeats it by itself.
  Dismissing it leaves the download running. The sidebar row shows one line without progress. A later refusal goes to
  Notifications without a card and points at the launcher (R-W9SPS). After a refused Restart with… or Replace with… only
  the launcher shows the card, and keeps the edits. The session shows the ordinary refusal, since a plain Restart or
  Replace would drop them.

  Set up and Try again for one host are one operation wherever they show, so they are busy together (R-KJ5VF). Only a
  click in the launcher holds the launcher. A refused click shows on the card that was clicked." Pin the rule in the
  GUI's `session_list`, `session_pane` and `store` too, and ‹new: Set up› in `session_list`.
- **R-FYHV7** (`CONTRACT/sessions-lifecycle.md`, detail). No sentence covers this. Add after the paragraph on
  dismissing: "After a plain Restart or Replace refused within the host reply bound because Claude (Farhelm) isn't ready
  on the host, the open session shows its setup card in place of the line, under the same rules (‹new: setup card›). A
  later refusal goes to the bell like any other (R-W9SPS) and points at the launcher."
- **R-08Z5Q** (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`, detail). In "recovery and unavailable cards,
  post-Stop recovery and Delete shortcut share the decision", add "the Claude (Farhelm) setup card (‹new: setup card›)"
  after "post-Stop recovery".
- **R-B403W** (PR 04's line). "says that the launcher will show whether setup started" becomes "says that the launcher,
  or the session's card, will show whether setup started".
- **R-AXJCJ** (PR 04's detail, maintainer). "the launcher offers Set up for the session host" becomes "the launcher, and
  a session whose Restart or Replace was refused for it, offer Set up for the session host".

**PR 06**

- **‹new: own copies›** (from PR 04, maintainer). Add the approved sentence on deleting after "Only Restart or Replace
  moves it.", ending in a pointer to ‹new: deleting unused versions›.
- **R-TA0BV** (PR 04's detail). "Don't keep them for every shipped version." becomes "Don't keep them for every shipped
  version (‹new: deleting unused versions›)."

- **New** ‹new: deleting unused versions› (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`). No current rule.
  "At the moments in detail, delete each of Farhelm's Node.js or Agent SDK versions that this release doesn't pin and no
  session whose agent may still run uses. Delete nothing while any Claude (Farhelm) session's versions are unknown."
  Detail: "A live launch or agent host that might be Claude (Farhelm) but has no readable row or record counts as
  unknown. Sessions on adapters 1 to 3 use none and hold nothing back. Take a session's versions from the supervisor's
  own runtime, never from a second connection to its host (R-K6QFQ). If Restart or Replace couldn't stop the old agent's
  host, or can still be undone, the old agent's versions stay in use until a later stop, the confirmed new agent or a
  supervisor restart settles it. A launch whose outcome this supervisor hasn't confirmed counts as unknown, whatever
  agent its row names. Never run the check before the supervisor holds the state directory and has finished adopting its
  sessions. Check after a successful download, when an agent ends while this supervisor runs, and after Restart, Replace
  or Delete stopped one. Starting the supervisor and adopting its sessions never runs the check (R-7NVTN). Touch only
  folders named `node-<version>` and `sdk-<version>`. Log a failed deletion and try again at the next check."

**Documents that go with them:** `docs/install_uninstall.md` (R-GD5AH, R-C7RX7): the list of what uninstall leaves ends
"… cached payloads, and the Node.js and Claude Agent SDK that Farhelm downloaded for Claude (Farhelm) remain." (PR 03).
Check `enforced_by` lines that name a renamed or moved test, R-Q86B5's and R-9GVWJ's among them. Run
`python3 -B scripts/spec-for check` in every PR.

### Concern answers

- Supervisor wire (R-3BX7G): yes. A new request, a typed refusal, a hosts field and two protocol bumps. Read:
  `crates/farhelm-proto` and its launch module, the agent relay contract and durability-and-upgrades. The direct-agent
  stream, the grid stream and stored launches don't change. No older pair talks, since the hello refuses it.
- Running hosts (R-6D400): only through the checkpoint. Read: `crates/agent-host/CONTRACT.md`,
  `crates/terminal-host/SPEC.md` and the supervisor's `hosts`. To the agent host a checkpoint is an opaque blob
  (R-02TNB), and it runs the argument list it is given (R-ZS64S), absolute path first (R-B3W16). No frame, tag or
  snapshot changes.
- Persisted state (R-ZM4W8): yes. The setup record, the version folders, one staging folder (R-A9FF3) and a new
  checkpoint format (R-AE47K). No schema step: the stored refusal keeps an existing word (R-DEZFA). An older build
  ignores the files and refuses the checkpoint. Golden blobs are added and none changes.
- Running sessions (R-QMPWJ): yes. v1 to v3 sessions keep their helper and the user's own Node.js and SDK, and nothing
  they hold moves (R-A2BX8, R-KGEXY, R-TA0BV). Restart moves them to v4, and is refused before anything stops if the
  host isn't set up.
- Release site, installer, updater, Mac bundle (R-RDJKN, R-C5698): no. Uninstall keeps the new folder with the rest of
  the state, and its document says so in PR 03.
- What agents are taught: one new and two extended sentences in the instructions, and the refusals. No new verb or flag.
- Outbound connection, trust, destructive action, credentials: the two download sites (R-X654M), the Set up consent,
  reading proxy settings that can hold a password (‹new: network settings›), a repeat download that an agent's check can
  start on another host the user set up (R-KT45S), and deletion of Farhelm's own unused versions. No credential is
  stored, and proxy values are never logged.
- Per-harness branches: one exhaustive question on the harness (R-48XTJ).
- Short UI operations: the click is short and holds the launcher until its bounded answer, so nothing overlaps with it
  there. In a session only that host's setup buttons wait, since the click doesn't touch the session. The download it
  starts takes minutes and isn't modal. "What the user sees" names what may overlap with it.

## Release note

No release note needed.
