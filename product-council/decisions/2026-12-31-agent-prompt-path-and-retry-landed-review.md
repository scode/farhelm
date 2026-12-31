# Leftovers from documenting prompt file paths and lost-reply retries

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of agent-prompt-path-and-retry
- Commit: 6f9eeb97b4edaed58d427e797ed1a08e5be6ccb7
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

After clarifying Farhelm's written rules for local prompt file paths and lost-connection retries in the `farhelm agent`
CLI (including confirming a narrow Unix exception to Farhelm's general rule refusing non-UTF-8 paths), two questions
remained:

- **Q1 (Tailscale path check):** Because that general path rule was reviewed, a separate path check in Tailscale
  discovery came up: on Unix, when Farhelm searches for the Tailscale executable, it can run a local status check with
  an executable whose folder name isn't valid text before rejecting that path if userspace networking needs an SSH proxy
  (and in ordinary networking mode it lets the connection succeed). Should Farhelm refuse such a path up front, or leave
  Tailscale discovery as it is?
- **Q2 (Anything else):** Does anything else from this documentation change need follow-up, such as remaining written
  claims in Farhelm's internal rules and code comments that still overstate what a lost-connection error (timeout versus
  unavailable) proves, or adding a dedicated automated test for unusual prompt filenames?

## As the user

- **Q1:** Ordinary Tailscale installs live in standard folders whose names are valid text. If someone on Linux somehow
  put the Tailscale executable in a folder with unreadable bytes in its name, ordinary Tailscale connections work today,
  and userspace networking already gives a clear error about the path without harming anything by checking local status
  first. Refusing earlier would break working connections for no practical benefit.
- **Q2:** The errors returned by `farhelm agent` commands (launching sessions, opening links, or sending blocked alerts)
  after a lost connection are already accurate, and passing a prompt file with an unusual Unix name already works.
  However, leaving contradictory written claims in Farhelm's own rules and definitions risks a future change introducing
  unsafe automatic retries or wrong guidance after a dropped connection.

## Decision

- **Q1 — Confident:** Leave Tailscale discovery as is, with no follow-up. Working ordinary-mode connections keep working
  and userspace mode keeps refusing paths it cannot pass to SSH.
  - _Limits:_ In userspace mode, a Tailscale executable in a folder with invalid text bytes is refused after checking
    status, while ordinary mode succeeds. This is avoidable (either by building the SSH command from raw bytes or by
    refusing earlier) and small because real installations do not live in such folders.
- **Q2 — Confident:** Make a direct documentation-only fix now to correct the remaining written claims in Farhelm's
  internal rules and code comments that say a timeout proves delivery or that an unavailable error proves nothing
  happened. Leave all app and CLI behavior unchanged, and leave a dedicated unusual-filename test for later.
  - _Limits:_ A lost launch reply still requires checking the session list before retrying (necessary, because no reply
    arrived). Retrying a link or blocked alert after a dropped connection can still open a second page or send a second
    alert, and file errors replace unreadable filename bytes with a placeholder character so two distinct unusual
    filenames can look the same in an error message; both are avoidable, already accepted, and small.

## Why

- **Q1:** `find_program` and `status_command` in `crates/farhelm-helm/src/ssh/tailscale.rs` execute the exact native
  `OsStr` path without lossy conversion, meeting the safety goal of `R-039HR`. Refusing up front would break working
  TUN-mode connections for an ultra-rare setup and create a refuse-versus-skip clash with
  `crates/farhelm-supervisor/src/scope.rs`.
- **Q2:** While user-visible error messages are accurate, `crates/SHARED/agent-relay.md` under `R-66SF7` (and `R-MBTTZ`)
  still says `Timeout` means "delivered, outcome unknown" and `Unavailable` means "never delivered, retry freely",
  directly contradicting `R-56C4C` and `R-8K281` in the same file; the same stale wording appears on
  `ErrorKind::Timeout`, `ControlMsg::AgentRequest`, `agent_relay.rs`, and `agent_requests.rs`. Fixing those text claims
  together is small and zero-risk. Adding a separate non-UTF-8 `--prompt-file` test can wait because `main.rs` passes
  `Option<PathBuf>` straight to `File::open`.

## Where the members differed

- **Q1:** In Round 1, A and C chose to leave Tailscale discovery as is, while B preferred refusing non-UTF-8 paths up
  front for cross-mode consistency with `R-039HR`. In Round 2, B moved to A after weighing that refusing earlier breaks
  working TUN-mode setups without helping anyone. Best argument against leaving it: the literal summary of `R-039HR`
  still reads as refusing non-UTF-8 paths everywhere except `--prompt-file`.
- **Q2:** In Round 1, A and C chose to do nothing because they believed the governing spec was already consistent and
  only code comments were stale; B caught that `R-66SF7` in `crates/SHARED/agent-relay.md` still contained the
  overstated claims. After verification, A and C both moved to C in Round 2. Best argument against fixing now:
  user-visible behavior is already right, though fixing contradictory spec text is standard and cheap.

## Members' answers

### Q1: A, first answer

#### As the user

I run Farhelm on Linux and connect to a machine over Tailscale. For this to come up, my `tailscale` command would have
to sit in a folder whose name contains bytes that aren't valid text. Normal installs use folders like `/usr/bin`, and I
can't picture a realistic setup that does otherwise.

If I did have one, I'd want the connection to work. In Tailscale's ordinary mode it does. In its userspace mode I'd get
an error saying the path must be UTF-8. I wouldn't care that Farhelm asked Tailscale for its status first, because that
changes nothing.

#### Decision

Leave it alone. The connection keeps working where it works today, and gives an error where it can't.

#### Why

- **The early status check is harmless.** It only reads status, and it's the same check Farhelm runs on every Tailscale
  connection. Running it before refusing costs the user nothing.
- **Refusing earlier would make things worse.** Ordinary mode never puts the path into a text command. Farhelm runs the
  exact file it found, so B or C would break a working connection only for consistency.
- **The path rule's purpose is met.** It exists so that Farhelm never turns one path into another. Nothing is converted
  here, and the userspace case is refused rather than guessed at. The maintainer accepted the same reasoning for prompt
  files.
- **It's rare and has small consequences.** It doesn't justify a plan, or another written exception.

#### What the user would still run into

In userspace mode, such a path is refused. Nothing fundamental requires that, since Farhelm could pass the raw bytes to
SSH. Removing it would mean building that command from bytes instead of text. A typical user won't meet it, and moving
or linking the executable avoids it.

#### Doubts

The general rule's summary, read literally, still says to refuse this path. An agent could later "fix" it and break
ordinary mode. That's unlikely enough to leave.

Option: A Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

I still can't picture this happening to someone doing real work. Tailscale's installers put it in ordinary folders. If
mine somehow sat in a folder whose name isn't valid text, connecting would work in Tailscale's usual mode. In its
userspace mode I'd get an error about the path. An update that also broke the usual mode would annoy me, and the brief
status check before the error wouldn't.

#### Decision

Leave it alone. Connections that work today keep working, and the case that can't work still gives an error.

#### Why

- **An earlier refusal takes something away.** It would swap a difference between modes that almost nobody could meet
  for a failure in both.
- **Nothing unsafe happens.** Farhelm runs exactly the program it found, never converts its path, and only reads status.
  The userspace case is refused before the path goes into an SSH command.
- **It isn't quite decision-free.** Farhelm's similar search for system programs skips such folders and keeps looking,
  while B would stop with an error. Someone would have to choose, and add a test, for a case with no known users.

#### What the user would still run into

With such a path, userspace mode refuses to connect. Nothing fundamental requires that. Removing it would mean passing
the path to SSH as raw bytes. A typical user won't meet it, and linking the program from an ordinary folder avoids it.

#### Doubts

The maintainer wants the written rules and the app to agree, and the path rule's summary says to refuse such paths. Its
detailed list doesn't mention programs like Tailscale, so I don't read this as a clear contradiction. If the maintainer
does, skipping such folders, as the similar search does, would be the smallest fix.

#### What changed

My answer didn't. B's best point is that the same installation works in one mode and fails in the other. That would
matter if people had such installations, but B's fix makes both modes fail. C's point about the other program search
showed me that the fix involves a choice.

Option: A Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I have Tailscale installed in an unusually named directory on Linux. Farhelm connects successfully until I switch
Tailscale networking modes. Then it refuses to connect because of the executable’s path, even though the same
installation still works from my terminal. I’d want an error that identifies the offending path and explains how to fix
it.

#### Decision

Refuse the selected Tailscale executable before running it if its path isn't valid UTF-8. Identify the path as clearly
as possible and suggest making Tailscale available from a UTF-8 directory.

#### Why

This is an unusually narrow problem. An unrelated directory with an unusual name on PATH doesn't trigger it. That
directory must supply the selected executable.

Nevertheless, the fix is straightforward. Discovery already selects one executable and makes its path absolute. Check
that result once, before requesting status, preserving the existing search order. Don't silently substitute another
installation.

The maintainer explicitly retained the general refusal when approving the prompt-file exception. Unlike a locally read
prompt file, the Tailscale executable can also become part of an SSH command. Applying the same selection rule across
networking modes avoids a surprising difference without adding state or changing the connection machinery. A separate
plan seems disproportionate.

#### What the user would still run into

Someone whose installation currently works in ordinary networking mode would need to expose the executable through a
UTF-8 path. Supporting arbitrary Unix names throughout the SSH proxy command would remove that restriction, but the
affected setup is exceptionally narrow and the maintainer has already chosen a general path policy.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q1: B, final answer

#### As the user

I connect to a Linux machine over Tailscale. For this problem to arise, my local Tailscale executable would have to live
in a directory whose name contains invalid UTF-8 bytes. I can't think of a common installation that produces this
situation.

If I did have that setup, I'd want my working connection to keep working. I wouldn't mind Farhelm checking Tailscale's
status before discovering that it couldn't connect in userspace mode.

#### Decision

Leave Tailscale discovery as it is. Preserve working connections and retain the existing refusal when userspace
networking requires a UTF-8 path.

#### Why

Ordinary networking runs the exact executable Farhelm found. There is no substitution of another filename, and the local
status query is read-only. Userspace networking already refuses the path before constructing the SSH proxy command.

The general path rule explicitly requires refusal, so this remains a genuine discrepancy. But enforcing it here would
break a working configuration without preventing an incorrect file selection or improving what happens in userspace
mode. The circumstances are too unusual to justify a separate follow-up.

#### What the user would still run into

Changing networking modes could make a previously working connection fail. Supporting the unusual path in both modes
would require preserving its bytes through SSH proxy construction. A typical installation won't encounter this
restriction, and making the executable available through a UTF-8 path avoids it.

#### Doubts

The discrepancy with the general rule could lead to an unnecessary refusal during future maintenance.

#### What changed

A's strongest point was that my proposed consistency fix would eliminate the difference by making both modes fail. I
gave too much weight to the simplicity of implementing that change and too little to whether anyone would benefit from
it.

Option: A Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I can't picture a realistic situation where this happens. Tailscale is installed by system packages, Homebrew, or the
Mac app, not inside a folder with invalid text bytes in its name. Even if I somehow put `tailscale` in such a folder on
Linux, ordinary Tailscale connections would simply work. In userspace networking mode, connecting would fail with a
clear error saying the Tailscale path must be valid UTF-8, and I wouldn't notice or care that Farhelm checked local
Tailscale status first.

#### Decision

Leave Tailscale discovery as it is, with no follow-up work.

#### Why

No user benefits from changing this. `find_program` and `status_command` in `crates/farhelm-helm/src/ssh/tailscale.rs`
run the exact native path without lossy conversion, so the core safety goal of `R-039HR` is intact. Refusing up front
would only break a hypothetical working TUN-mode setup for zero safety gain. In userspace mode, `status --json` is a
read-only local query, and `proxy_option` already refuses non-UTF-8 paths before constructing OpenSSH's `ProxyCommand`.

A change also isn't decision-free: `crates/farhelm-supervisor/src/scope.rs` skips non-UTF-8 `PATH` entries rather than
failing so an odd entry cannot shadow `/usr/bin`. Investing in an ultra-rare, harmless inconsistency isn't worth the
churn.

#### What the user would still run into

With `tailscale` in a non-UTF-8 Unix folder, ordinary mode succeeds while userspace mode checks local status before
refusing the path. Checking UTF-8 during discovery would remove that difference (userspace mode's refusal itself stems
from OpenSSH's text proxy option), but a typical user will never hit it.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q1: C, final answer

#### As the user

I can't picture a realistic situation where this happens. Tailscale is installed by system packages, Homebrew, or the
Mac app, not inside a folder with invalid text bytes in its name. Even if I somehow put `tailscale` in such a folder on
Linux, ordinary Tailscale connections would work. In userspace mode, connecting would fail with a clear error saying the
Tailscale path must be valid UTF-8, and I wouldn't care that Farhelm checked local Tailscale status first.

#### Decision

Leave Tailscale discovery as it is, with no follow-up work.

#### Why

Member B's fix would break a hypothetical working Linux TUN-mode connection solely to make it fail consistently with
userspace mode. Today, `find_program` and `status_command` in `crates/farhelm-helm/src/ssh/tailscale.rs` pass the exact
native path without lossy conversion, honoring `R-039HR`'s core safety goal. In userspace mode, `status --json` is
read-only and `proxy_option` already refuses non-UTF-8 paths before building `ProxyCommand`.

Refusing the first match in `find_program` also conflicts with the maintainer's 2026-10-01 precedent in
`crates/farhelm-supervisor/src/scope.rs`, which skips non-UTF-8 `PATH` entries so an odd entry cannot shadow `/usr/bin`.
Investing in an ultra-rare, harmless case isn't worth the churn.

#### What the user would still run into

With `tailscale` in a non-UTF-8 Unix folder, ordinary mode succeeds while userspace mode checks status before refusing
the path. Either checking UTF-8 up front or building SSH options from raw bytes would remove that difference, but a
typical user will never hit it.

#### Doubts

None.

#### What changed

Nothing changed; I hold Option A. Member B's best argument—consistency across modes and literal alignment with
`R-039HR`—breaks the only working mode for a near-impossible setup and introduces a refuse-versus-skip clash with
`scope.rs`.

Option: A Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I pass a prompt file and its text gets sent. If the connection drops while my agent is launching a session, the agent is
told that the outcome is unknown and to check before retrying. If it was opening a page or sending an alert, it's told
to reconnect and try again, so I might get a second tab or alert. I'd shrug at that. Nothing in this change altered what
I see, and nothing seems to be missing.

#### Decision

Nothing else needs to happen. The commands already behave as the corrected rules describe.

#### Why

- **The comments don't affect users.** Some notes in the code still say that a timeout proves delivery, or that
  "unavailable" proves nothing happened. I checked them and they are wrong. The messages people and agents receive are
  right, and so are the written rules that govern changes. The code beside those notes also handles the cases correctly.
  They can be fixed when someone next changes that code.
- **A test for unusual file names adds little.** The command takes the path in its original form and opens it directly,
  with no conversion step that could go wrong. The rule now records the exception, which was the main protection against
  someone removing it by mistake.
- **This was itself a follow-up.** Leftovers of a leftover should clear a higher bar, and these don't.

#### What the user would still run into

- After a lost reply, they may have to check whether a launch happened. That is necessary, because Farhelm can't know.
- A retried link or alert can appear twice, and the dropped-connection message doesn't warn about it. Adding a warning
  would mean tracking those requests separately. The maintainer has already accepted this, and it wouldn't bother a
  typical user.

#### Doubts

The wrong description of the two error kinds sits where they are defined, so someone adding a new command could rely on
it. Correcting only the comments would be a reasonable small change, but the governing rules make a mistake unlikely.

Option: A Confidence: confident Limits: small

### Q2: A, final answer

#### As the user

I ask an agent to start a session and the connection drops. The agent is told that the outcome is unknown and to check
first, which is what I'd want. I'd see nothing wrong today. I'd only be affected if a later update followed a wrong
description and started retrying things that may already have happened, leaving me with two sessions.

#### Decision

Correct the remaining written claims about what a lost reply proves. The app and its messages stay the same. Don't add
the file name test.

#### Why

- **A governing rule is still wrong.** The rule on lost connections (R-66SF7) says a timeout means "delivered" and
  "unavailable" means "never delivered, retry freely". Its next sentences say that a link or alert reported as
  unavailable may already have gone through. A neighboring rule says never to claim delivery.
- **This finishes what the maintainer asked for.** This plan was meant to correct that guidance, and the maintainer has
  said that such inconsistencies should always be resolved.
- **It's truly trivial.** Only text changes. Fix the rule, the definitions of the two error kinds, and the relay
  comments in the supervisor and helm that repeat the claim. The same phrase appears in a few helm and supervisor
  comments that the brief doesn't list, so search for it once. No plan is needed.
- **The test can wait.** The prompt file's path goes straight to the system unchanged, so there is little that could
  break.

#### What the user would still run into

- After a lost reply, they may have to check whether a launch happened. That is necessary, because Farhelm can't know.
- A retried link or alert can appear twice without a warning when the connection drops. Adding one would mean tracking
  those requests separately. The maintainer has accepted this, and it wouldn't bother a typical user.

#### Doubts

None.

#### What changed

I moved from A to C. I had said that the written rules were already right, and that was my main reason for leaving the
comments. B found a rule that isn't, and I confirmed it in the file. C's answer rests on the same mistaken belief. With
the rule needing a correction anyway, fixing the comments that repeat it adds little.

Option: C Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I ask an agent to start another session, then lose the connection before getting an answer. I need to know whether
trying again could start two sessions. I would also expect a prompt file with an unusual name to supply exactly the text
I selected.

#### Decision

Correct the remaining written claims about what a lost reply proves. Keep the current CLI behavior and leave the
dedicated filename test for the next change to prompt-file handling.

#### Why

The landed change corrected the main retry guidance, but the detailed rule in `crates/SHARED/agent-relay.md` under
R-66SF7 still describes timeout as “delivered, outcome unknown” and unavailable as “never delivered, retry freely.”
Those claims also survive in protocol, supervisor and helm comments.

The supervisor observes queue acceptance. It cannot establish delivery from that alone. Someone following the remaining
descriptions could introduce an unsafe automatic retry or misleading advice. Correcting these descriptions together is a
small, coherent documentation fix.

The prompt reader opens the original path directly and uses its display spelling only in errors. Existing tests cover
parsing and content validation. A dedicated Unix test with different contents under the original and replacement
spellings would be useful, but there is no current filename defect requiring another change.

#### What the user would still run into

A lost reply can leave the launch outcome uncertain. A session listing cannot establish prompt receipt. Retrying a link
or notification can duplicate it. Preventing those duplicates would require tracking and recognizing repeated requests,
which the maintainer has already judged unnecessary.

Unusual filenames can look alike in diagnostics. Escaping the undecodable bytes could distinguish them, but the actual
file selection remains exact.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q2: B, final answer

#### As the user

I ask an agent to launch a session and lose the connection before seeing the result. I want it to check whether the
session exists before trying again. If I ask for a list, I want it to retry without hesitation. Today's behavior meets
those expectations.

#### Decision

Correct the remaining written claims about what a lost reply proves, keeping the CLI unchanged. Leave the dedicated
unusual-filename test for the next prompt-file change.

#### Why

The contradiction survives in the governing specification itself. R-66SF7 still describes `Timeout` as “delivered,
outcome unknown” and `Unavailable` as “never delivered, retry freely.” The same paragraph acknowledges that retrying can
open a second page or send another alert.

The supervisor knows its outgoing queue accepted a request. That doesn't establish delivery. The protocol definitions
and several comments repeat the stronger, incorrect claim.

Correcting those descriptions together finishes the clarification the maintainer requested. It requires no new behavior,
storage or coordination. The prompt reader already opens the original path directly, so the additional filename test can
wait.

#### What the user would still run into

A lost reply can leave a launch outcome unknowable from the available evidence. A session listing cannot establish
whether the agent read its prompt.

Retried links and alerts can appear twice. Preventing that would require recognizing repeated requests across
connections. The maintainer has accepted this inconvenience. Unusual filenames can also look alike in diagnostics, which
escaping undecodable bytes could address.

#### Doubts

None.

#### What changed

A and C make a reasonable case for postponing isolated comment cleanup. Their argument depends on the governing rules
already being accurate. The chair's verification confirms that the same false delivery guarantees remain in those rules.
That makes this a small unfinished specification correction worth doing now.

Option: C Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

Everything I see as a user is already right. Passing a local prompt file with an unusual Unix filename works, and
command-line errors after a dropped connection or timeout accurately say when retrying is safe and when to check first.
I never read internal code comments or automated tests, and I wouldn't notice either leftover unless a future update
accidentally broke prompt files with unusual names.

#### Decision

Leave everything else as landed, with no follow-up plan or direct fix.

#### Why

Commit `22d49096a` completed the full scope of `agent-prompt-path-and-retry`: the path exception, prompt-file rules,
lost-connection retry rules, history note, and TODO removal all match the December 30 decision.

Neither remaining report item warrants more work now:

- **Stale comments** in `crates/farhelm-proto/src/lib.rs`, `crates/farhelm-supervisor/src/service/agent_relay.rs`, and
  `crates/farhelm-helm/src/agent_requests.rs` overstate what `Timeout` and `Unavailable` guarantee, but user-visible
  error messages are accurate. The authoritative contract (`crates/SHARED/agent-relay.md`, linked from those modules) is
  now accurate; tidying comments across three crates can wait for the next relay change.
- **Missing Unix non-UTF-8 `--prompt-file` test:** `crates/farhelm/src/main.rs` passes `Option<PathBuf>` straight to
  `File::open` with no custom encoding logic to drift, and existing tests cover all five commands. With the exception
  documented in `R-039HR` and `R-CJ1T5`, another code PR isn't justified.

#### What the user would still run into

None.

#### Doubts

Updating the stale `ErrorKind::Timeout` doc comment in `crates/farhelm-proto/src/lib.rs` is small and would stop a
contributor from misreading the protocol contract, though agents already read `crates/SHARED/agent-relay.md` first.

Option: A Confidence: confident Limits: none

### Q2: C, final answer

#### As the user

I never read Farhelm's internal rules or code comments, and the errors I actually see after a dropped connection or
timeout are already accurate. I care that future updates don't misread leftover notes claiming a timeout proves delivery
or that an unavailable error proves nothing happened, and introduce unsafe retries or wrong advice. Passing a prompt
file with an unusual Unix name already works.

#### Decision

Make a direct documentation-only fix now to correct the remaining stale descriptions of what a timeout or unavailable
error proves. Leave all behavior unchanged, and leave a dedicated test for unusual prompt filenames for later.

#### Why

My first answer assumed `crates/SHARED/agent-relay.md` was already consistent. Checking the file confirmed Member B's
catch: `R-66SF7` (lines 427–432) still calls `Timeout` "delivered, outcome unknown" and `Unavailable` "never delivered,
retry freely", and `R-MBTTZ` (line 444) repeats "delivered-outcome-unknown"—contradicting `R-56C4C` ("Never claim
delivery"), `R-8K281`, and `R-JMKA8` in the same file. The same stale definitions sit on `ErrorKind::Timeout` and
`ControlMsg::AgentRequest` in `crates/farhelm-proto/src/lib.rs` and in `agent_relay.rs` and `agent_requests.rs`.

Under `2026-12-24-wrong-written-rules.md`, spec contradictions are always fixed. Updating those spec lines and matching
comments together is a small, zero-risk cleanup. A dedicated Unix non-UTF-8 `--prompt-file` test still isn't needed now:
`Option<PathBuf>` goes straight to `File::open` and `R-039HR`/`R-CJ1T5` already guard the exception.

#### What the user would still run into

Lost launch replies still require checking sessions (necessary: no reply arrived). Retrying a link or alert after a
dropped connection can still repeat it without warning, and errors replace unreadable bytes in unusual prompt filenames;
both are avoidable, already accepted, and minor.

#### Doubts

None.

#### What changed

Changed from Option A to Option C (fix the remaining stale claims in `crates/SHARED/agent-relay.md`—`R-66SF7` and
`R-MBTTZ`—and the matching proto/supervisor/helm doc comments; skip the filename test). Member B and the chair showed
that the authoritative spec itself still contradicts `R-56C4C` and `R-8K281`, refuting my Round 1 premise that only
non-authoritative code comments were stale.

Option: C Confidence: confident Limits: small
