### What this was about

Saving credentials for an offline SSH host looked like a delivery fault. An invalid endpoint could get a generic format
error even when only the port was wrong. And a second SSH prompt looked like the first answer had failed.

### Things you should know

Farhelm now tells you when it saved the choices offline and will send them on connection. If the host first identifies
itself or gets replaced while settings are open, an earlier offline save says “Credentials saved. The host was offline,
so this save sent nothing.” That describes the choices saved for the original host entry. Reopen Host settings to check
what the current host has selected and reapply any missing choices. If the connection drops during delivery, Farhelm
confirms the save but cannot tell whether the host received it. Check that the host reconnects before relying on the new
credentials.

The same endpoint addresses work as before. The error now points out whitespace, a bad host or a bad port without
repeating the address. A saved host's prompt explains that sessions sign in separately from setup and updates. Farhelm
still disables SSH agent forwarding. For Git over SSH, keep the SSH key on the remote host. For github.com over HTTPS,
select a GitHub token in Host settings → Credentials.

### Open questions and possible follow-ups

I recommend stopping here for this group. The shared endpoint check covers both recipes and host settings. The two
remaining reports concern creating a token without leaving a form and discovering a missing token when cloning a private
repository. Neither is a wording change to an existing save. If you continue, investigate the missing-token case first,
including how to distinguish a private repository from an incorrect address before suggesting a token.

### PRs

- [#7380](https://github.com/scode/farhelm/pull/7380/changes) explains offline saves and endpoint errors.
- [#7383](https://github.com/scode/farhelm/pull/7383/changes) explains SSH prompts and Git access.

### Checks run, reused and skipped

The first PR passed 112 backend and 102 host settings tests. The second passed 191 GUI tests covering sign-in, Add host
and settings. I reused the backend results because the second PR changes no backend code. I checked the full screenshot
set on each PR and inspected 2 and 24 changed pictures. The final full screenshot update passed. I inspected all 14
revised images in both themes before publishing them. I skipped unrelated runtime suites because the changes are
confined to these forms and their replies.

Recorded checks used `cargo nextest run --locked --lib` with filters for the affected modules and
`python3 scripts/check-gui-goldens.py --jobs 16 --update` for screenshots. The plan log holds the full run IDs. On
`7f9dd664`, the backend run was `a0a76264`, host settings `9095851d` and screenshots `f6bd7fce`. Only the spec summary
and screenshot references changed afterward in that PR. On `b018ea32`, screenshots were `70e84a95`. On `1e29241d`, the
final GUI and screenshot runs were `909e620d` and `cd83f6a6`. Only screenshot references changed afterward.

Changed files passed formatting. Changelog, TODO, instruction and test-delay checks passed. The spec checker reported
the same two references to a missing rule in the separate terminal plan on the unchanged base. Six unrelated files
failed repository-wide formatting. I left those files alone because they belong to other work.

### Review gate

Independent review caught a delivery promise that survived a host change and missing screen reader guidance. Both fixes
passed review and have regression tests.

The whole stack was reviewed, then corrected locally to clarify the offline save summary and a Git help comment. Wording
review led to two changes. Add host now says where to keep the SSH key, and Credentials explains the token without
repeating the configuration advice. I kept the requested wording after a host identity change because it explicitly says
the save sent nothing and makes no promise about future delivery.
