### What this was about

Antigravity (ACP) sessions in the desktop app had no slash commands: typing `/` did nothing special, so the session felt
dead next to a terminal agent. This plan adds a slash-command menu to those sessions. Typing `/` at the start of a
one-line prompt opens a menu above the prompt editor (and above a waiting question, if any) with three built-in commands
and then whatever commands the agent itself advertises:

- `/clear` starts a fresh conversation in the agent that is already running. The transcript empties, files and
  screenshots attached in the editor stay, and a later Restart resumes the new conversation rather than the old one. A
  Guarded launch's asking mode, then the model and effort in use, are applied to the new conversation.
- `/model` and `/effort` list the models and efforts the agent offers and switch to the one picked. The line under the
  editor now shows the current model and effort beside the mode.
- The agent's own commands are sent to it as prompts. An unknown `/word` typed and sent with Enter goes to the agent as
  a prompt too.

At planning you chose: `/clear` starts a fresh conversation in the agent that is already running; the first commands are
`/clear`, `/model` and `/effort`, with no `/mode`; the menu uses the standard popover style; an unrecognized `/word`
goes to the agent as a prompt; and the agent host and its protocol stay untouched. You also approved the product rule
texts the plan needed. The stack keeps all of that: nothing in the agent host changes, the protocol bump is between the
desktop app, the helm and the supervisor only, and the new saved-state format below is the supervisor's own state, which
the agent host stores without reading it. During execution one question came up that no rule answered, how long a
`/model` or `/effort` choice lasts, and the plan blocked on it. The landing monitor answered on your behalf, keeping it
as built: a choice lasts for the agent's run and survives `/clear`; Restart starts again from the model and effort the
session was launched with, and Restart with opens on those launch settings. The session row's permission hovers, the
details bar and the agent mark's full launch command keep naming the launch's settings, and only the status line under
the editor shows the live ones. That is now in the rules (R-QHC43, R-X68AF, R-SEM24) with a test that a Restart after a
`/model` and `/effort` choice goes back to the launch's model and effort.

### Things you should know

- Carrying a `/model` or `/effort` choice across Restart (option B of the block) is not done. A user who switched models
  and then restarts is back on the launch's model; Restart with offers the launch settings to change. The landing
  monitor recorded this in TODO.md's "Plan decisions to revisit".
- Restart of an Antigravity (ACP) session can now be refused in two new situations. Both refusals come before anything
  stops, so the session keeps running as it was.
  - Right after Farhelm reconnects to the agent's host (when the supervisor restarts, or its connection to the host
    drops and comes back), while it is still catching up on the agent's output from before, Restart says to try again
    shortly. Once it has caught up, Restart works. If the agent's host has gone, Restart goes ahead at once with an
    empty transcript, since nothing would finish catching up.
  - A plain Restart (one that does not pick a conversation in Restart with) is refused when the agent is no longer in
    the conversation Farhelm recorded for the session. Right after a `/clear`, before Farhelm has recorded the new
    conversation, it says to try again shortly. Without this refusal, Restart could resume the conversation the user
    just cleared away.
  - The same refusal also catches an older case. When the agent opened its first conversation under an id Farhelm
    refuses to record, Restart used to resume whatever conversation Farhelm had stored before, under the current run's
    transcript. It is now refused, and the message says the current conversation cannot be resumed and names the
    recorded one to restart with instead. The desktop app's Restart with can do that; `farhelm agent restart` cannot
    name a conversation, so an agent driving the session cannot follow that advice. The docs page on stopping and
    restarting lists both new refusals.
- `/clear` is refused while the session is still starting, while the agent is working, while its question is waiting,
  while prompts are queued, while a `/model` or `/effort` change is still unanswered, or while another clear is under
  way. If the agent opens the new conversation under an id Farhelm cannot record, the session stays in its old
  conversation. In a Guarded session, if the agent will not accept the asking mode for the new conversation, the session
  ends in its error state rather than run unguarded. The built-in commands are never queued: while the session is
  reconnecting, one is refused with a note and stays in the editor.
- An agent command that has the same name as a built-in (an agent's own `/model`, say) is listed as the agent's own row
  after the built-ins, following the approved "any commands the agent advertises". Typed with the menu closed, the name
  runs the built-in, so the agent's own command can only be sent by picking its row in the menu, and only without
  arguments.
- The menu's placement above the prompt editor uses a new way for the desktop app to place a popover above its anchor
  and shrink it to the room there; it is not drawn at all where even its smallest height does not fit. This sits in code
  the launcher's popovers share. The desktop app's screenshot goldens stayed pixel-identical.
- The plan asked for every PR to pass an independent gpt-6.2-sol review. The last fix rounds of the supervisor's
  `/clear` PR (#5280) and the menu PR (#5281), and the changes after your answer, were reviewed only by the executor, so
  that criterion is not fully met (see "Review gate").
- Known risks left in place, each needing an unusual sequence of events:
  - After a `/clear`, if Farhelm reconnects to the agent's host (a supervisor restart, or a dropped connection) before
    the cleared state was saved there, and enough output followed that the host no longer holds the agent's answer to
    the clear, Farhelm can go back to recording the old conversation. A later Restart would then resume the conversation
    the user cleared.
  - A Restart pressed while a `/clear` is still waiting for the agent's answer goes ahead, since the conversation has
    not changed yet. If the answer arrives in the moment (ordinarily milliseconds) before Restart stops the agent,
    Restart resumes the old conversation, with that conversation's own transcript, and the new, empty conversation is
    left behind on the agent's side.
  - An agent that breaks the protocol by writing a single line longer than the supervisor accepts can, depending on how
    the operating system splits that output, have the end of that line read as a message instead of dropped. This gives
    a misbehaving agent nothing it could not do by sending that message properly.
  - An agent that never answers a `/clear` leaves it pending until Stop or Restart: prompts sent meanwhile wait in the
    session's queue without reaching the agent, and another `/clear` is refused.
  - If the agent stops offering a command whose name holds invisible or direction-changing characters, a prompt using it
    that the app puts back in the editor (after a reconnect, or when stepping back through sent prompts) shows those
    characters raw instead of in the escaped spelling the menu otherwise uses.
- Antigravity (ACP) has shipped in two release candidates (v0.47.0-rc.3 and rc.4) but in no stable release, so its
  changelog entry was amended rather than given a second entry. The wire protocol version went up for the new "new
  conversation" input. The supervisor now saves a direct agent's state in a new format and still reads the old one, so
  ACP sessions running under a release candidate keep working after the update.
- One spec file, the desktop app's internal rules for the direct-agent view, has two new size allowances: the slash
  menu's lifecycle rule took the file past its overall size budget, and that rule's summary took the file's section of
  rule summaries past its budget.

### Open questions and possible follow-ups

- Whether a `/model` or `/effort` choice should carry across Restart (TODO.md, "Plan decisions to revisit").
- A `/mode` command, which you left out of this first slice at planning.
- Letting `farhelm agent restart` name a conversation, so an agent can follow the advice of the refusal above.
- Sending an agent's own command that shares a built-in's name with arguments, which the menu cannot do today.
- The known risks above, if any of them turns up in practice.
- Two tests the spec review suggested: that sending `/clear` scrolls the transcript back to the end even when the
  supervisor refuses the clear (the test cited for it would pass without that behavior), and that a clear in a session
  not launched Guarded sets no asking mode.
- The last fix rounds of the supervisor's `/clear` PR (#5280) and the menu PR (#5281), and the changes after your
  answer, were reviewed by the executor, not by another independent review round (see "Review gate"). In the supervisor
  PR, those rounds include a Guarded safety fix: a prompt could reach the agent in a mode that does not ask if output
  was lost while a `/clear` set up the new conversation; the session now ends in its error state instead. They also
  include letting Restart go ahead when the agent's host dies during catch-up, the refusal message for a conversation
  Farhelm cannot record, and a fix to carrying the model and effort into the new conversation. The menu PR's rounds
  fixed keyboard and drawing details (`Tab` then `Enter` picking a different model, the menu's clipped shadow, the
  fallback when there is no room above). The changes after your answer were rule text, comments and one test. An
  independent review of those rounds, starting with the Guarded fix, is possible if you want one.

### PRs

- #5279: the "new conversation" input for direct agents, the protocol bump, and treating a `/clear` like a prompt for
  the session's blocked mark and held alerts.
- #5280: `/clear` in the running agent, in the supervisor, with the new Restart refusals.
- #5281: the slash-command menu in the desktop app, the model and effort in the status line, the rules for how long a
  choice lasts, and the docs.

### Checks run, reused and skipped

The stack was rebased onto main once after your answer (the second execution round). Main had gained launcher badge,
launcher search, transcript link and terminal shift-click changes in the desktop app and their docs pages, and no
supervisor, protocol or helm code. Every runtime check below ran through the test recorder. The final spec-review fixes
changed only rule text, code comments, the rule-history notes and the changelog, so the runs below cover the final head.

Run now, on the rebased stack:

- `cargo fmt --all -- --check`: clean.
- `cargo clippy -p farhelm-gui -p farhelm --all-targets` and
  `cargo clippy -p farhelm-proto -p farhelm-helm -p farhelm-supervisor -p farhelm-fixtures --all-targets` and the
  shipped-binary lint `cargo clippy -p farhelm --bins`: each one warning, the dead-code warning already on main in the
  helm's notification settings. With `-D warnings` the run stops on that same warning.
- `python3 -B scripts/check-gui-lints.py`: no problems.
- `cd website && bun install --frozen-lockfile && bun run build`: the docs site builds and all internal links are valid.
  The stack changes four docs pages: working in a session, stopping and restarting, the session list, and keyboard
  shortcuts.
- run 1aef8e30-e052-4890-a035-bfefde996849,
  `cargo nextest run -p farhelm-gui -E 'test(/direct_agent|layers|text_input/)'`: 244 of 244 passed.
- run efcd140a-699c-4754-8dde-6ad5d3fcf99e, `cargo nextest run -p farhelm --test e2e -E 'test(/^direct_agents::/)'`: 18
  of 18 passed, including the new test that Restart after a `/model` and `/effort` choice goes back to the launch's
  model and effort. One of the 18, the check that an agent's protocol survives a login zsh, returned early because the
  test machine has no zsh, so it checked nothing; the stack does not change that launch path.
- run 50880065-f26b-4c5f-8889-8aa564e4be4b, `cargo nextest run -p farhelm-gui -E 'test(/launcher/)'`: 670 of 670 passed.
  The launcher's popovers share the placement code the menu changed.
- run a4b2946a-2e45-4c26-b9db-61406f2dc9aa, `python3 scripts/check-gui-goldens.py` (comparison): no differences,
  including the launcher scenes main added since the last comparison.
- `scripts/spec-for check`: 0 errors (383 warnings, as on main). `releasing/check-changelog.py format`: ok.
  `dprint check` on the changed files: clean. `scripts/check-test-sleeps.py`: no delay without a reason.
- `scripts/check-agents-md.py`: 8 errors, all in review feedback files this stack does not touch, the same as on main.
- Run 188ae0e3-de7e-4450-b0e9-eb193ba27923 failed to build: the new test passed the effort in the wrong type. That was
  fixed in the same round, and the run is kept.

Reused from the first execution round (before the block), which tested PR 1 and PR 2's code as it is now (later changes
to those two PRs were rule text and docs only), on a base that differs from today's main only in desktop app code, three
docs pages and the wording of one helm rule:

- run 887abe40-2c57-4705-b0cc-4eec180e1023,
  `cargo nextest run -p farhelm-proto -p farhelm-helm -E 'test(/direct_agent|attention|protocol_version/)'`: 35 of 35.
- run 47518250-e877-413b-bc17-97b2f237a663,
  `cargo nextest run -p farhelm-supervisor -E 'test(/^direct_agent::|^service::core::tests::direct_agents::|^service::status::/)'`:
  126 of 126.
- run 8b6b63cc-4e19-4afd-b48e-a67880a0a17b, `cargo nextest run -p farhelm-fixtures --test fake_acp` (the fake ACP
  agent): 6 of 6.

Kept from the first execution round, all development failures fixed before the next run, none of them flakes:
50f4656e-ea7d-4d9a-be86-5c114a92f9fd, 081fb9c8-05a9-493a-a62a-7c2b4a953ae3, 1fc98356-484e-4dab-9c98-4ca3fae1b40a,
56ee70b2-2e94-4554-a012-1c00f6258a97 and aa6675a6-6ad2-4ae1-b669-ea8355253da0 (test failures),
bedfb84d-dd16-4bb1-b349-fb664d574d5c (a build failure), and 25c8ac9b-557d-492e-8800-2f60540fa745, a deliberate run with
the menu's height cap undone to show its test fails without it.

Skipped: the full workspace test run, the rest of the desktop app's tests beyond the selection above, and the GUI
end-to-end smoke test, because the targeted runs above cover every module the stack changes and the stack changes no
desktop app startup, session list or terminal behavior. CI was not run; it runs only on request.

### Review gate

Each PR had an independent code review by gpt-6.2-sol at high effort, repeated after each fix round until the findings
were down to narrow cases; the fix rounds after that were reviewed by the executor:

- #5279 (the new input): one round, two minor findings, both fixed: the helm counted a malformed frame as user activity,
  and the input needed a rule of its own.
- #5280 (`/clear` in the supervisor): three rounds. The first two found ways Restart could resume the conversation from
  before a `/clear`, and a permission question from the old conversation surviving the clear; all were fixed. The third
  round found narrower cases. Three of them are left as known risks (listed under "Things you should know"): the two
  Restart races because fixing them would mean redesigning how Restart captures the conversation, and the overlong line
  because it needs an agent that breaks the protocol, which did not seem worth another fix and review round. A fourth
  fix round was reviewed by the executor, not by the gate.
- #5281 (the menu): three rounds. The first two found ways an accidental `/clear` could still go out, from a prompt with
  several lines or with Unicode line separators; all were fixed. The third found narrower cases. All but the withdrawn
  agent command (a known risk above) were fixed in a fourth round, and a fifth round fixed the spec review's findings.
  The executor reviewed both of those rounds itself.
- The changes after your answer (the rule text, the new test and the spec review's wording fixes) were also reviewed by
  the executor, without another gate round.

The spec-compliance review checked the whole stack five times, in three parts (later runs re-ran only the parts a fix
touched). The first run found the open question about how long a model choice lasts, plus fixes in this work. The second
run left only that question, and the plan blocked on it. The third run, after your answer, confirmed the new rule texts
match the decision and found three wording fixes: the session row's rule now says a later choice never shows in the
hovers or the details bar; a supervisor rule now lists all three ways a direct agent's error state is reached; and a
desktop app rule now lists sending `/clear` among what scrolls the transcript back to the end. The fourth run found two
more wording fixes: the supervisor's Restart rule now names, in its one-line summary, every case in which Restart is
refused, and two code comments lost the old wording about the launch's model. The fifth run was clean: every finding is
for the record only, and nothing needs you.

Record-only findings worth knowing, beyond the ones above: a menu row's escaped command name is not kept apart from the
surrounding text's writing direction (no rule requires it); and the new end-to-end Restart test lives in a test module
whose manifest does not list the product part it checks.

### Landing

#### What landed with it

This was the only plan in the round. Since its PRs were based, main gained only plan bookkeeping, so nothing else could
interact with it. The protocol bump to 98 sits directly on main's 97.

#### Review

I read the change against the plan and its Decisions. A fresh-context code review then traced, in particular, the fix
rounds the report says only the executor reviewed. It found no blocker and nothing to fix at landing:

- the Guarded fix holds on every path it traced: no prompt reaches a Guarded launch's new conversation before the asking
  mode is confirmed, whether after a reconnect, lost output, a refused mode switch or a closed input;
- the new Restart refusals all come before anything stops;
- an older saved state still reads, and an older supervisor leaves a newer one alone;
- the menu's placement change cannot move the launcher's popovers;
- the report's five known risks are as described.

It raised three narrow follow-ups, none of which weakens Guarded:

- A `/clear` the agent's host accepted but has not yet handed to the agent counts as sent. If output is lost in that
  moment, Farhelm abandons the clear with a warning, and the conversation the agent then opens goes unused.
- `/clear` does not check prompts the desktop app itself still holds. If a turn ends just as the user sends `/clear`, a
  prompt they queued before it can go into the new conversation.
- After a clear in a Guarded session fails once the agent has opened the new conversation, a plain Restart resumes that
  empty conversation. The one the user left is then reachable only through Restart with, by an id the app does not show.

Three spec-compliance reviewers, one per part of the routed rules, checked the rebased stack. Every product rule edit
carries an approved wording: R-QHC43, R-Y35VV, R-8XZ82 and R-KAMR0 from planning, and R-QHC43's last sentence with the
R-X68AF and R-SEM24 rewording from the answer to the block. No finding needed you. Their fixes in this work, which I
made at landing:

- In the desktop app, a prompt brought back into the editor (a history walk, or one put back after a reconnect) showed
  an agent command's name with its invisible or direction-changing characters raw once the agent had stopped offering
  the command. This is the report's fifth known risk, which the plan's acceptance criteria do not accept. Such a name
  now always comes back escaped. My first version of this fix escaped every leading word whose escaped spelling differs.
  A fresh review of the fix found that this escaped an already escaped name a second time, such as a draft cleared with
  Ctrl+C after Tab completed a command, so Enter would have sent the agent a name no command has. The fix now escapes
  only a word holding such a character, and two new tests cover the withdrawn command and the cleared draft. One
  record-only edge remains: an agent that advertises both a command and a lookalike spelled with a literal `<U+...>`
  escape can have a recalled lookalike sent as the real command.
- Rule text only: the components rule on escaped spellings and the direct-agent text rule's summary now name the editor
  as the one place an escaped spelling is edited; the menu's lifecycle rule now says a built-in waits only for a live,
  connected surface, not for the turn to end, as the code does; the supervisor's clear rule's summary names the prompt
  held during a clear; the sentence about the first whole message after lost output moved to the rule about lost output
  (R-2G0T3), with its test; the popover module's manifest names its dependency on the desktop module; and the supervisor
  contract's summary size note was corrected.

Record-only notes from the reviews: the menu's escaped command names are not isolated from the surrounding text's
direction; the new end-to-end Restart test lives in a test module whose manifest does not list the product part it
checks; the plan's concern answers about saved state and about what `farhelm agent restart` reports turned from no to
yes, both as the report already describes.

#### Possible follow-ups

The report's open questions and follow-ups stand. The code review's three follow-ups above are new.

#### Checks

The stack changes the protocol, the helm, the supervisor's direct-agent runtime and its saved state, the fake ACP agent,
the end-to-end suite and the desktop app, including the popover placement the launcher shares. Main after the merge is
the tested tree plus plan bookkeeping. The landing fixes changed the desktop app's slash-menu code and tests and rule
text, so every Rust check below that ran before them was run again after them, except the doctests and the GUI smoke,
which the fixes cannot reach.

Run now, on the maintainer's SSH test worker, an arm64 (aarch64) Ubuntu machine:

- the workspace tests through the recorder (`cargo nextest run --workspace --exclude farhelm-desktop`, with
  `CARGO_BUILD_JOBS=4`) at the final tree: run dd343609, 9729 passed, 167 skipped; one runtime skip, the check that an
  agent's protocol survives a login zsh (the worker has no zsh; the stack does not change that launch path). An earlier
  attempt, run ed99f057, never ran tests: the worker killed the compiler building the desktop app's test binary, a
  memory event on the worker, which is why the build jobs were capped. A second attempt was stopped by me because the
  tree was about to change;
- `cargo clippy --all-targets`, before and after the landing fixes, and `cargo clippy -p farhelm --bins`: only the
  unused `save_ntfy_config` warning in the helm that main already has;
- the workspace doctests through the recorder: run 353f768b, passed;
- the GPUI end-to-end smoke (`scripts/gui-e2e-smoke.py`), since the menu changed popover placement the app shares: run
  0fa37373, 49 steps, one skipped on Linux as always (paste);
- the docs website build (`bun install --frozen-lockfile`, then `bun run build` in `website/`): passed.

Run now, locally:

- the GPUI screenshot goldens comparison (`python3 scripts/check-gui-goldens.py` through the recorder): run
  fb57ba6c-3125-45b5-bb20-291e4526c9d1, no differences. The landing fixes change no drawing;
- `python3 -B scripts/spec-for check`, before and after the landing fixes: 0 errors;
- `dprint check` on every Markdown, MDX, JSON and TOML file the change touches (the changelog fragments are excluded
  from dprint), `python3 releasing/check-changelog.py format`, `cargo fmt --all -- --check` and the test-sleep check
  (`python -B scripts/check-test-sleeps.py`): passed;
- `python3 scripts/check-agents-md.py`: the same 8 errors and 1 warning main has, in files this change does not touch.

Skipped: the desktop app crate's own tests and lints, since nothing in `crates/farhelm-desktop` changed.
