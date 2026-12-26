# Add host's sandbox form greys out Continue without saying what is missing

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

In the sandbox form Continue is simply grey when something is missing, and its hover help describes what Continue does
when it works. The confusing case comes after writing a new recipe that Tensorlake cannot run: the editor closes, the
recipe field does not hold the new recipe, no message appears and Continue is grey. The user has to open the recipe list
to find the reason.

## Details

`continue_button` (`crates/gui/farhelm-gui/src/hosts/add/tensorlake.rs:526-545`) disables the button unless
`can_continue`, and its help is always `CONTINUE_HELP`. `proceed()` has the right sentences ('Enter a name for the
host', 'Choose a recipe' and the recipe's own refusal), but a disabled button cannot reach them; only Enter in the form
does.

`editor_left` (about 351 to 382) selects a saved recipe only if `recipe_refusal` finds nothing wrong, and drops the
reason otherwise.

Verify: save a recipe with an unsupported base from Add host and read the form's state. Fix: put the current refusal in
the disabled button's help, and show it as the form's error line when a recipe just saved cannot be selected.

Suggested bucket: `other`, because the form is short and the reason can be found in the recipe list.

Confidence: Confirmed from source.

Possible cover: No rule or record was found that covers it.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was built or run. The
code on the main branch of 2026-12-24 still behaves this way.
