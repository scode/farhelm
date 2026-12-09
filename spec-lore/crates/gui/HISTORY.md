# History: crates/gui

Read before changing or removing a cited rule; nothing here is a current rule.

## Origins of the GUI-wide rules

- undated (R-1CA9Z): the old GUI decided app-wide concerns one feature at a time (focus, popover placement, late
  replies, escaping, drafts), and an audit of its fix history found that most bugs were a rule one path followed and a
  sibling path missed; that audit is why each app-wide concern has one owner and one enforced mechanism; source:
  I0034.2.
- undated (R-Z4SXM): the GPUI desktop app (macOS and Linux) replaced the Dioxus GUI; source: I0033.1.

## Corrections at the spec split

- undated (R-Z4SXM): the old text listed "the escape table, the store and drafts logic" among the framework-free GUI
  crates under `crates/gui/`; at the frozen revision the escape table is `farhelm_proto::text` and the store and drafts
  are modules of the GPUI app crate (`scripts/check-crate-layering.py`'s docstring repeats the old list); source:
  I0038.1.
- undated (R-WTHDF): the notice obligation was written as a future one ("when the desktop app first links the GUI
  crates' ports, the same change embeds their notices"); it was fulfilled by `farhelm_gui::PORTED_CODE_NOTICES` and the
  Open-Source Notices window before the split; source: I0189.3.

## Decisions

- 2026-12-08 (R-F7X9C): decided that any explicit reference from the binary's startup keeps a crate's actions linked and
  no dedicated `init()` is required, settling the open question between I0215.1 (keep an `init()` the binary calls) and
  the code, whose bootstrap reaches the actions through `actions::install`; source: resolved on the maintainer's behalf
  2026-12-08, at their request, as a question needing no product judgment
