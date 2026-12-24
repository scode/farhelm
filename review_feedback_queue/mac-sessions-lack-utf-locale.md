# Mac sessions get no UTF-8 locale from Farhelm, so non-ASCII text can be garbled, unlike over SSH

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

On a Mac, terminals and agents that Farhelm starts get no language setting from it. Unless the user's startup files set
one, programs likely treat text as plain ASCII: accented or non-Latin characters can show as codes or question marks,
and some scripts refuse to run. The same command typed in an ordinary SSH session normally works.

## Details

Bucket: `high`. If the macOS premise holds, every Mac user without a language in their startup files gets garbled
non-English text in ordinary terminals. Uncertain between `high` and `other`: the missing setting is confirmed from
source, but what launchd and Apple's startup files provide was not checked on a Mac.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-payloads-2/f6`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: Triage may weigh FILTER.md 'Harm whose route is not established in shipped code', because
the visible effect rests on macOS behavior nobody recorded. Not treated as filtered: `R-06JRG` names locale as part of
the promise, and Farhelm supplying none is confirmed. `R-PRQAD`, `R-0Q0JE` and `R-C1KZ2` describe PATH and environment
layers and do not mention locale.

Location: `crates/farhelm-helm/src/provisioning/macos.rs:93`

Details, remote Mac: the plist's `EnvironmentVariables` holds only PATH
(`crates/farhelm-helm/src/provisioning/macos.rs:93-94`).

Details, desktop app: at startup the app asks the user's login shell for PATH and nothing else (`PRINT_PATH`,
`crates/farhelm-desktop/src/login_path.rs:24`) and sets only PATH in its own process
(`crates/farhelm-desktop/src/lib.rs:214`, the only `set_var` in the shipped crates searched). It starts the local
supervisor with its own environment, minus a few Farhelm variables, plus the original PATH (`lib.rs:1404-1440`). So a
LANG exported by the user's startup files is not picked up at that step, and the supervisor has a locale only if the app
was started with one. The packaging directory and desktop crate name no LANG or LSEnvironment. An app started from a
terminal passes that terminal's locale on; one opened from Finder or the Dock gets whatever launchd gives it. The
supervisor outlives the app, so the first launch decides it for later ones.

Details, both: a session's environment is the supervisor's plus the launch environment, terminal variables, SHELL, PWD
and a default PATH (`host_child_env`, `crates/farhelm-supervisor/src/service/core/host_launch.rs`; R-C1KZ2). No LANG,
`LC_ALL` or `LC_CTYPE` is added. The session's login shell then runs the user's startup files, which can still set one.
R-06JRG (`CONTRACT/session-creation.md:150`, 596) says a session behaves as if the user had SSHed in and typed the
command, 'PATH, rc-file variables, locale', and accepts no locale gap.

Reach: Add host for an Apple silicon Mac, or open the Mac app from Finder, then open a terminal tab with startup files
that do not export LANG.

The unproven macOS premise: launchd gives neither a `user/<uid>` job nor an app opened from Finder a `LANG` or `LC_*`
variable, and Apple's stock `/etc/zprofile` and `/etc/zshrc` do not set one. The contrast with SSH rests on a second:
Apple's default `sshd_config` accepts `LANG` and `LC_*` and the client's `ssh_config` sends them. Both are general macOS
knowledge; nothing in the repository records either.

How to verify: on one Mac, run `locale` in a Farhelm terminal tab on an SSH-added host, in a tab of the Finder-opened
app, and in a plain SSH session.

Fix: where the session environment is built (`host_child_env`), on macOS, add a UTF-8 default when `LC_ALL`, `LC_CTYPE`
and LANG are all absent, below the user's startup files. That covers remote and local supervisors and existing job
files. R-06JRG is enforced by review only, so a test of the composed environment belongs with it.

Confidence: likely. Confirmed from source: Farhelm supplies no locale on either path.

Possible cover: R-PRQAD (plist PATH and markers), R-0Q0JE (the desktop reads the login shell's PATH; session shells keep
the inherited starting PATH) and R-C1KZ2 (environment layers). None mentions locale or accepts the gap.
