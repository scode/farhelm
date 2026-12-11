# Guarded Codex sessions

## What this was about

Choosing Guarded could still leave you answering every Codex approval request. Farhelm selected the workspace sandbox
and asked Codex to seek approval when needed, but left the choice of reviewer to Codex.

As agreed, Farhelm now asks Codex to review eligible actions for you when it builds a new Guarded command, including
when Guarded is the default. It makes the same request on the command it saves to resume the conversation. The workspace
sandbox and on-request approval policy stay in place.

## Things you should know

This overrides a personal preference for manual review. Automatic reviews can use extra model calls. Codex can still
refuse or ask you, and managed policy can restrict which reviewers are available. Farhelm leaves your settings files
alone. If the installed Codex rejects the option, Farhelm reports the failure without retrying with weaker permissions.
Farhelm's own approval prompts and workspace trust decisions are separate and unchanged.

Running sessions keep going. Plain Restart and Replace keep their saved commands. Hover over the shield and check
**Launched with** to see the command saved for that session. The help above it describes new launches. To use the new
flags and keep your conversation, select Guarded in **Restart with…** and enter the conversation ID under **More
options**. Editing the launch there also gets the current flags. **Replace with…** starts fresh by default. Clone in the
app builds a new command from the choices in the launcher.

An agent cloning an older session or spawning with `--inherit-agent` copies the saved permission arguments. On a host
that asks before YOLO launches, the helm refuses that copy if either command differs from the current one, even when the
saved choice says Guarded. The agent can request a new Guarded session instead. A retry of an interrupted create can
likewise be refused if the command has changed.

The Codex page, the Agents permission table and the instructions available to agents explain the change.

## Open questions and possible follow-ups

Codex CLI 0.177.1 accepts the agreed `-c approvals_reviewer="auto_review"` setting, but its help marks `-c` deprecated.
If Codex retires it, check both start and resume before switching. The help describes the dedicated `--approve-for-me`
option as applying only to the initial conversation in ordinary Codex sessions.

## PRs

- [#5293](https://github.com/scode/farhelm/pull/5293/changes) asks Codex to review eligible actions in Guarded mode.

## Checks run, reused and skipped

- All 120 selected tests passed in the recorded `cargo nextest run` at `3b40b71e`
  (`24ab209e-b988-4e4a-b442-acad6580afe2`). They cover the start and resume commands, trust and effort together,
  rejection of either stale command, hover and accessible help for new and old commands, approval cards, the agent
  manual and supervisor arguments. None skipped at runtime.
- With an empty temporary configuration, Codex CLI 0.177.1 accepted the reviewer setting alongside an effort choice on
  start and resume. Both reached the check for a terminal on standard input. An invalid reviewer failed during
  configuration instead. These checks cover argument parsing only.
- `bun run build` checked the Agents and Codex pages and internal links. `cargo fmt --all -- --check`, `dprint check` on
  the edited Markdown and `git diff --check` passed. `python3 -B scripts/spec-for check` reported 382 warnings and no
  errors.
- `python3 scripts/check-agents-md.py` failed on eight existing references to missing headings in two review feedback
  files. It produced identical diagnostics on the unchanged base, including one archive warning. No references in this
  change failed.
- I reused the changelog format check and the test delay check from `94de4330`. The fragment stayed the same and the
  only subsequent test edit was a change to a comment.
- I skipped live Codex turns and upgrades as agreed. No live approval decision or managed policy was tested. The focused
  tests cover command composition and displayed text. Drawing, installation and session storage are unchanged, so I
  skipped screenshot comparisons and the full workspace and installation suites.

## Review outcome

The independent Opus 5.5 review passed after clarifying who might still have to answer and how to keep a conversation.
The PR spec review passed after correcting descriptions of Clone, agent requests and workspace trust, a missing
dependency and a test comment. Those corrections preserve existing behavior.

Both reviewers of the full stack found it consistent with the approved behavior. No unresolved findings.

### Landing

#### What landed with it

This was the only plan in the round. Main gained nothing since the stack's base except plan bookkeeping, so nothing on
main could interact with it. The stack was rebased onto main with no conflict.

#### Fixes made at landing

All rule text and history, from the spec-compliance review. None changes what a rule requires:

- R-N7W3Q's new summary says the helm recomputes workspace trust for an inherited launch, but its detail still said the
  helm launches the stored launch as is. The detail now says the helm recomputes only the trust arguments for the
  destination and keeps every other argument, the saved permission arguments included, and that the supervisor refuses a
  legacy or forged inheritance.
- The executor's rewording of R-XAPXM, a helm rule about reproducing a composed launch, said every finished launch must
  match a fresh compile. Copies of older Guarded Codex launches made by an agent's Clone or inherited spawn deliberately
  keep their old arguments, so they do not match. The rule now limits that to newly composed launches and says the YOLO
  rule judges such a copy.
- History entries now record your approval of the new Codex Guarded flags (R-ANTM3), with the tradeoff it accepted: on a
  host that asks before YOLO launches, an agent's clone or inherited spawn of an older Guarded Codex launch is refused.
  They also record the two rewordings above.

#### Review

Two spec-compliance reviewers each checked the change against one part of the routed rules. Neither found a violation or
anything that needs you. The one product rule change, the Codex clause of R-ANTM3, matches the wording you approved, and
the other rule edits the plan listed were made as approved. The executor also reworded two rules the plan did not list,
R-XAPXM and R-JQWJZ (what an agent's create carries), and mapped the Codex docs page to three more product parts. Both
reviewers found these to be corrections of outdated wording that change no obligation. One reviewer asked for the two
fixes above. It checked them against the code and found both resolved, then asked for two more wording corrections:
limiting R-XAPXM's copies to an agent's clone, since a Clone in the app composes a fresh launch, and recording in the
R-ANTM3 history entry that such copies of older launches are now refused. Both were made as it proposed them.

#### Possible follow-ups

- The pending `grok-build` plan's approved text for R-ANTM3 still has the old Codex clause. Whoever executes it must
  keep the new Codex flags rather than apply that text word for word. The careful rebase and spec review in that plan's
  own execution should catch this.
- Some GUI test fixtures and one screenshot golden still use the old "Guarded · Codex sandboxed auto" wording as sample
  text for long help. They do not read the help that sessions show, so they pass. Changing the golden would mean
  capturing it again.

The report's open questions and follow-ups stand.

#### Checks

Run now on the maintainer's SSH test worker, an arm64 (aarch64) Ubuntu machine, at the rebased stack before the fixes
made at landing (those changed only rule text and history):

- the workspace tests through the recorder (`cargo nextest run --workspace --exclude farhelm-desktop`): run 57066c75,
  9781 passed, 167 skipped. One runtime skip: the check that an agent's protocol survives a login zsh (the worker has no
  zsh; this change does not touch that launch path). This covers every test that pins a compiled Codex launch, beyond
  the 120 the executor selected;
- `cargo clippy --all-targets`: only the unused `save_ntfy_config` warning in the helm that main already has.

Run now, locally: the docs website build (`bun install --frozen-lockfile`, then `bun run build` in `website/`, 41
pages), `cargo fmt --all -- --check`, the test-sleep check (`python -B scripts/check-test-sleeps.py`) and
`python3 releasing/check-changelog.py format`: passed. At the final tree: `python3 -B scripts/spec-for check` (0 errors)
and `dprint check` on every Markdown, MDX, JSON and TOML file the change touches (the changelog fragment is excluded
from dprint): passed. `python3 scripts/check-agents-md.py` reports the same errors main already has.

Skipped: the GPUI screenshot goldens and the GUI smoke. The only drawn change is the Codex Guarded help, shown on hover,
and no golden scene or smoke step draws it (one golden uses its own copy of the old wording as sample text). Also
skipped: the doctests, since no documented example changed; the desktop app crate's tests and lints, since nothing in
`crates/farhelm-desktop` changed; and live Codex turns, as the plan agreed.
