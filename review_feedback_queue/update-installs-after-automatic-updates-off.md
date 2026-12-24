# Turning automatic updates off while an update is downloading does not stop that update

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Someone who switches off automatic updates while Farhelm is already fetching one in the background still gets that
update installed. The switch reports success, and nothing on screen says that an install is under way.

## Details

Bucket: `other`. The setting is honored from the next check on, and the update needs a restart to take effect.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `desktop-2/f1`. Source and contract analysis only, unless the text says otherwise.

Coverage check when recorded: R-CTYXR's 'one already started may finish' is about one request, not the whole install
step. FILTER.md's sub-second race filter does not fit: the window can last minutes on a slow connection, and the
installed update stays.

Location: `crates/farhelm-desktop/src/updater.rs:1192`

`Engine::check_and_install` checks the setting for the last time at `updater.rs:1192` (`check_allowed`), then calls
deps.install at 1198. Production wiring is `run_installer` (`updater.rs:1519-1533`) -> `install_release`
(`updater.rs:1414-1449`), which makes three further requests one after another (SHA256SUMS at 1421, SHA256SUMS.minisig
at 1422, `install.sh` at 1433), each with a 60 s deadline (`INSTALLER_DOWNLOAD_TIMEOUT`, line 84), writes the files and
then spawns the installer (1448, 1537). InstallFn (466) receives only the version and the expectation, so nothing can
recheck the setting between requests or before the installer starts. Advisories do get such a callback (AdvisoriesFn,
476; `refresh_advisories`, 1300).

Route: Settings -> App -> automatic updates switch (`set_automatic_updates`, `updater.rs:257`) during an unjoined
automatic run. The window is normally a second or so and up to minutes on a slow connection.

Why it is wrong: R-CTYXR (updater INTERNALS), citing R-K3NRV: 'an automatic check whose setting is turned off starts no
further request; one already started may finish.' The code's own comment at 1189-1191 says 'Off means no background
install from then on'. The installed update still waits for a restart, so nothing changes under the user until then.

Tests: `turning_automatic_updates_off_during_a_check_stops_its_install` (`updater.rs:1980`) flips the setting only
inside the probe, and `disabling_automatic_updates_stops_new_advisory_requests_unless_joined` (4384) covers advisory
requests, so neither reaches the install step.

How to verify: source reading; a test could flip the setting from the fetch closure passed to `install_release`. Not
reproduced.

Fix: pass the same permission callback into the install step, check it before each request and once more just before
spawning the installer, and end the run quietly (Success(Idle)) when it says no and no user has joined.

Confidence: confirmed by source.

Possible cover: none known. A reader could take 'one already started may finish' to cover the whole install step, but
the rule's unit is a request.
