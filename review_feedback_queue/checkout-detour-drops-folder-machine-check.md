# Trying Managed checkout and returning to Folder drops the check that a recent folder is still on its machine

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A folder taken from a host's history is protected: if that host entry later points to a different machine, Launch
refuses until the user picks the host or folder again. If the user looks at Managed checkout and goes back to Folder,
the same path returns without that protection. Launch can then start the agent in the same-named folder on the other
machine, with no warning.

## Details

Bucket: `high`. An agent starts on another machine without the refusal the spec requires. Damage to work there is not
established; if triage counts it, this is highest.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-launcher-form-1/f2`, `gui-launcher-search-3/l1`, `gui-launcher-form-4/f7`.
Source and contract analysis only, unless the text says otherwise.

Coverage check when recorded: A code comment (draft.rs:1294) and the message of commit 6fc711ef6 show the clearing is
deliberate. No rule accepts it; R-EJQPF and R-AQDRR say the opposite.

Location: `crates/gui/farhelm-gui/src/launcher/draft.rs:1296`

choose_destination (draft.rs:1289-1304) clears folder_install when the folder is touched but keeps the folder text.
choose_repository (draft.rs:1335-1338) does the same. folder_moved (draft.rs:1203) then returns false for a None
binding, so folder_installation_moved (draft.rs:1216) is false and draft_refusal (request.rs:284) lets the launch
through with the live incarnation.

Does pressing Folder choose a folder again? R-EJQPF keeps the binding 'until the user chooses the host or a folder
again', and its message says 'Pick the host or folder again'. The Folder segment names no folder: R-RQJD1
(CONTRACT/checkouts.md) says it 'restores the prior editable path', and R-CPPQK treats 'selecting a folder' as a
separate act. The binding is in fact cleared earlier, on choosing Managed checkout or a repository, not on pressing
Folder. The untouched default keeps its binding over the same detour (comment at draft.rs:1294-1295). R-YX48Z gives the
reason for the binding, which the detour does not remove. No rule says so in as many words, and the same comment shows
that giving up the binding is deliberate in the code ('A folder the user took gives up its installation'), so the
maintainer could define the segment as a new choice; the spec would then need to say it.

Shipped route: a Recent row, a folder-list row or a saved folder from search, then the Folder / Managed checkout switch
twice, with the host entry's machine changing before Launch.

How to verify: take_history_folder on identity a, choose_destination(Checkout), choose_destination(Folder);
folder_installation_moved with identity b is false.

Test gap: draft_tests.rs a_history_folder_stays_on_its_installation asserts only the state while the checkout is chosen.

Fix: keep folder_install across the detour; the predicate already ignores it while a checkout is chosen.

Confidence: behavior confirmed by source; that it breaks R-EJQPF rests on the reading above.

Possible cover: the test's doc comment says a managed checkout 'ends the refusal', true while the checkout is chosen; no
rule accepts losing the binding on return.

How the machine can change without a second client: the launch is refused after the user moved on and waits behind its
notice; the user adopts the new identity the host reports (or edits its destination); the notice brings the same draft
back; Launch. The same detour also clears the refusal after it has been shown, without the user naming the host or a
folder.

R-AQDRR (launcher/recents/CONTRACT.md:54) adds that the claim holds after the setup is applied, 'until the user chooses
the host or folder again'. choose_repository is reached by picking a repository, by a gh: result and by taking a
repository recent setup (view/recents.rs:115). folder_installation_moved already requires checkout to be none, so
clearing the binding is not needed to end the refusal under a checkout. The untouched-default branch keeps its binding
for this same round trip (tested at draft_tests.rs:1228-1267).

If pressing the Folder segment were read as choosing a folder again, that would accept the case after the refusal, but
not the case where the machine changes after the round trip.

Fix, test part: add the return trip to a_history_folder_stays_on_its_installation (draft_tests.rs).
