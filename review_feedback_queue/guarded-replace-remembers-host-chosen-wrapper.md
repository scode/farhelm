# Replace as guarded instead saves the listed session's wrapper command as a default for every host

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The user replaces a YOLO session and picks the safe answer, Replace as guarded instead. Farhelm then remembers that
session's settings as if the user had chosen them in New. Its wrapper prefix, shell text that runs before the agent,
becomes the default for that agent type on all hosts, including the user's own machine. A compromised host, or an agent
that created the session, can choose that text, and the question does not show it.

## Details

Bucket: `highest`. Shell text chosen by a remote host or an agent becomes a helm-wide default, the helm's own machine
included. The write and the prefill are established in shipped code. Running it elsewhere still needs the user to launch
that agent type with the prefilled prefix, which New shows only in its options summary, folded by default. If that
display counts as consent, it is `high`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `helm-sessions-2/l13`, `gui-launcher-launch-1/l3`. Source and contract analysis
only, unless the text says otherwise.

Coverage check when recorded: Not accepted, but R-2ET33 says that the guarded answer records launch history and
remembered defaults as any Replace with does. It gives no reason and does not mention that the settings come from what a
host listed. R-0S4WZ excludes 'the settings a plain Replace copies from a listed row, and anything an agent creates'.

Location: `crates/farhelm-helm/src/sessions.rs:5160`

1. `guarded_create` (`crates/gui/farhelm-gui/src/session_list/replace_yolo.rs:275`) clones the listed row's agent
   selection, model, effort and `wrapper_prefix` included, changes only permissions, flags, trust and container, and
   sends it as the 'with' body of a Replace.
2. `replace_session_inner` sets `settings_from_source` = `with.is_none()` (`sessions.rs`, 'let `settings_from_source`'),
   so this body counts as the user's own choice. Nothing in the body tells it from the launcher's Replace with.
   `do_create_session_with_environment` then makes it the explicit selection.
3. `record_launch_history` (`crates/farhelm-helm/src/store.rs:219-307`) inserts the recent setup and writes
   `remembered_permissions` and `remembered_wrapper_prefixes`, which are helm-wide (custom agents: the registration's
   prefix). A source without a wrapper removes the wrapper the user had for that agent type, and Guarded replaces or
   clears a remembered permission.
4. The next New loads that wrapper when the agent type is chosen (`launcher/draft.rs` `load_remembered_wrapper`),
   whatever host is selected. The prefix runs with full Bash meaning (R-A2100).
5. The YOLO question carries the host, a reason and the answers (`launcher/view/yolo_question.rs`
   `YoloAsk::for_stored_launch`), not the wrapper. New shows the prefix in the More options summary, folded by default,
   or in its editor.

This breaks R-0S4WZ: only what the user explicitly selects may set these, 'never from what a host replies or lists', and
'the settings a plain Replace copies from a listed row, and anything an agent creates do not qualify'. R-TN5FC keeps
agent launches out of the prefix memory. R-W7PNN, which defines this answer, says nothing about remembering. The threat
is the one the doc of `only_an_explicit_selection_shapes_history_and_remembered_defaults` (`store.rs:13562`) names. It
also bears on R-BN9KY: a remote host must not gain unauthorized execution on the helm's machine or another host.

How to verify: follow the steps above. The plain Replace test at `sessions_tests.rs:4808-4829` asserts nothing is
remembered; `guarded_answer_replaces_with_the_saved_choices_and_delete_guard` (`session_list/lifecycle_tests.rs:1259`)
pins a wrapper copied into the 'with' body but not what the helm then remembers. No test covers the pair.

Fix: have the guarded answer say that its settings come from the source (a field on the Replace body, or a helm-side
guarded option that recompiles the live source), and record no explicit selection for it.

Confidence: confirmed from source for the write and the prefill.

Possible cover: R-2ET33 specifies the remembering but does not accept this case or give a reason; see below. R-W7PNN
describes the answer without accepting it.

Correction to the possible cover: one rule does specify the remembering. R-2ET33
(`crates/farhelm-helm/src/sessions/CONTRACT.md`) says that for the guarded answer 'the helm compiles that new launch
with the destination's workspace trust policy and records launch history and remembered defaults as any Replace with
does.' It doesn't call this accepted, give a reason, or mention that the settings come from what a host listed. It
conflicts with two product rules, R-0S4WZ and R-BN9KY, so the maintainer has to choose, and R-2ET33 has to change if
they hold. The test it cites, `replace_with_normalizes_workspace_trust_before_create_and_delete`, covers workspace
trust, not the remembering.

There is also a route on which the user never sees the remembered wrapper. A template that names the agent but no
wrapper loads the remembered one when it is applied (`replay`, `crates/gui/farhelm-gui/src/templates/apply.rs`, step 2).
A quick launch of that template goes through `prepare_unseen` (`crates/gui/farhelm-gui/src/launcher/view.rs:355`) and is
sent without the launcher being drawn. So after 'Replace as guarded instead' on one host, a quick launch on another
host, or on the user's own machine, runs the copied shell text without showing it.

Conditions for this route: the replaced session has a wrapper and is on an ordinary host with a recorded identity (an
environment host records no history) that asks before YOLO launches, and the user has such a template for that agent.
The steps were read from source and not run end to end.

R-GYDYA shows the intended care: it requires a direct Allow for a wrapper that an agent supplies, and that Allow covers
only the one launch. `remembered_defaults_follow_the_submitted_launch_not_the_reply`
(`crates/farhelm-helm/src/sessions_tests.rs`) guards against a compromised host setting defaults, but only through the
create reply. A narrower fix would still remember the Guarded choice but never a copied wrapper.
