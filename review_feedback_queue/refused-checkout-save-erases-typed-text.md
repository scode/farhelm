# A refused save in the checkout settings erases what the user typed

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user types `work/checkouts` as the default checkout folder and presses Save. Farhelm answers that the path must be
absolute, and the field has already gone back to its old value, so the whole path must be typed again. The same happens
to a post-clone script of many lines if it is too long, or if the stored command was changed elsewhere in the meantime.
The message then asks the user to review the current value, but their own text is no longer anywhere.

## Details

`save_answered` calls `discard` on every refusal and then reads the stored value again
(`crates/gui/farhelm-gui/src/settings/checkout_field.rs:534-550`, `drafts.rs:317-320`). The refusals are the checks in
`crates/farhelm-helm/src/checkout_config.rs:1681-1728`, the conflict answer (`:1177-1190`) and a failed write. Host
settings and the launcher's first-time folder field use the same view.

The behavior is pinned by `a_refused_folder_discards_its_draft_and_keeps_the_reason_across_sections` in
`settings/tests.rs`. The notification settings one page away keep a refused form for correction.

A fix keeps the draft after a refused check, since the stored value did not change. After a conflict it loads the new
saved value as the base and keeps or offers back the user's text.

Confidence: confirmed from source.

Suggested bucket: `other`. Unsaved form input is not user-owned work under the bucket rules. A lost long script would
argue for `high`.

Possible cover: `R-ZAXXN` makes discarding a refused change the default and lists editors that keep a draft the user can
correct as exceptions. `R-8YPQ2`, `R-V8TGG` and `R-C4076` specify the discard here. None gives a reason, so a fix also
changes these rules.

This came from the whole-product user-experience review, by reading source. Nothing was run. The defect is still there
on main at f3cacd97a.

The field is also drawn in Host settings and, the first time a checkout is made, in the launcher, where it goes back to
empty. The other sections of Host settings keep a refused value.

The comment in the code gives as its reason that "A refusal discards the edit now so even a failed read cannot leave the
rejected intent around". That fits only a stored value that has changed meanwhile, not a mistyped folder. The refusal
speaks of the "checkout root", a name that no screen uses. The test
`the_host_folder_saves_under_the_hosts_key_and_use_default_clears_it` covers the field for one host. R-GG4C8 and R-V8TGG
are the rules to compare.
