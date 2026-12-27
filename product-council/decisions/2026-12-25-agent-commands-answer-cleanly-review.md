# Follow-ups after making agent commands and host listings answer cleanly

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of agent-commands-answer-cleanly
- Commit: b24bb245b130766913121d280de04b8a33719322
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Farhelm fixed eleven command-line and agent-command faults: agent commands waiting for approval no longer crash when
standard error closes, `farhelm licenses` exits cleanly when a pager closes early, broken host-connection logs include
the operating system's error reason, oversized message files report the size limit instead of invalid text, JSON
listings escape hidden characters, the help text for cloning a session and the built-in agent manual accurately describe
defaults and waits, the checkout-settings command shows host names beside host numbers, refused sandbox or container
launches name which flag caused the refusal, oversized web links (and overly long template shortcut keys) are refused
before being forwarded to the app, and long saved agent reasoning blocks containing control characters survive restarts
intact. Five follow-up questions came out of reviewing these changes:

1. **Checkout-settings host list mixes temporary session sandboxes and containers with permanent hosts:** When you run
   the checkout-settings command with a host number that does not exist (for example, passing a dummy number to see
   which host numbers exist), Farhelm prints every registered host with its number and name. Right now temporary
   sandboxes and containers created for sessions appear right alongside permanent hosts (this machine, SSH machines, and
   standalone sandboxes or containers) under their generated names or aliases, with nothing marking them as disposable
   session environments. Should Farhelm leave the list as it is, keep every registered host while marking temporary
   session environments, or omit temporary session environments from that list?
2. **Long agent listings and desktop license output still print a crash message when piped output closes early:** Piping
   `farhelm licenses` into `head` now exits cleanly, but piping a long agent session listing or
   `farhelm-desktop --licenses` into `head` (or quitting a pager early) still prints a broken-pipe crash message and
   exits with an error. Should Farhelm leave them as is, leave the item in the backlog for later review, or plan a small
   follow-up to make both exit cleanly like `farhelm licenses`?
3. **Built-in agent manual still calls the approval dialog a "card":** Farhelm's built-in instructions for AI agents
   consistently call approval dialogs a "card" or "approval card", while the app itself now says "approval dialog".
   Should Farhelm leave the wording as is for good, wait and update it alongside the next functional change to the
   manual, or run a standalone wording sweep now?
4. **Remote-host connection helper can crash before its immediate exit when standard error closes:** When a remote SSH
   connection breaks, the background helper process that carries the connection tries to write a final error line to
   standard error and then exit immediately (skipping normal shutdown cleanup so a stuck input stream cannot keep the
   helper alive and leave your terminal frozen). If standard error is already closed at that moment, writing the line
   crashes — and that crash runs normal shutdown cleanup instead of exiting immediately, which can wait on the stuck
   input stream. Should Farhelm leave this as is, or make that final write ignore errors?
5. **Anything else needed after these changes:** Beyond those four questions, does anything else in these changes need a
   fix, follow-up, or decision?

## As the user

1. I want new checkouts on my build server to run a setup command, so I pass a dummy host number to the
   checkout-settings command to find my server's host number. Alongside my permanent machines, I see half a dozen
   entries from temporary sandboxes and containers created for sessions — some with cryptic generated names, and maybe
   one with an ordinary-looking alias I gave it. I want to tell at a glance which hosts are permanent machines, and if I
   mistype a host number and hit a disposable sandbox, I want viewing or changing its settings to make that obvious.
2. I run `farhelm-desktop --licenses | head` (or open it in a pager and press `q`), or I pipe a long agent session
   listing into `head`. Instead of ending quietly like `farhelm licenses | head` right next to it, Farhelm prints a
   crash message and fails the command, making me wonder whether the install is broken or tripping a script that checks
   pipeline exit codes.
3. I do not read Farhelm's built-in agent manual directly. At most, an AI agent summarizing a waiting command or
   answering a help question tells me to "approve the card" while Farhelm's approval dialog is open in front of me. I
   understand what it means right away, though matching the app's wording would be cleaner.
4. A remote host disconnects while I am working; Farhelm tells me and reconnects. I care that Farhelm notices the broken
   connection promptly instead of leaving a frozen terminal, not what exit code an already-disconnected helper process
   returns after its error stream is gone.
5. Everything promised by these fixes — reliable command output, clean license paging, clearer connection and size
   errors, host names in checkout settings, and intact transcripts — works as expected. In one edge case, an AI agent
   asks to launch a session that waits for my approval; if the agent's command runner somehow closes standard output
   while still letting the command run and reading standard error, approving the launch creates the session while the
   command crashes before printing the new session's ID, which could tempt the agent to try again (though a duplicate
   paid sandbox would still stop and ask for my approval).

## Decision

1. **Checkout-settings host list mixes temporary session sandboxes and containers with permanent hosts — confident:**
   Keep every registered host in the checkout-settings list, and mark temporary sandboxes and containers created for
   sessions as `[session sandbox]` or `[session container]` everywhere the command prints a host number and name (the
   list printed for a nonexistent host number, viewing a host's settings, and confirmations after changing settings).
   Listing permanent hosts (this machine, SSH machines, and standalone sandboxes or containers) ahead of temporary
   session environments is also worth doing so the list is faster to scan. Omitting temporary session environments from
   the list was turned down because the command still accepts their host numbers, they can carry ordinary-looking
   aliases and hold more than one session once created, and hiding them would make the list disagree with the app's
   Hosts view while giving no warning when you mistype one of their host numbers.
   - _Limits:_ With many active disposable sessions, the list still grows longer than one showing only permanent hosts
     (avoidable by omitting disposable hosts, or largely eased by listing permanent hosts first; small, because this is
     an occasional administrative command and the tags make disposable entries easy to skip). Unaliased disposable
     environments still show their generated names rather than the friendlier labels shown in the app (avoidable by
     looking up the friendlier label shown in the app; small, because operators rarely choose them here and the exact
     name helps with troubleshooting).
2. **Long agent listings and desktop license output still print a crash message when piped output closes early —
   confident:** Plan a small follow-up so agent session listings (including JSON output) and
   `farhelm-desktop --licenses` treat an early-closed pipe as a normal, quiet exit matching `farhelm licenses`, while
   still reporting real write failures (such as a full disk) and still telling the caller when Farhelm itself cut a long
   listing short. Leaving them broken was turned down because `farhelm-desktop --licenses | head` hits this every time
   and breaks parity with `farhelm licenses`; leaving the item in the backlog for later review was turned down because
   the maintainer already settled how early-closed pipes should behave and another review pass would only repeat the
   same decision.
   - _Limits:_ Other commands that print long text without handling early-closed pipes — notably piping the built-in
     agent manual into `head` on macOS, where the manual exceeds the pipe buffer — can still print a broken-pipe crash
     message (avoidable by applying the same handling to those commands too; small, because users rarely pipe them into
     `head`).
3. **Built-in agent manual still calls the approval dialog a "card" — confident:** Leave "card" and "approval card"
   alone for now, and replace every mention with "approval dialog" across both the built-in agent manual and the
   command-line help text for the individual agent commands in one pass the next time the manual is changed for a
   functional reason. Note this beside the other pending manual work so it is not overlooked. Leaving it forever was
   turned down because agents echo the manual's vocabulary to users; a standalone wording sweep now was turned down
   because nobody is confused today and the manual changes regularly with functional fixes already waiting.
   - _Limits:_ Until the next functional revision of the manual, agents may occasionally refer to an approval dialog as
     a "card" or "approval card" (avoidable by running a standalone wording sweep now; small, because typical users see
     the dialog in front of them and understand immediately, and agents remain free to paraphrase in any case).
4. **Remote-host connection helper can crash before its immediate exit when standard error closes — tentative
   (recommendation):** Make the helper's final error write ignore write failures so it always reaches its immediate exit
   path, and fold that tiny change into item 2's closed-pipe follow-up rather than scheduling a separate change. Leaving
   it alone was argued because Farhelm keeps reading the helper's standard error until the remote connection is fully
   torn down, making the hang case unlikely in practice; folding the tiny fix into item 2 is recommended because the
   immediate exit exists specifically to avoid hanging on a stuck input stream and leaving a frozen terminal, and the
   incremental cost alongside item 2 is negligible.
   - _Limits:_ If standard error is already closed, the final error explanation cannot reach any reader (necessary,
     because the output stream is gone; small).
5. **Anything else — tentative (recommendation):** Nothing else needs to happen beyond items 1 through 4. All planned
   fixes — including the extra safeguard against overly long template shortcut keys — are complete and sound. A separate
   follow-up for commands that create, clone, or delete sessions when standard output closes before they print their
   success reply (while standard error stays open) was turned down because normal agent command runners stop the command
   or close both streams rather than closing only standard output, duplicate paid sandbox launches still ask for your
   approval, and the agent manual already instructs agents to pass a retry token on regular hosts (so repeating a
   request returns the same session) and to check the session list before retrying a sandbox launch.
   - _Limits:_ If an agent's command runner closes only standard output while leaving the command running and reading
     standard error, a successful create, clone, or delete command can crash before printing its confirmation or new
     session ID, potentially prompting the agent to try again (avoidable by catching the write failure and reporting
     what succeeded on standard error; small, because command runners do not normally close only one stream that way, a
     second sandbox launch still asks for your approval, and agents are told to check the session list before retrying).
     If both streams close, nothing can be delivered (necessary).

## Why

1. Marking session-owned hosts in `host_label` (`crates/farhelm-helm/src/checkout_config.rs`) using
   `HostRow::is_session_owned()` and an exhaustive kind/provider label method costs only a few lines and automatically
   covers all three places the command identifies a host: the unregistered-ID refusal list, `show`, and write
   confirmations. Keeping every registered host preserves `R-BBSA6` and matches the Hosts view and guide, while still
   flagging an aliased disposable sandbox if an operator accidentally passes its `--host <id>`. Sorting permanent hosts
   ahead of session-owned ones addresses list length when many sandbox sessions exist without hiding valid IDs.
2. `farhelm-desktop --licenses` exceeds a standard pipe buffer every time, so piping it to `head` or quitting a pager
   always triggers a Rust broken-pipe panic and non-zero exit status, right beside `farhelm licenses` which now exits
   cleanly. Reusing the `print_licenses` pattern from `crates/farhelm/src/main.rs` across `print_agent_listing`
   (including JSON, while preserving truncation notices when Farhelm itself cuts a listing short) and
   `crates/farhelm-desktop/src/main.rs` is roughly 15–25 lines with no new state, and clears
   `review_feedback_queue/closed-output-crashes-listings-and-desktop-licenses.md` without spending another triage round.
3. `crates/farhelm/src/agent_instructions.rs` has ~9–10 occurrences of "card" / "approval card" plus a few more in the
   corresponding command help. Agents do echo that wording when answering `$farhelm help` or explaining waiting
   approvals, so it should eventually align with the maintainer's preference for "approval dialog", but there is no sign
   anyone is confused today. Because the manual has been revised several times recently and already has queued
   functional findings (such as spawn instructions and clone wording), bundling all mentions into the next functional
   revision avoids a standalone PR and review cycle for pure wording churn.
4. `stdio_proxy` (`crates/farhelm/src/main.rs`) calls `std::process::exit(1)` deliberately because unwinding through
   `Runtime::drop` while `tokio::io::stdin()` is blocked can hang and turn a remote crash into a frozen terminal; a
   panic on the preceding `eprintln!` unwinds before reaching `exit(1)`. On the other hand, `relay_process_stderr` in
   `crates/farhelm-helm/src/transport.rs` drains the SSH child's stderr continuously until the child is torn down, so
   closed stderr with open blocked stdin should not happen under Farhelm's transport. Because the broken-pipe-safe write
   helper already exists in `crates/farhelm/src/main.rs` and Q2 already modifies that binary for closed-pipe handling,
   two members judged the one-line change worth folding into Q2's PR (though not worth a standalone PR).
5. Across all six commits (`11a354a02`, `bf7813ddd`, `e1e44a9c8`, `c4a2792e6`, `0f6d7a84f`, `981d0a885`), every planned
   outcome landed with matching tests and spec updates; the six-line supervisor `--key` length bound and 104-line
   transcript fix (against an "about 100" estimate) are sound, and the landing notes about `URL_TOO_LONG` and future
   `AgentVerb` fields have no user-visible impact. Mutating commands (`create`, `clone`, `delete`) do print their
   success reply to stdout via plain print macros before human-readable confirmation or cleanup warnings, so a closed
   stdout with open stderr can panic and drop the new session ID. Two members judged that half-closed pipe scenario too
   unrealistic to justify a follow-up — normal tools kill the child or close both streams, new sandbox/container
   launches always require interactive approval so a duplicate paid sandbox cannot start silently, and
   `agent_instructions.rs` already tells agents to use retry keys on regular hosts and check `farhelm agent sessions`
   before retrying a recipe launch.

## Where the members differed

- **Q1:** In round 1, Member A chose Option C (omit session-owned hosts from the refusal list and update the heading and
  `R-BBSA6`), while Members B and C chose Option B (keep every registered host and mark session-owned ones in
  `host_label`). In round 2, A moved to Option B after seeing that session-owned environments appear in Hosts, can hold
  multiple sessions or carry user aliases, and need the mark to warn on mistyped `--host` IDs, while B adopted A's list
  length concern by adding optional ordering of regular hosts first. All three ended confident on Option B. The best
  argument against B is that a single comma-separated refusal line still grows long when many sandbox sessions exist.
- **Q2:** All three members agreed unanimously and confidently on Option C from round 1, so Q2 was not debated. Member C
  additionally noted that other plain stdout commands (such as `farhelm agent instructions | head` on macOS) remain
  small avoidable limits.
- **Q3:** In round 1, Members A and C chose Option B (defer to the next functional revision of the agent manual), while
  Member B chose Option C (a small standalone sweep across the manual and command help now). In round 2, B moved to
  Option B after confirming recent manual revisions and queued functional findings give deferral a concrete endpoint,
  and A adopted B's point that command help should be updated in the same sweep. All three ended confident on Option B.
  The best argument against B is B's round-1 point that the sweep is tiny and deferred wording cleanups can be forgotten
  if not noted beside pending manual work.
- **Q4:** In round 1, Members A and C chose Option A (leave `stdio_proxy` as is), while Member B chose Option B (replace
  `eprintln!` with an error-ignoring write because panicking bypasses `std::process::exit(1)` and risks a
  `Runtime::drop` hang on blocked stdin). In round 2, A moved to Option B — specifically folded into Q2's PR rather than
  standalone — agreeing that the possible hang harm is larger than assumed and the incremental cost is one line. C held
  Option A after verifying that `relay_process_stderr` never closes stderr early and `sshd` closes stdin alongside
  stderr, making the coincidence unrealistic. That leaves Q4 tentative (2–1 for B). The best argument against B is C's
  transport trace showing the trigger cannot occur under Farhelm's SSH relay.
- **Q5:** Members A and C held Option A (nothing else needed) across both rounds, while Member B held Option B (unsure)
  across both rounds for mutating commands (`create`, `clone`, `delete`) failing to write their success reply to a
  closed stdout while stderr stays open. In round 2, A acknowledged the crash as a real small limit kept safe by
  interactive sandbox approval and retry guidance, while B kept its recommendation (unsure on priority) because neither
  reply addressed the ordering of the stdout ID/confirmation print before the follow-up message. That leaves Q5
  tentative (2–1 for A). The best argument against A is B's point that recipe launches do not accept retry keys, so a
  dropped stdout reply leaves the caller unsure whether creation succeeded.

## Members' answers

### Q1: A, first answer

#### As the user

I want a different setup command on my build server. That can only be set from the command line, and the command wants a
number, so I type a wrong one to get the list. I have three machines and six sandbox sessions. I want to see my three
machines. The other six have generated names I've never seen, and I'd wonder what they are.

#### Decision

List only hosts I could sensibly choose: this machine, SSH hosts, and standalone sandboxes and containers. Leave out
those that belong to one session. A number that belongs to one still works if I type it.

#### Why

The list exists to help me find a machine's number. Session environments are never the answer, because these settings
affect future checkouts and a session's environment already has its own.

Marking them is honest, but they still fill a single comma-separated line that grows with every sandbox session. Farhelm
already hides them from agents choosing a host, so this follows an existing standard. The original finding also
suggested leaving them out or marking them.

The cost is a one-line filter, a test, and small edits to the rule and the checkout guide, which both say every host is
listed. The heading should change from "Registered hosts" to something like "Hosts you can choose", so it stays true.

#### What the user would still run into

Someone debugging can't learn a session sandbox's number here. Nothing fundamental requires that, and marking them would
remove it, but a typical user has no use for the number.

#### Doubts

An agent inside a session's sandbox might make another checkout there, where an override could matter. I found no
realistic reason to set one.

Option: C Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

I want a different setup command on my build server, so I type a wrong number to get the list. Alongside my real
machines are generated names. I may recognize one from the app's Hosts page, or I may not. I want to see at a glance
which ones are throwaway.

#### Decision

Keep every host in the list, and mark those that belong to a session as `[session sandbox]` or `[session container]`.
Show the same mark when I view or change that host's settings.

#### Why

The mark lets me skip those entries. It also warns me when I hit one by a typing mistake, which leaving them out of the
list would not.

These environments also appear in the app's Hosts, can have an alias, and can hold more than one session. Hiding them
here would make the command disagree with the app and with the guide, which promises every host's number.

All three places share one label, so this is a few lines and needs only a small addition to the rule.

#### What the user would still run into

- With many sandbox sessions the line gets long. Listing ordinary hosts first would help, but this command is rarely
  used and the marks are easy to skip.
- The names can differ from the friendlier ones in the app. Nothing fundamental requires that, but few people need to
  pick one of these here.

#### Doubts

None.

#### What changed

I moved from C to B. I had said that a user has never seen these entries, but the app's Hosts does show them. I had also
treated an override there as nearly pointless, but such an environment can hold several sessions. The others' point
about typing mistakes is also better than my argument for a short list.

Option: B Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I want new checkouts on my build machine to run a setup command. I look up its number and find half a dozen machines I
don't remember adding. Some have generated names, and one has an alias I recognize from a sandbox session. I want to
know which settings will still matter after I delete that session.

#### Decision

Keep every registered host in the list. Mark the ones created for sessions as `[session sandbox]` or
`[session container]`, and show the same mark when inspecting or changing their settings.

#### Why

The distinction matters more than how unusual a name looks. Someone can give a disposable sandbox an ordinary-looking
alias. Conversely, a standalone sandbox can be a perfectly reasonable place to configure checkouts.

Omitting hosts would make a valid number disappear from the very place the guide tells people to look for it. That would
also make troubleshooting harder.

The helm already records ownership separately from host kind and name. The refusal, settings display and confirmations
share one label function. This is a cheap way to make all three agree.

#### What the user would still run into

A large collection of disposable environments still makes the list long. Grouping them separately would help, but the
command is an occasional administrative tool and the labels make the entries easy to skip.

The registry name can still differ from the friendlier name in Hosts. Matching those names would require bringing the
app's additional naming information into this command. Keeping the exact resource name is useful for diagnostics.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q1: B, final answer

#### As the user

I have three machines and a dozen sandbox sessions. I want the number of my build machine so I can change its checkout
settings. I'd appreciate seeing my three machines first. If I accidentally enter the number of a sandbox instead, I want
the confirmation to make that obvious.

#### Decision

Keep every registered host visible, mark session-owned sandboxes and containers wherever checkout settings identify
them, and list them after the other hosts.

#### Why

The strongest argument for omission is that disposable environments can overwhelm the list. Grouping them last addresses
that without making valid numbers undiscoverable.

The command accepts these numbers. Describing the remaining entries as “Hosts you can choose” would therefore be
misleading. A person investigating an existing override or a mistaken selection has a legitimate reason to look up a
disposable host, even if nobody would ordinarily choose it for a new override.

The registry already distinguishes ownership from host kind. The same label can serve the refusal, settings display and
write confirmation, including for environments with user-chosen aliases.

#### What the user would still run into

The list can still be long, and disposable environments can still appear under technical names. Omitting them or
reproducing the app's friendlier labels would remove those inconveniences. Grouping and marking them makes both minor
for someone looking for a regular machine.

#### Doubts

None.

#### What changed

A persuaded me that the length of the list deserves attention. Putting the ordinary choices first addresses that concern
more directly than marking entries in their existing order. I still want every accepted number discoverable.

Option: B Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I want to set a per-host post-clone command from the terminal, so I run the checkout-settings command with a dummy host
number to find my SSH build machine's ID. Alongside `this machine` and `builder`, the list shows several cryptic
generated names that belong to temporary single-session sandboxes and containers I never manually registered as
machines. I have to squint past them to find my real hosts—and if I accidentally mistype a number and hit one of them,
the confirmation looks just like a real machine.

#### Decision

Mark temporary single-session sandboxes and containers in the checkout-settings host labels (for example, appending
`[session sandbox]` or `[session container]`) wherever the command prints a host number and name, while keeping every
registered host ID visible.

#### Why

Marking them lets an operator scan straight past disposable session environments and immediately spot a typo if they
accidentally target one, without making the refusal list lie about which host IDs are registered and accepted by
`--host`. Omitting them (Option C) would leave a gap where `--host 14` still works even though the refusal's list of
registered hosts omitted 14. The change is a few lines in `host_label` using `HostRow::is_session_owned()` and an
exhaustive `HostKind` / `ProviderKind` label method, keeping the existing product rule intact.

#### What the user would still run into

- With many active disposable sessions, the refusal line is still longer than one listing only permanent machines
  (avoidable by grouping permanent hosts first or omitting disposable ones; small because the tags are easy to scan
  past).
- Temporary environments still appear under their generated resource names rather than the app's friendlier recipe
  labels (avoidable by formatting from the environment binding's recipe; small because operators rarely want to select
  them here).

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q1: C, final answer

#### As the user

I want to set a per-host post-clone command from the terminal, so I pass a dummy host number to see which ID belongs to
my build machine. Alongside my real machines, I see several entries from temporary single-session sandboxes and
containers—some with generated names, and possibly one I gave an ordinary-looking alias. I want to immediately tell
which hosts are permanent machines and which belong to disposable sessions, including if I accidentally type a
disposable session's ID when inspecting or editing settings.

#### Decision

Keep every registered host in the checkout-settings list, and mark temporary single-session sandboxes and containers as
`[session sandbox]` or `[session container]` everywhere the command prints a host number and name (the refusal list,
`show`, and write confirmations).

#### Why

Member B adds an important user point: a disposable sandbox can carry an ordinary-looking alias, and `--host <id>` still
accepts its ID. Because `host_label` is shared across the refusal list, `show`, and confirmations, marking session-owned
hosts protects against mistyped IDs in all three places—whereas omitting them only from the refusal list (Option C)
leaves a valid, accepted ID invisible in the exact list the guide tells users to consult, and gives no warning if you
mistype that ID. The change is a few lines in `host_label` using `HostRow::is_session_owned()` and an exhaustive
provider/kind label method, preserving `R-BBSA6`.

#### What the user would still run into

- With many active disposable sessions, the refusal list grows longer (avoidable by grouping permanent hosts first or
  omitting disposable ones; small because the tags make them easy to scan past in an occasional admin CLI).
- Unaliased temporary environments still show their generated resource names rather than the app's friendlier recipe
  labels (avoidable using the binding's recipe; small because operators rarely target them here).

#### Doubts

None.

#### What changed

Held Option B. Member A's strongest argument—that a single comma-separated line gets longer as disposable sessions
accumulate—is real, but outweighed by keeping the list truthful to what `--host` accepts and marking aliased disposable
environments in `show` and write confirmations too.

Option: B Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I run `farhelm-desktop --licenses | head` to see what it prints. I get my ten lines, then a message that the program
panicked. I'd think Farhelm was broken, though nothing was lost. With a long session listing I'd rarely see it.

#### Decision

Fix both in one small follow-up, so that every long text Farhelm prints ends quietly when I stop reading. Real write
failures, such as a full disk, are still reported.

#### Why

The maintainer already chose this behavior for `farhelm licenses`. The same request to the desktop program shouldn't
behave differently for a reason no user could guess.

Triage has little left to decide, since the behavior is settled and the fix is known. Another round would cost about as
much attention as the fix.

It's a few lines in each place. The desktop program can't call the existing helper directly, so it needs a shared home
or a short copy. A listing that was cut short must still print its notice about that. The follow-up should also remove
the queue item.

#### What the user would still run into

None.

#### Doubts

This is cosmetic, so it shouldn't displace anything important. It fits well inside another small change to the same
commands.

The brief mentions a stack trace. By default, Rust prints only the crash message and a hint about how to get a trace.

Option: C Confidence: confident Limits: none

### Q2: B, first answer

#### As the user

I run `farhelm-desktop --licenses | head` to check that the notices are there. I see the lines I wanted, followed by a
crash message. I wonder whether the installation is broken. In a script that checks the whole pipeline's exit status,
the same thing can stop the script.

I'd expect quitting a pager to work equally well with either Farhelm command.

#### Decision

Fix both the desktop license output and agent listings, including JSON. A reader that deliberately stops early should
get a quiet, successful end. Other output failures should remain errors.

#### Why

The exit status makes this more than a cosmetic issue. Nobody has to do anything especially unusual to trigger the
desktop case, and there's no useful distinction between the two commands that print license notices.

The existing license writer already demonstrates the right behavior, including checking the final flush. The desktop
binary can't directly call a private function in the CLI binary, but the behavior is simple enough to share or repeat
without introducing a substantial dependency.

Keep the existing distinction between a listing Farhelm itself shortened and one whose reader stopped early. The former
still owes the caller its completeness information.

The maintainer asked for the remaining cases to be recorded separately. That made sense for keeping the original fix
focused. There is enough evidence to decide them now.

#### What the user would still run into

None for these outputs.

#### Doubts

None.

Option: C Confidence: confident Limits: none

### Q2: C, first answer

#### As the user

I run `farhelm-desktop --licenses | head` (or open it in a pager and press `q`) to check the license header, or I pipe a
long agent session listing into `head`. Instead of exiting cleanly like any normal command-line tool, Farhelm dumps a
crash message and stack trace onto my terminal—even though `farhelm licenses | head` right next to it now exits quietly.

#### Decision

Plan a small follow-up so agent listings and `farhelm-desktop --licenses` treat an early-closed pipe as a normal exit
while still reporting real write failures, matching `farhelm licenses`.

#### Why

`farhelm-desktop --licenses | head` hits this every single time because the license text exceeds a pipe buffer, and
having `farhelm licenses` exit cleanly while `farhelm-desktop --licenses` crashes for the exact same input is an obvious
inconsistency. The pattern is already built in `print_licenses` (`crates/farhelm/src/main.rs`) and takes roughly 15–25
lines to share across `print_agent_listing` and `farhelm-desktop/src/main.rs` with zero new complexity. Deferring a
tiny, already-verified fix back into the review queue only pays for another triage pass to reach the same answer.

#### What the user would still run into

- Other text-printing commands that still use plain `print!`/`println!`—notably `farhelm agent instructions | head` on
  macOS, where the manual (~21 KiB) exceeds the 16 KiB pipe buffer—can still print a broken-pipe panic if piped and cut
  short. Removing this would take routing those stdout writes through the same helper too; it is avoidable and small
  because users rarely pipe those commands into `head`.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

I don't read this manual. At most, my agent tells me "I'm waiting for you to approve the card" while a dialog is on my
screen. I'd know what it meant.

#### Decision

Leave the wording until the manual is next revised for another reason, then change every mention to "approval dialog" at
once.

#### Why

Agents understand "card", and users rarely see the word. A separate change would bring no noticeable benefit.

It shouldn't stay forever, because agents repeat the manual's words to users, and the app now says "approval dialog".
The review queue already holds other findings about this manual, including that it never spells out the spawn command
and that it calls a clone a copy. A revision is therefore likely, and the wording can go with it.

It should be changed everywhere in one go. There are about ten mentions, and mixing two names would be worse than
either.

#### What the user would still run into

An agent may say "card" for what the app calls an approval dialog. Nothing fundamental requires it, and a wording sweep
would remove it. A typical user would understand and move on.

#### Doubts

"Next time" is easy to forget. Whoever plans one of the queued manual fixes should include this.

Option: B Confidence: confident Limits: small

### Q3: A, final answer

#### As the user

My agent says "please approve the card in Farhelm" while an approval dialog is open in front of me. I know what it means
and press Allow.

#### Decision

Leave the wording until the manual is next revised for another reason. Then change every mention to "approval dialog" at
once, in the command help too.

#### Why

The word reaches users only through an agent's own phrasing, and it doesn't mislead them. A separate change would still
need its own review and landing.

The wait should be short. The manual has changed four times this month, and the review queue holds several more findings
about it.

#### What the user would still run into

An agent may say "card" for a while longer. Nothing fundamental requires it, and a small wording change would remove it.
A typical user wouldn't be bothered.

#### Doubts

The next person to edit the manual could miss this. It should be noted with one of the queued manual findings.

#### What changed

Nothing in the decision. Member B's best point is that the manual teaches agents how to explain Farhelm, so its words do
reach users. That is why I wouldn't leave it forever, but it doesn't show that anyone is confused today. I took up B's
point that the command help should change at the same time.

Option: B Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I ask my agent why a command hasn't finished. It tells me to approve a card in Farhelm. I'd probably understand,
especially if the approval dialog is already in front of me. If I had to look for help, I'd prefer the agent to use the
same words as the app and the guide.

#### Decision

Replace “card” with “approval dialog” throughout the agent instructions and the corresponding command help.

#### Why

The manual explicitly teaches agents how to explain Farhelm to users. It even instructs them to answer `$farhelm help`
conversationally. Its vocabulary can reach people who never read the manual themselves.

The maintainer's wording choice explicitly covers agent requests to manage sessions, edit templates, manage hosts and
open links. All of those appear here.

I wouldn't commission a general editorial review for this. There are only a handful of occurrences in the manual, a few
more in the command help, and an existing wording check to update. Doing them together avoids teaching two names for the
same thing.

Waiting for the next functional change would be reasonable if this required coordinating several independent manuals or
changing a command that scripts use. It doesn't.

#### What the user would still run into

An agent may still choose its own words when answering. Farhelm can give it consistent vocabulary but cannot guarantee
how it paraphrases the instructions.

#### Doubts

I found no evidence that an agent actually misunderstood the word. The case for doing this now rests on the small cost
and the explicit vocabulary decision.

Option: C Confidence: confident Limits: necessary

### Q3: B, final answer

#### As the user

My agent says it's waiting for me to approve a card. I see an approval dialog and understand immediately. If I'm looking
through the guide for an explanation, consistent terminology would help a little.

#### Decision

Change every reference to “approval dialog” together when the agent manual next receives a functional revision. Include
the corresponding command help.

#### Why

The manual influences what agents say to users, so the maintainer's vocabulary choice is relevant even here. There is
little evidence that the current wording causes anyone to make a mistake or misunderstand an approval.

The repository history shows several recent functional revisions of the manual. The review queue also contains specific
problems with how it teaches spawning and describes cloning. Those provide credible opportunities to make this
correction soon.

A separate review and landing would cost more than the wording change itself. Combining it with the next revision is
reasonable provided the cleanup covers the whole manual and its related help.

#### What the user would still run into

Until then, an agent can occasionally call the dialog a card. A standalone cleanup would shorten that interval. Most
users would understand the reference, and agents remain free to paraphrase even after the wording changes.

#### Doubts

The cleanup could be forgotten if the next revision is narrowly scoped. It should be recorded alongside the pending
manual work.

#### What changed

A supplied the missing evidence that waiting has a realistic endpoint. I checked the queued findings and recent manual
history. That makes deferral preferable to a dedicated cleanup, while preserving the terminology change itself.

Option: B Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

I never read Farhelm's built-in agent manual directly during normal work, since AI agents read it for themselves. At
most, an agent explaining what it is doing or answering `$farhelm help` might say "approval card" while Farhelm's window
shows an "approval dialog". I see the dialog right in front of me, immediately know what the agent means, and move on.

#### Decision

Leave the wording in the built-in agent manual alone for now, and replace "card" with "approval dialog" the next time
the manual is revised for a functional change.

#### Why

Users are not confused or misled when an agent says "approval card", so spending a dedicated PR and review cycle just to
rename nine occurrences in `crates/farhelm/src/agent_instructions.rs` is pure churn. At the same time, the manual is
updated frequently for real changes, so folding the cleanup into the next functional revision keeps agent terminology
aligned with the app at virtually zero extra cost.

#### What the user would still run into

- Until the next functional edit to the manual, agents may occasionally refer to the approval dialog as an "approval
  card" in chat summaries or `$farhelm help` replies. Removing this immediately would take a small standalone wording
  PR; it is avoidable and small because typical users will not be confused or bothered.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q3: C, final answer

#### As the user

I do not read Farhelm's built-in agent manual directly. At most, an AI agent summarizing a waiting command or answering
`$farhelm help` says "approval card" while the approval dialog is open right in front of me. I immediately understand
what it means and move on.

#### Decision

Leave the wording in the built-in agent manual alone for now, and replace every mention of "card" with "approval dialog"
together the next time the manual is revised for a functional change.

#### Why

Even though agents can echo manual wording to users, the practical harm is negligible—no user is misled or stuck when an
agent calls a visible approval dialog a "card". Spending a dedicated plan, PR, review gate, and landing cycle solely to
rename ~9 internal manual occurrences is poor return on effort, especially when `agent_instructions.rs` already changes
regularly and has queued functional items that can fold this sweep in cleanly at once.

#### What the user would still run into

- Until the next functional revision of the manual, agents may occasionally refer to the approval dialog as a "card" or
  "approval card". Fixing this immediately takes a standalone wording PR; it is avoidable and small because typical
  users are not confused or bothered.

#### Doubts

None.

#### What changed

Held Option B. Member B's best point—that agents paraphrase the manual when answering `$farhelm help` and the diff
itself is small—explains why the wording should eventually match, not why it deserves a standalone PR and review cycle
ahead of the next functional manual edit.

Option: B Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

I can't come up with a realistic situation where I'd notice. My connection to a remote host has already broken, and
Farhelm shows that and reconnects. Whether a helper process on the other machine ended neatly makes no difference to me.

#### Decision

Leave it as it is.

#### Why

It needs two things at once: the connection has failed, and the helper's error output is already closed. By then the
work is over and nobody receives the message or the exit status. Nothing is lost, and the user sees the same disconnect
either way.

The fix would be about one line, but it would still need a change, a review and a landing. If someone edits that code
for another reason, they can include it.

#### What the user would still run into

None.

#### Doubts

I read the code and didn't reproduce the crash.

The brief cites a decision about rare harmless glitches that isn't in this copy. I began fetching it from Git history,
then stopped and didn't read it, so I give it no weight. The decision about internal loose ends is here, but it's less
one-sided than the brief says: it fixed six small items and dropped six. My answer rests on there being no effect.

Option: A Confidence: confident Limits: none

### Q4: A, final answer

#### As the user

I still can't come up with a realistic situation where I'd notice. What I do care about is that Farhelm sees a broken
connection promptly, instead of showing me a frozen terminal.

#### Decision

Make the helper always exit promptly when its connection fails, even if it can't print its last message. Include this
one line in the Q2 follow-up instead of planning it separately.

#### Why

The code deliberately ends the process at this point. Its own explanation says that returning normally can leave the
helper hanging, so that a crash on the other machine "turns into a silently frozen terminal". A crash while printing the
last message skips that deliberate exit.

I don't expect this in practice. When a connection ends, the helper's input normally closes together with its error
output, so nothing is left to hang. Member C's reading of the other end supports that.

But the fix is one line, the function for it now exists in the same program, and Q2 already changes that program for the
same kind of fault. The maintainer accepted similar small corrections among the internal loose ends.

#### What the user would still run into

None.

#### Doubts

If the Q2 follow-up isn't planned, I wouldn't schedule this on its own.

#### What changed

I moved from A to B. I had said it makes no difference how the helper ends. Member B is right that a crash can bypass
the exit that prevents a hang. The possible harm is therefore larger than I assumed, although still very unlikely.

Option: B Confidence: confident Limits: none

### Q4: B, first answer

#### As the user

A remote host disconnects while I'm working. I want Farhelm to notice promptly and reconnect. I can't think of a
situation where I'd personally care which error code a helper returns after its connection and error output have both
gone away.

#### Decision

Make the helper exit promptly on connection failure even when it cannot print the explanation.

#### Why

The brief overlooks a reason the helper explicitly exits the process. Its input reader can still be blocked when the
other direction fails. The code explains that unwinding through the runtime can wait for that reader, keeping the
connection open and delaying detection of the failure.

A panic on the last diagnostic bypasses precisely that explicit exit. I haven't established that an ordinary SSH
disconnect leaves the input reader open while closing error output. But the helper also has a watchdog specifically for
connections where an intermediary keeps input open.

A fallible diagnostic followed by the existing explicit exit preserves the intended behavior, including the full error
explanation whenever it can be delivered. It adds no new state or recovery policy.

The maintainer-reviewed internal-loose-ends decision actually accepted several similarly cheap corrections. It wasn't a
blanket ruling against them.

#### What the user would still run into

If the diagnostic channel is already gone, its reader cannot receive the final explanation. That is inherent in the
failure.

#### Doubts

I couldn't establish how often the blocked-input and closed-error-output conditions coincide in a real installation. The
fix is small enough that I would take it anyway.

Option: B Confidence: confident Limits: necessary

### Q4: B, final answer

#### As the user

A remote machine disconnects. I want Farhelm to detect the failure promptly and recover. I wouldn't care about the
helper's exit code, and I can't identify an ordinary disconnect where its final diagnostic would change what I see.

#### Decision

Make the final diagnostic best effort so the helper still exits promptly. Include this in the closed-output cleanup from
Q2.

#### Why

The helm continuously reads the SSH child's error output, including after reaching its logging limit. That is strong
evidence against a routine user-visible failure. It also tears down the child when the connection loses its last owner.

However, the helper deliberately bypasses ordinary runtime shutdown because an input reader can remain blocked. A failed
diagnostic can bypass that deliberate exit. The error reader can itself fail, and the local SSH child's streams don't
establish an unconditional guarantee about every remote helper's streams.

The correction preserves the existing diagnostic when someone can receive it and the existing exit behavior when they
cannot. It needs no new behavior elsewhere. I wouldn't open a standalone PR for this, but Q2 already warrants work on
the same failure pattern.

#### What the user would still run into

A diagnostic cannot reach a reader that has disappeared. That is unavoidable.

#### Doubts

I found no demonstrated instance where this delayed a normal Farhelm reconnect.

#### What changed

C's examination of error-output drainage lowers my assessment of the practical risk. It doesn't establish that a failed
diagnostic can never coincide with blocked input. The explicit shutdown requirement and negligible incremental cost
still favor the correction alongside Q2.

Option: B Confidence: confident Limits: necessary

### Q4: C, first answer

#### As the user

I cannot construct a realistic situation where a user notices this. The helper is an internal background process
carrying a remote host's SSH connection; by the time its error output is closed, the connection is already dead, nothing
reads its error output, and nothing inspects its exit code.

#### Decision

Leave the remote-host connection helper as it is.

#### Why

Checking `crates/farhelm-helm/src/transport.rs` confirms that the helm continuously drains the SSH helper's stderr until
the entire connection and child process are torn down (`relay_process_stderr` never closes stderr early even past the
warning budget). So stderr is closed only when the SSH session is already gone—meaning stdin is closing too (preventing
any runtime-drop hang), the panic text cannot be printed anywhere, and no caller distinguishes exit code 101 from 1.
Consistent with prior council decisions on internal loose ends, zero user impact does not justify a follow-up PR.

#### What the user would still run into

None.

#### Doubts

None.

Option: A Confidence: confident Limits: none

### Q4: C, final answer

#### As the user

When a remote host disconnects, Farhelm tells me and reconnects. I cannot think of a realistic situation where I notice
how an already-disconnected background helper process on the remote host exits after its error pipe is closed.

#### Decision

Leave the remote-host connection helper as it is.

#### Why

Member B is right that `stdio_proxy` calls `std::process::exit(1)` specifically to avoid unwinding into `Runtime::drop`
while `tokio::io::stdin()` is blocked. However, checking both code paths shows that panic and blocked-stdin cannot
coincide under Farhelm's SSH transport:

1. `relay_process_stderr` in `crates/farhelm-helm/src/transport.rs` continuously drains stderr until the entire SSH
   child is dropped and killed—it never closes stderr early.
2. In the silent-gateway watchdog case (`stdin_idle_limit`), the remote `sshd` has not seen a disconnect yet, so its
   stderr pipe is still open and the single ~80-byte error line writes cleanly before `exit(1)`.
3. When `sshd` does close the channel, it closes stdin alongside stderr, so unwinding does not block on stdin anyway.

With no realistic trigger in Farhelm, a standalone PR is unnecessary churn.

#### What the user would still run into

None.

#### Doubts

None.

#### What changed

Held Option A. Member B raised the strongest possible counterargument—the runtime-drop hang on blocked stdin—but
verifying how `relay_process_stderr` and the idle watchdog actually interact with `sshd` confirms that closed stderr
with open, blocked stdin does not happen under Farhelm's transport.

Option: A Confidence: confident Limits: none

### Q5: A, first answer

#### As the user

My agents' commands now give clearer refusals, keep working when nobody reads their error output, and no longer risk
disconnecting a host with a huge link. I can't think of an ordinary situation where these changes leave me worse off or
stuck.

#### Decision

Nothing more is needed beyond Q1 to Q4.

#### Why

I read the report and the main code changes, and they do what the plan promised. Three points were left to judgment, and
I'd accept each:

- **An extra limit on a template's number key.** It closes the same disconnect as the link limit, and a valid key is one
  digit anyway.
- **The fix for long thoughts is 104 lines against a limit of "about 100".** That is within the meaning of "about", and
  the report says so openly.
- **Two notes for developers.** One is that the link message spells out its limit beside the constant, which a test
  guards. The other is that a future template field could be added without a limit. All of today's fields have one.

The warning before a session restarts itself can still stop the command if nobody can read it. That is reasonable,
because nothing has been sent yet.

#### What the user would still run into

None beyond Q1 to Q4.

#### Doubts

I read the changes and ran nothing. For test results I rely on the report.

Option: A Confidence: confident Limits: none

### Q5: A, final answer

#### As the user

An agent asks to start a session in a new paid sandbox, and I approve it. If the agent's tool stopped listening
meanwhile, the agent might ask again. I'd then see a second approval for the same thing, with the first session already
in my list. I'd probably press Deny.

#### Decision

Nothing more is needed beyond Q1 to Q4.

#### Why

I checked Member B's case. The crash is real: if the normal output is closed, the new session's ID is lost and the
confirmation line never appears. Three things keep the harm small:

- A new sandbox or container always needs my approval, whatever the host's settings. A second paid one can't start
  unseen.
- For ordinary hosts, the manual tells agents to use a retry key, so repeating the request returns the same session.
- For sandboxes, it tells them to check the session list before trying again after an unknown outcome.

It also needs a tool that closes only one of the two outputs and still acts on the result. Nobody has shown one that
does. If the caller closed the normal output, it can't expect the ID to arrive there.

#### What the user would still run into

An agent might ask twice for the same session. Avoiding that would take a clear "it worked, but I couldn't print the
result" message on the error output. A typical user is unlikely to meet this, and the second approval gives them the
chance to stop it.

#### Doubts

If an agent's tool turns out to do this routinely, the message is worth adding. It would fit in the Q2 follow-up.

#### What changed

The decision stands. I had missed this case and now count it as a small limit. The second approval is what keeps it from
costing the user money unnoticed.

Option: A Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

My agent starts a helper session that needs my approval. While I'm away, the tool collecting its answer stops listening.
I come back and approve the launch. The session appears, but the agent gets a command failure and may try again. For a
new paid sandbox, that could leave me paying for two.

I'd want the agent to know that the launch succeeded, or at least that it should check before repeating it.

#### Decision

Follow up on commands that successfully change something but then fail to deliver their result. When the error output
still works, tell the caller what succeeded and how to recover the result before retrying.

#### Why

The landed fix protects notices on stderr. The actual success replies still use printing operations that can panic on
stdout failure. Create and Clone print the new ID before their human-readable confirmation. Delete prints its
confirmation before any cleanup warning. A failed first write can prevent the useful second message from appearing.

These deserve different handling from Q2. A script expecting a new session ID should receive an output error if Farhelm
couldn't deliver it. The diagnostic should distinguish that failure from a refused launch and preserve the ID when
possible. Recipe launches make this particularly important because they don't accept retry keys.

I found no additional correction needed for the prompt, JSON, recipe, link or transcript changes. The two landing notes
concern future edits.

#### What the user would still run into

If both outputs disappear, the command cannot deliver the answer through either. The caller has to check the session
list before retrying.

#### Doubts

I couldn't establish how commonly agent tools abandon stdout while leaving the command running and stderr readable.

Option: B Confidence: unsure Limits: necessary

### Q5: B, final answer

#### As the user

My agent launches a sandbox and waits for my approval. By the time I answer, the tool collecting its result has stopped
listening. The sandbox starts, but the agent sees a failed command. If it tries again without checking, I could end up
paying for two sandboxes.

I want the agent to distinguish a failed launch from a successful launch whose answer couldn't be delivered.

#### Decision

Follow up on successful commands that change something but cannot write their result. Where error output remains
available, report what succeeded and preserve enough information to recover without repeating the action.

#### Why

The landed fixes correctly protect the notices surrounding a successful request. The result itself still has a separate
failure path.

Create and Clone print the new session ID before their human-readable confirmation. Delete prints its success reply
before any cleanup warning. A failed first write can prevent the useful second message from appearing.

Unlike a listing, a missing result matters to the caller. The command should report an output failure while making clear
that the operation succeeded. Recipe launches deserve particular care because they don't accept retry keys.

The other members' assessment of the planned changes, including the extra key bound and transcript fix, is sound. This
is an additional finding.

#### What the user would still run into

If both output channels disappear, the caller must recover through the session list or a supported retry key. No
diagnostic on those channels can reach it.

#### Doubts

I haven't established how often agent tools close only stdout while leaving the command running. A separate triage
assessment of this case is reasonable.

#### What changed

Neither answer addressed the ordering of the success reply and subsequent diagnostic. Completing the plan's stated
outcomes doesn't resolve that distinct failure. I retain the recommendation and my uncertainty about its priority.

Option: B Confidence: unsure Limits: necessary

### Q5: C, first answer

#### As the user

Across the landed fixes—commands surviving closed error pipes, `farhelm licenses` quitting a pager cleanly, connection
errors showing OS reasons, long non-ASCII prompt files reporting the size limit instead of invalid UTF-8, JSON listings
escaping invisible characters, accurate clone help and agent manual wait lists, host names in checkout settings, named
flags on recipe refusals, oversized links refused on the host, and long control-character thoughts surviving
restarts—everything behaves as promised.

#### Decision

Nothing else needs to happen beyond what Q1–Q4 already cover.

#### Why

Reviewing all six commits (`11a354a02`, `bf7813ddd`, `e1e44a9c8`, `c4a2792e6`, `0f6d7a84f`, `981d0a885`), the plan, and
the report shows every planned outcome was implemented cleanly with matching tests and spec updates. The small additions
made during execution—bounding template shortcut `--key` length on the supervisor alongside the URL bound (six lines
plus a test) and landing PR 6 at 104 lines against an "about 100" estimate—are sound and need no follow-up. The landing
reviewers' two internal hygiene notes (`URL_TOO_LONG` spelling out 4096 with a test guarding drift, and future
`AgentVerb` fields needing manual bounding) have no user-facing effect today.

#### What the user would still run into

None beyond the items already addressed in Q1–Q4.

#### Doubts

None.

Option: A Confidence: confident Limits: none

### Q5: C, final answer

#### As the user

Everything `agent-commands-answer-cleanly` promised—surviving closed error pipes, clean pager quits on
`farhelm licenses`, OS reasons on broken host connections, accurate oversized non-ASCII prompt refusals, escaped JSON
listings, truthful clone help and agent manual wait lists, host names in checkout settings, named recipe refusal flags,
host-side link bounds, and intact long control-character thoughts—works as described.

#### Decision

Nothing else needs to happen beyond Q1–Q4.

#### Why

All six commits cleanly deliver the eleven outcomes plus the six-line `--key` length bound on the supervisor. Member B's
concern—a mutating command like `create` panicking on a closed stdout while stderr stays open and causing a duplicate
paid sandbox launch—requires an unrealistic half-closed pipe: normal agent tools that time out kill the child process
(or close both streams), rather than closing only stdout while leaving `farhelm` alive for minutes and reading stderr.
And `agent_instructions.rs` already instructs agents to check `farhelm agent sessions` before retrying a recipe launch
after any unclear or failed command.

#### What the user would still run into

None beyond Q1–Q4.

#### Doubts

None.

#### What changed

Held Option A. Member B's scenario of a broken stdout pipe on a one-line `create` reply while stderr remains actively
read by an agent tool is too contrived to warrant a follow-up (Member B was unsure how often it could occur), and
existing retry guidance already covers interrupted recipe launches.

Option: A Confidence: confident Limits: none
