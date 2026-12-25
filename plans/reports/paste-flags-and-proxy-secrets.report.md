# Pastes, Claude settings and proxy passwords: report

## What this was about

Three small protections, from three review findings you triaged on 2026-12-24. You were asked whether to close 17 rare
gaps that leave a secret or permission in place, or destroy files and work, and chose "Close them all", each with its
smallest fix. These are three of the 17.

- **Pasting into a terminal.** Text copied from a web page can hide a control character. A hidden Ctrl+C can make bash
  or zsh drop out of the paste and run whatever follows by itself. This is known from public reports about other
  terminals. It was not reproduced in Farhelm, but Farhelm did pass the character on. You decided to drop such
  characters.
- **Claude's `--settings` flag.** Farhelm starts Claude with its own `--settings`, which is how it follows the
  conversation. If you put a `--settings` of your own in Custom permission flags, one of the two could be lost with no
  message. You decided to refuse the flag with an explanation.
- **Proxy passwords.** When a container command fails, Farhelm shows the error and hides proxy logins in it. A password
  containing `#`, `?` or `/` was not recognized and stayed visible. You decided to hide everything before the `@`.

All three problems still existed when the work started, and all three are fixed.

## Things you should know

**Pastes**

- A paste into a terminal now loses every ASCII control character except tab and line breaks. Visible text, tabs and
  line breaks arrive as before. Typed keys, including Ctrl+C, and **Paste via file upload** are unchanged.
- The filter runs in the supervisor on the machine where the session is. A remote host keeps passing the characters on
  until its supervisor is updated.
- A paste that contains line breaks can still run commands in a program that does not ask for bracketed paste. That was
  outside this plan: you decided on hidden characters only, and line breaks are a visible part of the text.

**Claude's `--settings`**

- Both spellings (`--settings value` and `--settings=value`) are refused before anything starts, with this message:
  "Remove the --settings option from Custom permission flags. Farhelm uses --settings itself to follow the conversation.
  Put your settings in Claude's own settings files instead."
- Sessions that already have the flag are not fixed. They still start with both `--settings`, so one of the two can
  still be lost with no message. That applies to plain Restart, plain Replace, and an agent copying the session with
  `farhelm agent clone` or `farhelm spawn --inherit-agent`. The plan left this alone because those reuse the stored
  command unchanged. Clone, Replace with… and Restart with… put together a new launch, so they are refused until the
  flag is removed. Saved templates and recent setups with the flag are refused when used.
- `--setting-sources`, words after a bare `--`, and other agents' `--settings` are accepted as before. So is
  `--settings` in a wrapper or in a command you write yourself. In your own Claude command the two flags can still
  clash. That was outside this plan, because Farhelm does not read commands you write.
- Which of two `--settings` flags Claude honors was not checked. An existing rule and code comments say only the last
  one counts, while the help of the Claude version the plan looked at says the flag loads additional settings. The
  refusal is right either way, and neither the message nor the new text claims one or the other. The older statements
  were left alone, because nobody has checked which is true and this fix does not depend on it.

**Proxy passwords**

- Recent release candidates of 0.48 showed passwords with any of the three characters. The last stable release (0.47.0)
  hid the whole proxy address, so a password could show there only if it contained `/` and the tool printed it without
  the rest of the address. The changelog note is therefore part of the existing entry about Podman errors, not a fix of
  its own.
- Errors saved before the fix are not rewritten. If a container build failed on one of those release candidates with
  such a password in its error, the password stays in the saved error until a new result replaces it, for example when
  the build is tried again.
- The proxy's address normally stays readable, as you confirmed on 2026-12-19. There is now one exception: a proxy URL
  with an `@` later in its path can have its address hidden too, even without a login. The plan accepted this so that
  passwords containing `/`, `?` or `#` are found.
- A tool that prints only the first part of such an address can still show part of the password. Git does this, for
  example. No step that Farhelm runs in a container uses git through the proxy today, and hiding that part would also
  hide the address of proxies that have no login. The limit is written down in the code, not fixed.
- As before, a password shorter than four characters is hidden only together with the user name, and one that a tool
  prints in another form, such as percent-decoded, is not recognized.

## Open questions and possible follow-ups

- Check which of two `--settings` flags Claude honors, by starting a current Claude with both, and correct the older
  rule and comments if they are wrong. Left over because it needs a run of the real Claude and this fix does not depend
  on the answer.
- Two docs pages are slightly behind: the one about working in a session says pasted text goes straight into the
  terminal, and the one about Claude Code does not mention that `--settings` is refused. Left over because code plans do
  not edit docs pages. A note for the next docs refresh covers each.

Nothing here needs a decision from you.

## The PRs

- #6141: pasted text loses its hidden control characters.
- #6142: Claude's `--settings` is refused in Custom permission flags.
- #6143: container errors hide proxy passwords with special characters.

## Checks run, reused and skipped

Run on Linux, on a rented cloud machine unless noted. All three PRs together unless a line says otherwise.

- `cargo clippy --locked -p farhelm-helm -p farhelm-proto -p farhelm-supervisor --all-targets -- -D warnings`: clean.
- The tests of the changed parts, `cargo nextest run --locked -p farhelm-helm -p farhelm-supervisor --lib` with a filter
  for pastes, terminal input, launches, YOLO, templates and container setup: 236 passed (run
  `a83183d4-c6bd-4bb6-8282-0df55ce60fad`).
- All unit tests of the helm and the supervisor, same command without a filter: 4,679 passed, 14 skipped by design (run
  `377965d6-b36b-4461-864c-00639013c3d3`). Three of the passes ended early because they need a built Farhelm program,
  which that machine did not have: two about installing on a host and one about uninstalling. None of them touches what
  changed here.
- New tests: every ASCII character pasted with and without bracketed paste; a hidden character at a boundary between two
  parts of a paste, inside a line break or inside an end marker; a typed Ctrl+C; the refused and the accepted spellings
  of `--settings`; and proxy passwords with `#`, `?`, `/`, `@` and `://`, with and without a scheme.
- On the development machine: `cargo fmt --check`, the test-sleep check, `scripts/spec-for check`,
  `scripts/check-agents-md.py` and the changelog format check: all passed.
- After the test runs, only the history of a rule, the changelog, a docs note and the triage records changed.

Reused: none.

Skipped:

- End-to-end tests, because none of them pastes control characters or puts `--settings` in Custom permission flags.
- The desktop app's tests and pictures, because the app did not change. It shows the refusal the way it shows any other
  launch error.
- A real shell, a real Claude and a real proxy. The tests check the exact bytes, messages and texts Farhelm produces.
  The reviewer of the third PR did try curl, wget, apt and git with such proxy addresses, which is where the limit about
  git comes from.

## The review gate's outcome

- **Code review** (Opus, high effort, one per PR): no wrong behavior in the first two PRs, only comments and the wording
  of a changelog note. In the third it found that a proxy address without `http://` in front, with `://` inside the
  password, still showed the start of the password. That is fixed and tested. It also found the limit about tools that
  print only part of the address.
- **Review against the written rules**: reviewed, then corrected locally. Each PR was reviewed on its own, the first one
  a second time after a correction, and then all three together by three reviewers, who found nothing to fix. Before
  that, two bookkeeping errors were corrected, neither affecting behavior: a missing link between the paste rule and the
  code that implements it, and a history note that did not say the proxy exception narrows what you confirmed on
  2026-12-19. The rule changes are the three the plan lists, in its wording. Nothing needs a decision from you.
- **Review of the user-facing wording** (Gemini 4 Neon, high effort): clean. The refusal message is the only new text.

### Landing

This plan landed alone. Since it was built, main had gained ten PRs for the desktop app (#6118 to #6125, #6130 and
#6134): protection against accidental answers to Farhelm's own confirmation questions and against accidental clicks on
settings switches and tab close buttons, and faster drawing of long conversations in sessions that Farhelm shows itself
instead of in a terminal. None of them changes how a paste, a refused launch or a container error works or is shown.
Moving the plan onto the new main changed nothing in it, apart from the text around its entries in the archive of triage
decisions, where both sides had added some.

#### Review

Three reviewers read the whole plan against the written rules and against what main had gained. They also looked for
bugs, by reading the code; they ran no tests. They found nothing that had to be fixed, and no bug that the plan adds. I
then made three small corrections and checked them myself, without another review, because they change no behavior:

- The changelog draft about pastes now says that a remote host leaves the hidden characters out only once it has been
  updated. The report already says so.
- The changelog draft about container errors said that a proxy's address "is" hidden when its URL has an `@` in the
  path. It now says "can be", because the address stays readable when a tool prints only the part before the path.
- The written rule about pastes now also names the test that checks that dropping a character changes nothing else in
  the paste.

#### Points the report doesn't mention

- The report says that an `@` in the path of a proxy URL can hide the proxy's address in an error. An `@` after a `?` or
  `#` in the URL does the same. For example, an error naming `http://proxy.example:3128/?u=me@x` no longer shows the
  host. No login is exposed by this.
- The path of an uploaded or dropped file is typed into the terminal as a paste, so it is filtered too. This matters
  only if the folder where Farhelm keeps its files on that machine has a control character in its name. The typed path
  would then be wrong.

#### Leftovers

From the executor, both still open:

- Nobody has checked which of two `--settings` flags Claude honors. An older rule and some comments say only the last
  one counts, and Claude's own help suggests otherwise. The executor left it because it needs a run of the real Claude
  and the refusal is right either way. I left it for the same reasons.
- The docs pages about working in a session and about Claude Code are slightly behind. Plans that change code don't edit
  docs pages, so there is a note for the next docs refresh about each.

From the reviewers, which I left:

- The written rule about hiding proxy logins names the `@` in the path but not the one after a `?` or `#`. It also
  doesn't name the limit in the report about tools that print only the first part of an address. I left the rule alone
  because a rule about secrets should not change without your approval, and it now has exactly the wording that the
  approved plan gave. Only the description is incomplete; the limits are the ones described here and in the report.
- Besides the limits in the report, two rare cases can still show a proxy password. If the proxy setting is mistyped
  with one slash (`http:/`), a tool that prints the password on its own shows all of it. If the saved end of a long
  build log starts in the middle of the login, the rest of the password shows. A proxy user name printed on its own is
  also still shown. I left these because main had all of them before the plan, and they are outside what it set out to
  fix.
- A one-letter proxy user name without a password makes the error hard to read, because every such letter in it is
  replaced. This is also older than the plan and exposes nothing.

#### Checks

The report's test results are from before main's changes, so I ran the tests again. The totals are larger here because
these runs also include the tests of the protocol and of the `farhelm` command.

Checks run now, on the plan rebased onto main. The three small corrections above came after the tests. They touch only
two changelog drafts and one line naming a test, which none of the tests read.

On the test worker (Linux on arm64):

- All unit tests of the protocol, the helm, the supervisor and the `farhelm` command,
  `cargo nextest run --locked -p farhelm-proto -p farhelm-helm -p farhelm-supervisor -p farhelm --lib --bins`; 5,250
  passed, and 15 others are ignored by design (run 0405ba8d-3d11-4a71-8db9-9c02f5cb074f). As in the report, three of the
  passes ended early because they didn't find a built `farhelm` program: two about installing on a host and one about
  uninstalling. None of them concerns what this plan changed.
- The end-to-end tests of starting sessions, wrapper commands, the hooks that follow a conversation, prompts sent to a
  running agent, uploads, restarts of running sessions and messages between agents,
  `cargo nextest run --locked -p farhelm --test e2e` with a filter for those modules; 145 passed (run
  fdc42f2f-4b94-411d-a123-08ee4ee55947). The executor had skipped them. They check that ordinary launches and uploads
  still work. None pastes a control character or uses `--settings` in Custom permission flags; the unit tests cover
  those.
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings`; both passed.

On the development machine, on the version that landed:

- These passed: `cargo fmt --all --check`, `python -B scripts/check-test-sleeps.py` with the isolated interpreter,
  `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
  `python3 -B scripts/spec-for check`, `python3 scripts/check-agents-md.py` and `python3 -B scripts/test-gui-agent.py`.
- `dprint check` (Markdown formatting) complains about the archive of triage decisions, as it already does on main. The
  plan's other documents pass.

Reused: none.

Skipped:

- The desktop app's tests and reference pictures. The plan doesn't change the app.
- The other end-to-end tests, including the ones that build a real container. The plan changes only how a failed
  container command's error is shown, and the unit tests check that text.
- A real shell, a real Claude and a real proxy, for the reason the report gives.
- The review of user-facing text. The landing changed no wording in the app.
- On-demand CI. Landing does not require it.
