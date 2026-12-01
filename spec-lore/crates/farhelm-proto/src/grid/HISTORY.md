# History: crates/farhelm-proto/src/grid

Read before changing or removing a cited rule; nothing here is a current rule.

## Protocol changelog

- undated (R-HJEGZ, R-W8FW7): protocol 68 added grid streams beside the byte streams that terminals in the supervisor's
  private tmux server sent, with a `grid` capability on `Attach`, a stream kind on `Attached` and a
  `{"type":"stream","kind":...}` notice from the helm that told the browser which terminal component to build. Protocol
  77 removed the byte streams with the old terminals and xterm.js. The removal was a bump rather than an additive change
  because an older peer of the same protocol would still send and expect what a newer one no longer reads (a supervisor
  streaming an old terminal as bytes, a helm refusing a grid answer it did not ask for); a helm and supervisor of
  different protocols refuse each other at the hello, so a remote host showed Needs update until it was updated. When 77
  shipped, a browser page left open across the update misdrew its terminals until reloaded; keeping the stream notice
  for such pages was considered and not done. The desktop app has no such page; source: I0300.2
- undated (R-D8EV6, R-N619G, R-VMZVR): protocol 72 replaced the JSON `rows`, `frame` and `history` messages with
  fixed-field little-endian binary records. The JSON encoding repeated keys and style arrays through the full
  scrollback; the committed grid benchmark supplies matching workloads for measuring the replacement; source: I0303.3
- undated (R-ZNM9G): protocol 86 added row flag bit 1 for wide-wrap padding; source: I0304.2

## The browser client

- undated (R-S12KR): the old browser grid client's node tests over the same fixture corpus went with that client;
  source: I0305.4
- undated (R-29ZYE): the bound keeping counters within JavaScript's exact integers came from the browser client and
  outlived it; the format keeps it as written; source: I0304.4
