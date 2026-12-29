### What this was about

When the Mac installer couldn't reach the release site it reported HTTP 000 and suggested choosing a version. That still
needed the same site. A Mac startup alert could blame shell startup files even if Farhelm didn't support the shell, or
give only a technical reason when the app couldn't open to update itself.

### Things you should know

The installer now checks for a connection failure while looking up the latest release or fetching checksums. It repeats
that request once to get curl's explanation. That can take longer. If the second request succeeds, the installer still
stops and gives connection advice without a curl error. Keeping that second response separate prevents a warning from
becoming part of a version number. People with a `~/.curlrc` also see how to pass proxy or certificate settings.

The installer warns about unsupported login shells after installation. If the app can't read the login path through one
of those shells, it explains how to switch to bash or zsh and when to log back in. Startup failures without a better
remedy now suggest reopening the app and, on a Mac, give the installation command. A supervisor that doesn't answer in
time gets a log path when the app started it. A stuck shutdown gets steps to identify the right process and a warning to
leave it alone if in doubt. Farhelm doesn't stop anything on the user's behalf.

### Open questions and possible follow-ups

No decision needed. I recommend one more investigation into failed updates, especially how to tell whether the old app
still opens after running out of disk space. This plan covers connection failures before installation and startup
refusals. A failure partway through an update depends on which files reached disk, so it needs separate verification.
The three findings here didn't call for a shared control. I removed their index entries and the completed TODO.

### PRs

- [#7338](https://github.com/scode/farhelm/pull/7338/changes) explains installer connection failures and warns about
  unsupported shells.
- [#7346](https://github.com/scode/farhelm/pull/7346/changes) gives recovery steps when Farhelm can't start.

### Checks run, reused and skipped

I ran the following through `python3 scripts/record-test-run.py` on Linux.

- Reused `bash scripts/test-install-sh.sh --farhelm <built-binary>` at `7ebcb341`, run
  `7c9dd375-c04a-4149-a241-7565fe1d5a06`. All 610 checks passed with a simulated Mac platform. The only later edit to
  that PR corrected the effort index count.
- Reused `cargo nextest run -p farhelm-desktop -p farhelm-supervisor --lib` filtered to desktop and state directory
  claims at `0d2b9ebb`, run `5b49fa21-69bc-471f-a508-00af517a0f43`. All 225 selected tests passed. I also reused
  `python3 -B scripts/gui-lifecycle.py` at that revision, run `5e414eb5-d1bc-44f7-b964-1aff1fcd0d33`. Every step passed.
  Later changes leave the launch sequence, Linux refusal conditions and supervisor logic intact.
- Ran `cargo nextest run -p farhelm-desktop --lib` filtered to startup, supervisor, refusal, helm and login path after
  the wording fixes at `44ae9e37`, run `2835c6cd-e8a1-483b-9108-1b9e71c7f351`. All 40 selected tests passed.
- `sh -n`, `shellcheck`, `dprint check`, `cargo fmt --check`, `check-agents-md.py`, `todo-picker.py check`,
  `check-changelog.py format` and `check-test-sleeps.py` passed. `scripts/spec-for check` still reports a missing rule
  reference in the terminal scrolling plan. I reproduced it on the untouched base and left that other plan alone.
  `cargo clippy --all-targets -- -D warnings` stopped on existing enum size warnings in protocol and supervisor code and
  a teardown test warning. Both changed crates completed `cargo clippy --all-targets --no-deps` with warnings enabled.
  Desktop passed strict Clippy without dependencies at `44ae9e37`, and the agent build passed at `0d2b9ebb`.
- I skipped the full workspace suite because the changes concern installation and startup diagnostics. The available
  worker ran Linux, so tests checked the alert text and command construction without displaying an alert.

### Review gate

Opus reviewed each PR. I corrected the effort counts and shortened the desktop spec summary to fit its size limit. The
whole-stack spec review found omissions in the summary, an outdated description of a supervisor exit and two comments.
Both follow-up reviewers passed the corrections at `7f2171b0`. I applied all four Gemini wording findings and checked
them locally. They cover helm startup language, the terminal reference and two supervisor message fixes.

### Landing

I found no change needed in the installer or the desktop startup advice. The new supervisor launch errors concern
starting a session after Farhelm has started. They leave the desktop app's own startup failures alone.

I ran a full independent spec review in three parts. It found no issue to fix.

This round covers launch and Trash errors, Settings and ntfy, dictation, approval dialogs and startup. I checked the
combined changes against each other and intervening changes on main with an independent reader. The launcher and SSH
changes on main preserve the same failure and retry boundaries. The plans share Settings, the session pane, screenshot
references and the effort index. I kept the entries from each plan and checked the result together. Two fixes to the
spec checker let reports quote a question from a plan whose rule is still in draft. The checker still checks goals and
decisions immediately.

`python3 -B scripts/spec-for check` passed on the rebased stack. The draft terminal rule no longer caused an error. On
the combined tree I checked Rust formatting, test delays and spec warnings. I reused the preceding instruction,
changelog and TODO checks because the later edits only changed Trash diagnostics, their tests and a test reference. I
skipped a full workspace run and on-demand CI because the changes since delivery are covered by the targeted checks
below and the executor checks above.

The SSH test worker was unreachable. On x86-64 Ubuntu 24.04 boats I used the test recorder with
`cargo nextest run --locked -p <crate> --lib -E 'test(/<selection>/)'` with four slots and no retries. These combined
checks passed without runtime skips.

- `farhelm-supervisor` at 2986c70c, `^launch::|spare_take|checkout|trash`, 259 passed
  (5659f5b9-e615-46ba-8b44-953958dba06d). I reused the unchanged launch coverage and checked the later checkout changes
  at e85015f7 with `spare_take|checkout_trash|trash_remover|fast_forward|ready_checkout`, 68 passed
  (62ad9af7-b741-4aa7-b563-4182c2a998d9). For the last recovery change I ran `trash_remover|checkout_trash` at f5c1e6cc,
  44 passed (4ce5d0e8-6343-49e7-b27d-4aeeb42d9300). I repeated that selection at 4ac9bdc6 after separating relative
  names from older errors, 44 passed (9c58e137-c9c8-4aef-b54b-2f666941850e).
- `farhelm-helm` at 2c81bccf, `ntfy|config_bundle`, 114 passed (b035d068-1611-4312-b6ed-bc0d4eb38b29). No later edit
  changed how the helm checks or saves those settings.
- `farhelm-gui` at e85015f7, `voice|dictat|ntfy|approvals::|operations::|a_keyless_sends_answer`, 449 passed
  (1945f83a-7858-4d35-a368-8680b5f904c7). Later GUI edits only changed Trash notices. I ran `rail_notices::|trash::` at
  4ac9bdc6, 119 passed (de6ca710-4e8e-4a62-b622-1ae05dd47d86).
- After the final wording correction I reran `startup_identity_failure` in `farhelm-supervisor`
  (82c78485-f0a4-4501-bf82-4c30cdddbd9d) and `old_cleanup_reasons` in `farhelm-gui`
  (14af8828-efe3-403b-8baf-a0bce0947914) at 43833b6d. Only line wrapping in those assertions changed afterwards.
- `python3 scripts/check-gui-goldens.py --jobs 16` passed at 38369135 (328da727-dc1f-437e-8dc3-bc7e76d15b30). The last
  changes handle older saved errors and folder verification failures. The notice scene uses a plain permission error,
  which still renders unchanged.

I reused the executor's installer checks at 7ebcb341, desktop and lifecycle checks at 0d2b9ebb and final startup tests
at 44ae9e37. The rebase preserved the tested installer, alert wording and startup sequence. The Linux runs checked what
Farhelm would say on a Mac without displaying a native Mac alert.
