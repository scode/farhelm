# After cd in a shell tab, printed file names do nothing or offer a different file of the same name

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user opens a shell tab, runs `cd services/api` and lists the files. Pointing at a listed file does nothing, although
file links worked a moment ago, because Farhelm looks for it in the folder the session started in. If that folder has a
file with the same name, such as `README.md` or `config.json`, the hover offers that one, and a click saves the wrong
file under the expected name. The hover does show the full folder, but a user who has just listed the names has little
reason to compare it.

## Details

`Supervisor::inspect_download` resolves against the stored session directory, `row.cwd`
(`crates/farhelm-supervisor/src/service/downloads.rs:54-84`, `resolve_path`). The request carries a session and a path,
and neither the tab nor its current folder. A missing file is silent (`Check::from_stat`,
`crates/gui/farhelm-gui/src/terminal/files.rs:196-206`). The tests `paths_use_session_cwd_and_captured_home` and
`stat_and_credit_paced_download_use_the_session_host` pin the resolution.

Fix: resolve against the current folder of the tab's foreground shell where the host can read it (on Linux,
`/proc/<pid>/cwd`), and fall back to the session's folder. Failing that, offer no link for a relative name once the
shell is known to have left the session's folder, or say on hover where Farhelm looked. An output line may have been
printed before a later `cd`, so the current folder is a better guess and no certainty; the hover's full path stays the
safeguard.

Confidence: confirmed from source.

Suggested bucket: `other`. The hover shows the true path before a click, and the wrong save harms nothing already there.

Possible cover: R-N67K8 (`CONTRACT/file-links.md`) says that relative paths resolve "against the session's directory,
not the shell's later one", and the user docs repeat it. Its detail section gives no reason and does not call the effect
accepted, so triage should decide.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. The conclusions come from
reading source and specs; nothing was run. The code named here is unchanged on the main the finding was recorded
against.

Build output in a repository of several packages is a common case: after `cd packages/web`, a printed `src/app.ts` does
nothing. One way is to try the folder of the tab's foreground program first and the starting folder second. The preview
must go on showing the folder that was used.
