# A clone with an outdated effort or model is refused without saying which one

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

After an update of the model list, a user clones a session that ran with an effort level its model no longer offers. The
form looks normal, with the old level selected among the others. Launch says "The saved model or effort is no longer
supported. Choose a different one before launching." Neither control is marked. The user has to try one and then the
other to find out which.

## Details

`agent_refusal` (`crates/gui/farhelm-gui/src/launcher/request.rs:442-449`) gets a yes or no from
`selection_fits_catalog`. `selection_is_compatible` (`request.rs:964-997`) tests the model, the effort and the
permission separately, so the reason is known and then dropped. `displayed_efforts`
(`crates/gui/farhelm-gui/src/launcher/view/choices.rs:202`) adds a carried effort to the row with nothing that says it
isn't offered. The same sentence also appears when the failing test is the permission, which it does not mention.
Restart with keeps a stored permission unchanged, so it could reach that; no such session was checked.

To verify, read `a_carried_effort_the_model_does_not_offer_stays_offered`
(`crates/gui/farhelm-gui/src/launcher/view_tests.rs:2221`), which pins both the row and the words.

A fix returns which choice failed and names it, for example "Codex no longer offers Max effort for this model. Choose
another effort.", and marks that control.

Possible cover: R-KRCHY says that an invalid combination cannot launch and says nothing about the message.

Confidence: confirmed from source, not run. Suggested bucket: `other`; the user can recover and nothing is lost. This
came from the whole-product user-experience review at the reviewed commit. The problem is still in the source on main as
of 2026-12-24.
