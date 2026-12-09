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
