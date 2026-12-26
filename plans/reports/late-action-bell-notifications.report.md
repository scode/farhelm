### What this was about

After 20 seconds a slow host could leave a red message on a session for hours, even after a successful restart. If the
action failed later, the reason often went only to a log. Farhelm now says it's still waiting. Once it gets the result
it clears the waiting line. Each notification distinguishes a failure from an answer Farhelm couldn't confirm and names
the action, host, session and reason.

### Things you should know

As agreed, only problems that arrive after Farhelm's 20-second wait go to Notifications. A timeout reported by the host
itself still shows as an error where you acted. Each failed launch gets a separate entry. Rename also shows the reason
in the open editor. Saving the same title twice exposed a gap in the proposed title check. An earlier success could
close the editor while the second Save was still pending. The editor now checks which Save finished, even if both finish
before the window updates. It closes only on its own success with a matching title and unchanged draft.

A terminal tab that opens late appears without taking focus. Two closes on one session settle independently. A tab
that's already gone counts as closed and adds no notice.

The agreed limits still apply. If Farhelm couldn't save the notice or a filter hid the session during a success, the
line can stay until the session's next action or a window reset. Repeating an action before the first finishes can clear
the second line early. Its own late failure still reaches Notifications.

### Open questions and possible follow-ups

No decision needed. The launcher can still offer another launch after a slow one succeeds. The plan left that separate
because matching a new session to its launch is outside this change. The existing feedback about that risk stays open.
The guide still describes errors staying on the row. I left a pointer for the docs refresh because code plans leave
guide edits to that separate pass.

As agreed, if a success arrives just after the helm removes a host or adopts a new identity, one small record can remain
in memory until the helm restarts. The plan accepted that cost to keep cleanup simple.

### PRs

- [#6887](https://github.com/scode/farhelm/pull/6887/changes) Report late problems with session actions and launches.
- [#6889](https://github.com/scode/farhelm/pull/6889/changes) Clear waiting messages and protect edits made during a
  slow rename.
- [#6892](https://github.com/scode/farhelm/pull/6892/changes) Report late terminal tab outcomes across disconnects.

### Checks run, reused and skipped

On Linux, the recorded Rust test runs used four slots, no retries and selections from
`cargo nextest run --locked -p farhelm-helm -p farhelm-proto -p farhelm-helm-client -p farhelm-gui --lib -E 'test(/…/)'`.

- Session routes, notices and list updates passed 935 tests on `c789c18d` (run `6d19fccc-a623-4c17-a52f-58c784280a70`).
  An initial warm build caught a partial edit. Run `2c953d80-eb9b-4228-9471-6d4b35890665` then caught a missing field in
  a test fixture. Neither reached runtime.
- Operations, session list, launcher, notices, main view and drafts passed 2,020 tests on `b092f433` (run
  `9405d45a-74b9-4d96-92b4-0996c622ef58`).
- Tab and related tests on `3c26027e` passed 725 of 727 (run `a3fc507a-548c-4c55-aae7-9a58e9b603d1`). Two new tests sent
  notices without installing the initial feed. I corrected both fixtures.

  All five focused checks passed on `13a4ae52` (run `f43b912f-1e88-40d7-84f6-52cd3afc7f16`), including both failures.
- The Rename dialog, tab strip, terminal tabs, session rows, Stop notices and launcher passed the screenshot comparison
  on `13a4ae52` (`scripts/check-gui-goldens.py`, run `bdb95b0b-9db2-45cf-b4ce-91a88ad43e67`). The later edits to Save
  handling and notice wording didn't change the scenes. I reused this comparison.
- Intermediate checks on overlapping Saves passed 838 tests on `d8a9d23e` (run `ba32526f-a44f-4417-b996-f06f855cbdbe`)
  and one cleanup test on `1664e71e` (run `a72372a9-1d32-4d9f-86da-421d951159cd`). These covered an earlier design that
  kept the result on the session row. Review found that a filter could hide the row while two failures arrived together.
  The editor now gets its answer even without the row.
- Two builds stopped during compilation with exit 143 (runs `85f95d95-854d-4f73-898f-5bf54646439e` and
  `edaa1076-bd24-48f2-b321-a02bb962b9c5`). Neither ran tests. Splitting the builds reduced peak demand. The helm passed
  196 tests on `7684f90a` (run `15e40c61-7e67-47f6-9322-902c726d3f67`), including both reply orders, filtered sessions
  and tab IDs containing colons. The GUI, client and protocol passed 759 on `94d6e5a1` (run
  `3130a1a4-0faf-4ac3-8452-11542babe15a`), including a host disconnecting after Save.
- On `e5df8fd8`, the same tree as `05a5c037`, I reran the affected checks after the wording review. The helm passed 118
  (run `8c2ec322-a4fc-44f7-8710-9ba8e1b1641c`) and the GUI passed 192 (run `4db01cf0-3874-4e15-981d-053fcea5369f`). The
  other checks above still cover the unchanged behavior. No runtime skips in the passing selections.
- Rust formatting, dprint on changed Markdown, changelog format, instruction links, test delays, TODO references and the
  spec checker passed. The spec checker reported 383 warnings and no errors. I skipped the full workspace and real agent
  runs because the tests above exercise the slow host replies and UI updates directly.

### Review gate

Opus High reviewed each PR. I addressed the findings, including the cases where a host reconnects or the editor outlives
the session row. The whole stack went through spec review and independent reviews of the corrections. I verified the
last summary clarification and wording changes locally. No decision remains open.

Gemini 4 Neon High found four wording issues. I revised the waiting message, identified the launch or restart in the
window banner, clarified what happens when a host changes and named terminal tabs explicitly in Notifications.
