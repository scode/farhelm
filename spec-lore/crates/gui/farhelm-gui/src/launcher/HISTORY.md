# History: crates/gui/farhelm-gui/src/launcher

Read before changing or removing a cited rule; nothing here is a current rule.

## The in-flow folder list

- undated (R-V3TH6): the old (browser) app had an in-flow folder list; removed as the field lost focus, it resized the
  dialog between press and release and moved Launch away before its click, which is why the desktop list floats on a
  non-focusing popover; source: I0509.5

## Port provenance

- undated (R-392EN): SPEC_impl described the automatic folder check in terms of the deleted Dioxus launcher (debouncing
  "in a resource", a `BrowseAuthority` generation, a component-owned task, `browse_reply_is_current`); the GPUI launcher
  ported that behavior to `CheckKey`, `CHECK_AFTER` and its `latest` state; source: I0492.1, I0492.2, I0492.3
- undated (R-V6FWR): unlike the old app's timer, the escalation banner's eight seconds keep running while the window is
  inactive; the code records this as a deliberate deviation in its module docs; source: I0501.8

## Decisions

- 2026-12-27 (R-T0FGA) The maintainer confirmed in plan `surface-sequence-choice-loss` that a direct sequence ending on
  an agent compares the final automatic mode with every earlier effective agent permission (R-5RZZ4). Passing through a
  shell leaves those permissions in the comparison. The two ends still suffice for a batch in an open launcher.

- 2026-12-27 (R-AVXBQ) The generic advice to look for an ID in a continuation error could suggest that any such ID would
  work. The `direct-agent-codex` plan restricted Codex (Farhelm) to roots Farhelm captured on the same host in the same
  folder. The field explains this even when the user can leave it empty.

- 2026-12-08 (R-NGHY8, R-SK9D8): decided that a loading checkout preview refuses the hook-setup answer while the YOLO
  answer waits for it, settling the open question between the hook-setup reading of I0131.2 and the YOLO reading I0131.1
  suggested; source: resolved on the maintainer's behalf 2026-12-08, at their request, as a question needing no product
  judgment
- 2026-12-12 (R-JE7NV): the rule said Arrow and Enter reach the model rows "through the input's active descendant",
  wording carried over from the old web launcher's combobox (I0513.3); the GPUI model list never wired that
  relationship, since vendored GPUI honors an active descendant only under a focused ancestor and the rows live in a
  separate popover layer. The maintainer chose to describe the non-focusing rows as built and record the missing
  relationship as an accepted gap rather than patch vendored GPUI; source: the triage outcome
  `trailing-experimental-model-accessibility.md` (2026-12-12), executed by the `experimental-agent-labels` plan
- 2026-12-21 (R-G1BPM) In `environment-create-consent`, the maintainer chose the displayed resources as the limit on
  billed preparation. With a 40 GB offer, a 20 GB source can become 30 GB but cannot become 50 GB and still be used.
  This puts no limit on elapsed time or the bill.
- 2026-12-22 (R-EPZTY): the maintainer chose to state that a launch under the sandbox skip setting uses the recipe's
  current saved size, rather than have the launcher carry the size it last showed through the press and the hook-setup
  question; source: triage outcome `trailing-launcher-creation-question-reads-live-state.md` (Q10)
- 2026-12-25 (R-T7TEN): the plan's executor changed this rule to match the product rule it serves (R-2456G). Search can
  now set a permission over an agent that Farhelm no longer offers, and old Cursor never offered Guarded. Compared by
  its effective permission, a switch from that Guarded to an agent in YOLO would have raised no notice. Source: plan
  `launcher-finds-agents-and-models`.
- 2026-12-24 (R-CE2QH): the maintainer decided that everything works with only the keyboard, and that what the user
  typed last wins. Until then Up and Down did nothing in a focused model field whose list was closed, and text typed
  after Escape could join the words "Harness default". The plan made those words, and the spelled-out form of an id with
  invisible characters, a placeholder, because neither is an id. A real id stays editable in place. Source: triage
  outcomes `model-list-does-not-reopen.md` and `model-typing-joins-harness-default-label.md`, plan
  `launcher-finds-agents-and-models`.
