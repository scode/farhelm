# Launch ignores a choice typed in the launcher's command box but not confirmed with Enter

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user fills in the form, types "fix login bug", "host:build-box" or "guarded" in the command box at the top, sees the
matching row highlighted, and clicks Launch. The launcher closes and the session starts without that name, on the host
the form had before, or with the permission mode it had before. Nothing says the typed choice was left out, and the text
is gone with the launcher.

## Details

The launch refusal reads the command box in one case, a pending `gh:` query
(crates/gui/farhelm-gui/src/launcher/view.rs:1418, using `search_holds_repository_query` in
crates/gui/farhelm-gui/src/launcher/view/checkout.rs:362). `submit` (crates/gui/farhelm-gui/src/launcher/view.rs:1673)
sends the draft and never looks at the box. Clicking Launch takes focus from the box, which closes the results
(crates/gui/farhelm-gui/src/launcher/view.rs:882-887) before the click acts.

The comment on the `gh:` check says it holds Launch because the existing folder "is a destination the user is trying to
replace". That is as true of a typed host, folder, model or permission.

To verify, complete New's form, type `guarded` with YOLO chosen, click Launch and read the request.

A fix would refuse Launch while the box holds text and say to press Enter to apply it or to clear the box.

Confidence: confirmed from source. Bucket: `high`; both reviewers suggested `other` because the form shows the values
that will be used. It is placed higher because the dropped word can be the host or a safer permission mode, so the
session can run on the wrong machine or with fewer safeguards than the user typed. It is not in `highest`: the user did
not confirm the choice, the form shows the real one, and a host that asks before YOLO still asks. R-EDRXC says search
text "never silently becomes the session name on submit", which rules out applying it unasked and does not accept
dropping it unsaid. R-VPVPC covers only `gh:`. The queued `typed-model-dropped-by-launch-press.md` is the same kind of
loss in the Model field. This finding came from the whole-product user-experience review and was read from source, not
run.
