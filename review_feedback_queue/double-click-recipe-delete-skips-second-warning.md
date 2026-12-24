# Double-clicking Delete on a recipe can also press Delete anyway on the second question

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Some recipes need a second, separate confirmation before they are deleted, because an unfinished container image may be
left behind on a host. That second question replaces the first in the same spot. A user who double-clicks Delete can
answer both, and never gets to read the second warning.

## Details

Bucket: `other`. The user did ask to delete the recipe. What is lost is the second warning, and the cost is a possible
leftover image that needs manual cleanup. The second answer is a destructive confirmation given without being read,
which is why a higher bucket could be argued.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-prompt-operations-1/f5`. Source and contract analysis only, unless the text
says otherwise.

Coverage check when recorded: R-45WFZ is met as written (one shown frame) and does not accept the second click of a
double-click.

Location: `crates/gui/farhelm-gui/src/settings/recipes/editor/leaving.rs:310`

The confirmed Delete is sent (settings/recipes/editor/leaving.rs:267), and a refusal carrying RecipeCaptureConfirmation
asks again at once through ask_recipe_delete(name, true, ..) (leaving.rs:310-321) with the confirming answer 'Delete
anyway'.

- Speed: once an earlier Delete has recorded the missing capture, the helm decides this from its own store and returns
  before contacting any provider (crates/farhelm-helm/src/environment/recipes.rs:1353, needs_capture_consent), so the
  answer is a local round trip.
- Place: the inline question is the whole footer row of the Settings dialog, which has a fixed height (settings.rs,
  footer_actions and fixed_height; editor.rs footer, where a pinned question takes the full width). Its answers are
  right-aligned at the bottom (prompt.rs:1325-1333), so 'Delete anyway' has the same right and bottom edges as the
  'Delete' just clicked and is wider.
- No guard: Prompt::answer refuses a non-Cancel answer only until one frame has shown the question (prompt.rs:846,
  1045-1052). starts_on_cancel moves keyboard focus, not the pointer. An inline question opens even when the user has
  moved on (prompt.rs, ask_inline), so even an intervening press does not keep it from opening. The controls do not look
  at the click count (components/mod.rs:457-469). Route: a recipe whose container image capture was interrupted, and
  whose earlier Delete recorded the image as absent; open it in Settings, press Delete, double-click Delete in the
  question. The second press must come after the reopened question's first frame. Why wrong: R-KZRQX
  (CONTRACT/environments-recipes.md) has the footer ask again with a warning, and the test says 'Only a second explicit
  answer lets the helm forget a capture whose image is absent'. A click aimed at the first question is not that answer.
  Tests: an_unconfirmed_recipe_capture_requires_delete_anyway settles between the two questions and clicks separately;
  nothing sends a second click of a double click. How to verify: read the two questions' layout, then in that test
  reply, show one frame, and send a press with a click count of 2 at the old Delete's position. Fix: keep the answers of
  a question opened by a result, rather than by the user's own press, disarmed for a short time, as approval cards do
  (approvals/answers.rs ARM_DELAY, 700 ms). One fix in the prompt would also cover the session Delete question that
  reopens as a whole-sandbox Delete, and the questions Launch raises.

Reviewer's bucket suggestion: other. The user did ask to delete the recipe; what is lost is the warning, and the cost is
a possible leftover image that needs manual cleanup. It needs an interrupted capture. Confidence: likely; read from
source, with the positions and the timing not executed. Possible cover: R-45WFZ is met as written and does not accept
this.
