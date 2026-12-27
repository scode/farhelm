### What this was about

You selected twelve small wording fixes. People could mistake a preview for a removal, put off a host update for fear of
stopping work or get stuck after installation failed. The changes keep existing controls, confirmation and removal
behavior.

### Things you should know

- `trash-names-local-host-differently.md` — Trash now uses the same local name or alias as Hosts, including in deletion
  questions.
- `host-update-omits-sessions-survive.md` — Update help explains that sessions keep running.
- `settings-menu-item-misnames-sections.md` — SSH Settings help and screen readers list Credentials and Tunnels. Other
  hosts’ menus call the name field Alias.
- `linux-uninstall-names-missing-menu.md` — The Linux refusal distinguishes Uninstall on an SSH host from deleting an
  entire sandbox or container and its files. Manual steps remain for standalone installs.
- `uninstall-plan-says-agent-hosts.md` — The remote uninstall question names the background service and any terminals
  and agents it will end.
- `uninstall-refusal-doubles-title-quotes.md` — Running session titles appear in one pair of quotes, with special
  characters still escaped.
- `uninstall-silent-while-stopping-supervisor.md` — Local uninstall announces the wait when it needs to stop the
  background service. It still leaves sessions running.
- `uninstall-dry-run-reads-like-removal.md` — A dry run confirms nothing changed and tells you how to proceed.
- `open-app-uninstall-refusal-unclear.md` — The refusal says nothing was removed and advises stopping sessions before
  quitting and trying again. It keeps the lock details.
- `installer-intel-mac-refusal-unclear.md` — The installer explains that Farhelm requires Apple silicon.
- `installer-linux-refusal-omits-host-setup.md` — The Linux message points to Add host on the Mac.
- `startup-alert-advises-developer-setting.md` — The startup alert gives the reinstall command for a Mac and keeps the
  instruction to reopen the app when a version disappears.

### Open questions and possible follow-ups

I recommend stopping here for these twelve. Listing more sections in the SSH menu changed where Uninstall could appear
after a host changed state. The compact description keeps the familiar layout and the full list fits in help. No shared
control needs changing.

A remote alias of “Local (this machine)” can look identical to the local label, now also in Trash. Deletion still
targets the chosen host. Changing which aliases Farhelm accepts was outside these wording fixes. The existing uninstall
guide could also distinguish services you started from the one the Mac app started, and ordinary SSH hosts from
sandboxes and containers. The plan covered in-app and command-line guidance only.

A separate small pass could check the local name in notifications and approval cards, which were outside the Trash
assignment. The question now explains the background processes, though a skipped step can still say “agent hosts” after
confirmation. I left that diagnostic alone because the assignment covered the question. The separate report
`uninstall-refusals-hide-the-way-out.md` remains open. A disconnected Mac can tell you to wait for it to reconnect even
when its service needs restarting. An unreachable machine may show only an SSH error. A separate pass should decide when
to suggest Update to restart a service, Retry for a temporary failure or Remove to forget an unreachable host. Telling
those cases apart goes beyond the twelve wording changes.

### PRs

- [#7012](https://github.com/scode/farhelm/pull/7012/changes) clarifies host controls and what to expect during
  installation, updates and removal.

### Checks run, reused and skipped

I reran both affected Rust selections on the final PR tree at 9b39e190 with `cargo nextest run --locked` on Linux, four
test slots and no retries.

- All 113 CLI and remote uninstall tests passed (`-p farhelm -p farhelm-helm --lib --bins -E 'test(uninstall)'`,
  0206eec2-c186-4cd0-bf06-732b4479e3a3). All 256 GUI and desktop tests for Trash, host controls, uninstall and startup
  passed (`-p farhelm-desktop -p farhelm-gui --lib --bins` with focused filters, 5540aecc-238b-482c-a21d-f3a29d263897).
  Both ran on da11f9aa, verified identical to the PR tree.
- I reused the successful installer fixture run on dc63854f,
  `bash scripts/test-install-sh.sh --farhelm target/debug/farhelm` (34f16408-af6b-4b46-b654-b570b04a8867, 583 checks).
  Neither the script nor the installation code changed afterward. Native Mac uninstall acceptance requires macOS.
- I reused the full `check-gui-goldens.py --update` run on dc63854f (51df7806-e31b-4e1b-a33d-7dacd739d640). The later
  tooltip, CLI, startup and comment edits leave the captured scenes unchanged. After checking both themes against the
  earlier render (93661675-9eee-4887-90e7-46bfe32863e4), twelve pictures changed in Trash and remote uninstall.
- Earlier selections caught stale wording and a menu layout change (61446e97-bac2-4922-8f32-6fda6903859c,
  866e39b3-2007-4659-9af5-92c4f9cd8015, 810d7e19-dd05-4944-8fcb-0d24c26e1296). One build stopped before testing
  (e2f7bb60-5f88-4038-b298-03f52eb9ff09) and the recorder rejected an option before allocating another ID. None of those
  runs counts toward the final result.
- Formatting on changed Rust files, whitespace, shell syntax, ShellCheck, instructions, changelog, test delays and TODO
  checks passed. The final workspace formatting run was interrupted. The spec checker reported 376 warnings and no
  errors.

### Review gate

Opus High caught a repeated phrase in the startup alert and unclear help. I corrected both and verified the affected
behavior. The three-part spec review found three misleading comments about lock timing, host labels and deletion. I
corrected and verified them locally. The wording review led to four edits across the startup alerts, Linux advice and
automatic update help. All required findings are resolved.
