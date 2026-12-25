# The question for deleting a leftover sandbox does not mention unpushed changes or running processes

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

In Settings the user cleans up a sandbox that no host refers to any more. The question says "Its files, sessions and
snapshots will be deleted." An agent's commits that were never pushed go with it, and so does whatever still runs there,
but the question does not name them. For a leftover container the same question does say so, and so do the questions for
deleting a whole sandbox or container host.

## Details

The sentence is in `ask` (`crates/gui/farhelm-gui/src/settings/tensorlake_sandboxes.rs:338`). The container question
says "Every session, process, file and unpushed change in it will be permanently removed"
(`crates/gui/farhelm-gui/src/settings/containers.rs:310`).

On the later main it was checked against, the sentence has gained "except any snapshot that a recipe on this helm uses
as its base" and still names neither processes nor unpushed changes.

Fix: use the container question's words, and keep the sentence's snapshots and the exception for a recipe's base: "Every
session, process, file, unpushed change and snapshot in it will be permanently removed, except any snapshot that a
recipe on this helm uses as its base." Verify by comparing the two questions.

Suggested bucket: `other`. The question names the sandbox, says that its files go, which includes unpushed work, and
starts on Cancel. So nothing is lost beyond what the user confirmed. Only the reminder is weaker than elsewhere.

Confidence: confirmed from source.

Possible cover: R-AGMPB (`CONTRACT/environments-recipes.md`) and R-D3VYB (`CONTRACT/tensorlake-hosts.md`) concern
leftover sandboxes and their deletion, and neither accepts the shorter wording. The plan `deletes-spare-what-you-use`
adds the exception for a recipe's base to this sentence and nothing else.
`delete-question-hides-other-computers-sandbox.md` is about the same question not saying that the sandbox may belong to
another computer; one edit can serve both.

This came from the whole-product user-experience review at the reviewed commit. It was read from source, and nothing was
run.
