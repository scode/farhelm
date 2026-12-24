# The Mac supervisor job test omits PATH, start-at-load, session type and two session markers

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A change could make a remote Mac's supervisor fail to start over an SSH-only login, not start when loaded, lose the
Homebrew tools on its PATH, or inherit another session's markers. The test that the spec names as guarding this would
still pass.

## Details

Bucket: `other`. The shipped plist is correct today; this is missing coverage.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-payloads-2/f3`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-helm/src/provisioning/macos.rs:560`

`plist_preserves_children_and_escapes_arguments` (`crates/farhelm-helm/src/provisioning/macos.rs:560-580`) asserts
`AbandonProcessGroup`, `ExitTimeOut`, `SuccessfulExit=false`, two escaped paths and the string `FARHELM_SESSION_ID`. It
does not assert `LimitLoadToSessionType=Background` or `RunAtLoad` (`macos.rs:95-96`), the PATH value (`macos.rs:66`),
`FARHELM_AGENT_ID` and `FARHELM_TAB_ID` (`macos.rs:74-76`), the `/usr/bin/env` -u pairs, or argument order. R-PRQAD
names this test as its only enforcement ('`enforced_by`: test:macos.rs::plist_preserves_children_and_escapes_arguments')
and R-GGEHB names it plus review (`crates/farhelm-helm/src/provisioning/CONTRACT.md:884-898`). A search of crates for
`LimitLoadToSessionType`, `RunAtLoad` and /opt/homebrew/bin finds no other assertion about the plist. The ignored
real-Mac lifecycle test would notice a job that cannot start, but not a lost marker or PATH entry, and it runs only on
request. The Linux unit does have an exact marker assertion (`crates/farhelm-helm/src/units.rs:628`).

Related gap: no test executes the ordinary, non-refresh start against a loaded job. No fixture stub handles
`launchctl kickstart`, and `refresh_refuses_a_foreign_loaded_plist_before_mutation` covers only `refresh=true`, while
R-5Z512 cites it for setup's loaded-job rule.

Verify by deleting the Background line, the `RunAtLoad` line, a marker or the PATH suffix from the renderer and reading
the assertions.

Fix: compare the rendered plist with its exact reviewed text, as `units.rs` does, and add non-refresh cases for a
matching and a foreign loaded job.

Confidence: confirmed from source; no test was run.
