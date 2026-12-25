# Save as template leaves out a typed but unpicked repository without saying so

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user chooses a managed checkout, types a repository such as acme/bar without picking the suggestion, and presses Save
as template. The checklist has no Destination row and gives no reason. The saved template has no repository, so a launch
from it goes to New's default folder.

## Details

`snapshot` (`crates/gui/farhelm-gui/src/templates/apply.rs:151-157`) reports no destination while a checkout is chosen
without a picked repository. `Candidate::from_draft` (`crates/gui/farhelm-gui/src/templates/save.rs:75`) then offers no
Destination. It explains an omission only for a host that can't be identified and for a new environment without a recipe
(`save.rs:159-162`). The comment in `snapshot` gives a good reason for leaving the text out, namely that saving it would
make the template fail. The missing explanation is the problem.

To verify, type a repository without picking it and open the panel; `save_tests.rs` pins that typed text offers no
destination. A fix shows a line such as "Pick a repository to save it in the template." where the row would be.

Possible cover: R-0ZDVS asks for an explanation for an omitted host or environment and doesn't mention a repository. The
report's second case, a typed model that is dropped when the panel opens, is removed by the plan
`launch-answers-tell-the-truth`, which applies a typed model whenever its field is left.

Confidence: confirmed from source, not run. Suggested bucket: `other`; the user can recover and nothing is lost. This
came from the whole-product user-experience review at the reviewed commit. The problem is still in the source on main as
of 2026-12-24.
