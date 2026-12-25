# A card for an agent with custom permission flags says YOLO even when the flags are restrictive

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent asks to start or restart a session that uses the user's own permission flags, for example flags that make it
read-only. The card shows an amber YOLO chip, and the restrictive flags in another row. The user either believes that
the session skips all safety prompts and denies it, or sees a contradiction with nothing to resolve it. What Farhelm
means is that it does not read custom flags and treats them as YOLO to be safe.

## Details

Bucket: `other`. The warning errs on the safe side and the flags are on the card.

`ChipKind::of` (`crates/gui/farhelm-gui/src/approvals/model.rs:1123-1150`) maps every YOLO shield other than a claimed
one to the same chip, whose label is YOLO and whose words are "Subject to the host's YOLO setting"
(`model.rs:1170-1183`). Treating custom flags as YOLO is deliberate (`crates/farhelm-proto/src/launch.rs:981-983`).
Other places explain it: "Farhelm doesn't inspect them and treats the launch as YOLO" (`permission/words.rs:76-79`) and
"custom flags are treated the same way" (`hosts/settings.rs:631-633`). The test
`launch_chips_follow_the_session_lists_shield_for_every_mode` in `approvals/model_tests.rs` pins the chip.

A fix keeps the amber warning but labels the chip "Custom flags" and says that Farhelm has not checked them and treats
them as YOLO.

Confidence: confirmed from source.

Coverage: `R-BT402` says "The YOLO chip covers Custom launches set to YOLO". It specifies the chip and gives no reason,
so a changed label needs a change to that rule.

From the whole-product user-experience review at the commit above. Source and contract reading only; nothing was built
or run. Line numbers are at that commit. Main at `f3cacd97a` still has the problem.
