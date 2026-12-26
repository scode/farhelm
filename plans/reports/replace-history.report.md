### What this was about

After a host reboot, Restart can still resume an interrupted conversation. Someone choosing Replace with to change
models saw that the old session would be deleted, but nothing about losing the conversation if the agent had stopped and
no tabs were open. The maintainer chose to explain that loss in the existing form.

### Things you should know

If Restart can resume the conversation and nothing is running, the launcher now says “If you replace this session, you
can't use Restart to resume this conversation in Farhelm.” This covers exits, interruptions and failures. It makes no
claim about recovery outside Farhelm.

If Restart becomes available while the form is open, the new warning has to appear before Enter can confirm it. The
launch button still confirms deletion. The warning gives no permission to stop an agent or close tabs that appeared
after the press. Running sessions keep their existing warnings.

### Open questions and possible follow-ups

None.

### PRs

- [#6894](https://github.com/scode/farhelm/pull/6894/changes) explains what happens to a resumable conversation in
  Replace with.

### Checks run, reused and skipped

- Linux GUI library tests through the recorder and nextest, four slots, no retries. All 1,108 launcher and replacement
  tests passed on 9e77c85c (5050d6d8-2b33-4ad1-abd9-8a57d0e8db1c). Reused that coverage outside Replace with because
  only test assertions, comments and wording changed afterwards.
  `cargo nextest run --locked -p farhelm-gui --lib -E 'test(replace) | test(launcher::)'`
- All 57 Replace with tests passed with stronger live warning assertions on 90717664
  (81d0127a-3d76-4d24-b523-4c7367f7a57b) and again with the final wording on 2f62aa6c, the same tree as 34943780
  (3a017bae-768e-4063-b940-21d6d9bdf404). No runtime skips.
  `cargo nextest run --locked -p farhelm-gui --lib -E 'test(replace_with_tests::)'`
- Rust formatting, Markdown formatting of affected files and the appended archive entry, whitespace, agent instructions,
  changelog format, test delays and spec structure passed. The spec checker reported 385 warnings. Filtering by diff
  showed 384 outside the changed files and one about “no longer” in the unchanged create-before-delete rule (R-5ET5A).
  None concern the new warning.
- Skipped screenshot comparison because the Replace with scene shows a running agent and the drawing code is unchanged.
  Skipped the full workspace suite, live agents and CI because the launcher tests exercise the changed warning,
  accessible text and requests directly. No supervisor or provider behavior changed.

### Review gate

Opus High found three wording issues. Corrected the changelog, the rule's coverage of failures and a comment.

Spec review deferred to landing (#6855). The change follows the approved plan, so the landing monitor reviews the
rebased change. Neon High through Antigravity flagged “link” as ambiguous. The warning now names the Restart action.
