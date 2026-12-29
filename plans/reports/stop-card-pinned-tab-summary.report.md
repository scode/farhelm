### What this was about

Someone reading the Always allow notes could scroll past the tab count in a Stop approval. If a terminal tab opened
then, the buttons stayed visible while the change from protecting tabs to closing them went unseen. You chose to keep a
live summary directly above the buttons.

### Things you should know

A displayed zero, even a last-known zero, means Farhelm refuses this Stop if any tab is open when it checks. A positive
or unavailable count gets an amber warning that Stop will close all open tabs. The existing 700 ms pause on changes
still applies. This changes what people see, not what an answer authorizes. The zero check still covers only this
request. A saved permission can survive a refusal.

In a window too short to pin the summary, a change in count, availability or freshness scrolls it into view once without
moving focus. You can scroll away. Returning to an approval also reveals a change that happened while another request
was open. When the keyboard needs to land on Copy ID and both cannot fit, the warning can be brief. Farhelm draws it
before scrolling to Copy ID, including when the other request disappears.

### Open questions and possible follow-ups

No product decision remains. I kept the approved wording. The reviewer suggested replacing “Stop will refuse if any tab
is open.” with “Farhelm won't stop the session if any tab is open.” and “Open terminal tabs unavailable” with “Open
terminal tab count unavailable”. The latter warning continues with “Stop will close all open tabs.”

### PRs

- [#7256 — Keep the tab warning visible when approving Stop](https://github.com/scode/farhelm/pull/7256/changes)

### Checks run, reused and skipped

On the final tree, the two focused return tests passed, then all 174 approval and covered-link tests passed. Earlier
runs exposed an outdated layout expectation, test setup errors, and missed scrolling on return and withdrawal. Each
reproduced behavior now has a passing regression test. Rust formatting, changed Markdown, test delay checks, changelog
format, instruction checks and spec checks passed. The last two reported two unrelated citation warnings and 366 spec
warnings respectively. I checked the appended archive entry separately because formatting the entire archive flags older
frozen entries.

I inspected and published both changed images in light and dark themes. The full Linux pixel comparison passed at
`d5342e76`. I reused it because the later scroll changes require switching requests and do not affect the captured
scenes. Strict Clippy stopped on an existing large enum warning in the protocol crate. A nonfatal run at `d5342e76`
found no warnings in touched files. It predates the keyboard recovery fixes. I skipped unrelated suites because the
changes are confined to the approval display and scrolling.

The recorder captured these Linux runs.

- `cargo nextest run --locked -p farhelm-gui --lib -E 'test(/withdrawing_the_focused_request/) | test(/returning_to_a_stop_card/)'`
  passed in 06dd6ca2-41b7-46cc-9d2b-4eb83bf2108c. Earlier focused runs reproduced the missed warning on return
  (53de65e5-d104-4ea3-bc28-09a8589512a3), withdrawal (bd373e74-e222-4fa3-815b-2d20749e80d8) and the offscreen keyboard
  landing (049e662a-9308-4e44-93dc-eed09636a73f). An incomplete fixture invalidated
  fd4814b5-b1c9-43f7-a461-b165352c253e.
- `cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^approvals::/) | test(/covering_the_link_panel/)'` passed
  in e4eb5479-b44c-48e1-9f46-0d195b057673. The old layout assertion failed in 8d51c9ef-720f-43d5-972f-6bb4ac2fae78 and a
  repeated-switch fixture failed in 7056d437-810c-48ce-972c-849ac8a4f546.
- `python3 scripts/check-gui-goldens.py --jobs 16` passed in 7d7c37d3-76aa-4993-b582-269f7991685f after the image update
  in 17ca20e7-4fc8-41a8-b451-b89ec95b59c2.

### Review gate

Opus High flagged a missed warning on return, outdated comments and pending image publication. All three are resolved.
The full spec review and two follow-up reviews covered automatic keyboard recovery, delayed layout changes and the
matching product summaries. The last review was clean. Gemini 4 Neon High reviewed the combined wording once. I retained
the approved labels as explained above.
