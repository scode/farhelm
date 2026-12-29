# Undoing the first prefix edit silently checks a remembered wrapper in Save as template

Reviewed commit: 9cace0a08e98a78c996992e9d5dabdcb766d206b

## TLDR

After pasting in the wrapper and undoing, saving a template with the default checklist can pin a remembered prefix or
explicitly clear one on later use.

## Details

Review composer-5/l9 at 9cace0a08e98a78c996992e9d5dabdcb766d206b

CONTRACT/session-creation.md:110-114 newly promises untouched state on first Undo. CONTRACT/templates.md:339-357 R-VB8K5
requires passive remembered defaults unchecked. Under crates/gui/farhelm-gui/src, launcher/draft.rs:1037-1040 loads a
passive prefix. launcher/view.rs:1356-1377 calls edit_wrapper even on return to untouched, changing only the editor
origin afterwards. launcher/draft.rs:1119-1123 sets wrapper_explicit true. templates/save.rs:119-121,148,177-191 offers
even an empty prefix and includes it as a checked reset. Compare the checklist before and after Undo using the passive
setup in templates/save_tests.rs:304-320. Preserve the initial explicit flag with the loaded prefix and restore it on
Undo, retaining true for deliberately selected values. This setter predates the new Undo guarantee, which now restores
only spelling ownership.

Suggested bucket: other, a visible checklist default that can change later template behavior. Confidence: checklist
behavior confirmed by source inspection only. Contract interpretation likely. The distinction in
launcher/draft.rs:419-422 is intentional for a loaded template that already represents an explicit choice. That is why
the fix must preserve a separate flag. R-VB8K5 says “the user changed or cleared them” and does not say whether that
includes an undone change. I read the new R-YQCPT promise to restore untouched state together with “a passive remembered
value must not become a template edit” to exclude fully undone edits. If the checklist deliberately remembers even
undone changes, clarify that boundary in the spec.

Possible coverage: none
