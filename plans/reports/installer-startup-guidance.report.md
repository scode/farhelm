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
