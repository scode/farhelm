# The test that Replace with shows no checkout hint for an ordinary folder cannot fail

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

One test is meant to stop Replace with from telling the user that a session in an ordinary folder uses a managed
checkout. Its fixture hides the hint for every session, so the test passes whatever the code does.

## Details

Bucket: `other`. Test-only gap; the shipped code is right today.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-launcher-launch-3/f4`. Source and contract analysis only, unless the text
says otherwise.

Location: `crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs:221`

replacement_folder_hint (crates/gui/farhelm-gui/src/launcher/view/checkout.rs:854-872) returns None unless
same_directory. With no answered folder check that is `draft.folder == expected`, where expected is the row's
canonical_cwd. The test (replace_with_tests.rs:221-233) pushes session("a").host(9).unmanaged(), whose cwd is
/home/user/src/a (session_list/tests.rs:123) but whose canonical_cwd is the shared helm fixture's /home/user/src/widgets
(crates/farhelm-helm/http-contract/session-list.json, sessions[0]; Fixture::entry overrides cwd and not canonical_cwd).
The two differ and the test never answers the folder check, so same_directory is false and the hint is absent before the
source's checkout membership matters. Removing .unmanaged(), or deriving the hint from github_repo, which the fixture
keeps set and which the test's doc names as the mistake to catch ('Launch provenance alone does not tell us that the
source still uses a managed checkout'), leaves the test green. Its sibling
replace_with_explains_the_sources_checkout_under_folder itself asserts that a managed source shows no hint until the
check is answered. Verify by reading: the managed case with this fixture also yields None.

Fix: set canonical_cwd to the folder, or answer the folder check with the row's canonical_cwd, before asserting absence;
a positive control with the same push minus .unmanaged() would prove the premise.

Confidence: confirmed from source; not run.

Possible cover: none known.
