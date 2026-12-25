# A model search says that no model matches when the model list could not be loaded

Reviewed commit: dec019413019b07ae7dc5b7ba799df62b8dffc2f

## TLDR

Farhelm could not load the list of models. The user types `model:opus`, or just "opus", in the launcher's search field
and reads "No model matches. Enter a custom model ID in the Model field instead." No list was read, so Farhelm can't
know that. The user may think that the model isn't offered, when Retry in the form could bring it back.

## Details

Bucket: `other`. Only the words are wrong. The form shows that the list failed, with the reason and Retry.

Found while planning the triage outcomes and recorded at the maintainer's request on 2026-12-24. Source and contract
reading only; nothing was executed.

Coverage check when recorded: not covered.

- `history-search-says-no-match-while-unread.md` (`fix spec+code`) is the same fault for `folder:` and `recent:`.
- `effort-word-names-session-while-models-load.md` (`fix code`) is about effort words.
- The plan for both, `launcher-finds-agents-and-models`, gives effort words their own message after a failed read (PR
  2). For model searches it only drops the mention of the Model field where the form shows none (PR 1). Its tests keep
  today's sentence for the other cases.
- No accepted gap, TODO.md entry or BUGS.md entry covers it.

Location: `crates/gui/farhelm-gui/src/launcher/search.rs:970` (`empty_message`)

`Inputs` has the catalog as an `Option` and `catalog_pending`, which is true only while the read is out
(`launcher/view/search.rs:254`). After a failed read the catalog is `None` and `catalog_pending` is false, so
`empty_message` falls through to the words for a real miss. Two routes lead there:

- a `model:` query that finds no rows. A model from an earlier launch can still match, and is then offered;
- an exact family word such as "opus", with or without the label. It returns early with the same message and offers no
  rows at all, not even matching earlier launches (`search.rs:649`).

This was chosen on purpose, but for another reason. The comment on `catalog_pending` (`search.rs:533`) says that a
failed read "is not pending: there is nothing to wait for, so it warns". `empty_results_say_why_and_warn_only_on_a_miss`
pins the sentence (`launcher/search_tests.rs:592`). That argues against "Loading models…", not for "No model matches".

What the rules say: R-PZ31S promises a live reason and names a pending model list, but not a failed one. R-0GZCQ wants a
failed operation to give an actionable error; the form's own line, "Couldn't load model list: …" with Retry, does that.

Verify: in `launcher/search_tests.rs`, search for `model:x` and `opus` with no catalog and `catalog_pending` false, and
expect words about the failed load.

Fix: when the catalog is `None` and not pending, say that the models could not be loaded and point to Retry, in the
style of the words for efforts: "Couldn't load models. Use Retry next to the model list error, then try again." Keep the
warning color. Check that the form shows its Retry line wherever these words can appear: it doesn't for a custom agent,
for an agent that is no longer offered, or on the Command tab. The test and the comment change with it, and R-PZ31S
should name the case. It fits best in or after PR 2 of the plan, which changes the same function and the same comment.

Confidence: confirmed from source; not executed.

Possible cover: none found.

The whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9 adds this. Following the advice
does not work either. Typing "opus" in the Model field and pressing Enter does nothing at all: `model_enter`
(`crates/gui/farhelm-gui/src/launcher/view/model_field.rs`, first branch) returns without a word when the catalog is
missing and the text is a family word, whether the read is pending or failed. So the message sends the user to a field
that ignores the word they just typed.

A fix should give the Model field words for this state too, and point to the Retry beside the load error
(`catalog_error_line`, `crates/gui/farhelm-gui/src/launcher/view.rs:2248` and 2318). To verify, fail the catalog read,
type `opus` in the Model field and press Enter. Confidence: confirmed from source, not run.

The note beside the Model label says "0 for Claude" in this state, as if Claude had no models, and for a moment while
the list is still loading (`crates/gui/farhelm-gui/src/launcher/view/model_field.rs:315-334`). Leave the count out until
a list has been read. A full model ID works in this state, so the words in the Model field could be "The model list
didn't load. Retry, or enter a full model ID."

R-HX6HR covers waiting before the list arrives and not a failed read. PR 1 of
`plans/queue/launch-answers-tell-the-truth.md` gives text left in the field an error when the list cannot be read. It
keeps Enter's behavior and does not mention the count, so check after it lands which part remains.
