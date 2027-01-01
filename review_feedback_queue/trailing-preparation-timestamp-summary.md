# The preparation failure summary omits the required local timestamp when the viewer’s clock cannot give an age

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

Someone following the summary alone could leave users without a date for a failed preparation when their clock cannot
measure its age.

## Details

Review report recipes-2/f2 on 1c22e4615365b64b833b31c41207660812464b5b

R-P2A7C at CONTRACT/environments-recipes.md:206–210 requires how long ago it failed but never mentions what to show when
an age is unavailable. Lines 989–991 require a local timestamp then. A reader using only the summary might omit the age
as the running elapsed time does without a clock. The concrete None case at
crates/gui/farhelm-gui/src/settings/recipe_place_tests.rs:268–290 requires the date and minute. The code already handles
it at settings/recipes/prepared.rs:71–74. Include the 30-second refresh and local-time fallback in the summary so it
covers this case.

Suggested bucket: other, spec maintenance only. Confidence: confirmed from summary, detail and existing fixture.

Possible cover: R-SAQ39 governs how to format a clock time, not when to substitute it for an age. R-6JJR1 covers age
refresh.

Proposed drop: none.
