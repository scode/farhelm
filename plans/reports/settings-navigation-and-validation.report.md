### What this was about

Closing Settings while a save was pending could leave the reason for a refusal off screen. Several pickers and switches
only suggested trying again. Search could leave the result below the fold or behind a credential editor. Keyboard users
lost their place after editing a recipe or credential. A successful ntfy test sounded like proof that the alert had
reached the phone, even if the user had never subscribed.

### Things you should know

Settings shows the helm's reason and keeps the warning when turning confirmations back on fails. Search reveals groups
without moving focus out of Search. Opening a Credentials result preserves any draft behind **Resume editing
credential**. Closing an editor returns to the prior control or the edited row. After deletion, the next row takes its
place, then the previous one if there is no next row.

The ntfy card explains how to subscribe. A test confirms server acceptance and tells you what to check if the alert
never arrives.

### Open questions and possible follow-ups

The helm saves a replacement even if delivery fails. The Credentials overview lists each affected host and why. The host
may still have its old value. Resolve the reported issue and reconnect the host for a fresh delivery, then restart agent
sessions and open new terminal tabs to use it. In this case ordinary Save can still return to **Add** instead of the
edited row when **Edit** had focus. This remains a gap in keyboard focus restoration. Jumping down a long list could
hide the delivery warning. When saving as part of closing Settings, the warning stays visible. A persistent warning
outside the list could let us revisit that exception separately.

Two wording tradeoffs remain because the plan prescribed the exact text. If the helm's reason ends in a period, you can
see two periods before the confirmation warning. And "this topic" in the ntfy success message means the saved topic even
when you have typed a different one. The notice beside **Send test** explains that it uses saved settings. A future
wording pass could say "the saved topic" and put the warning before the reason.

These changes address the five reports. Choosing a section in the sidebar can still leave many Tab stops before the page
contents, and Enter in some fields still does nothing. Those are separate keyboard decisions outside this plan. I
recommend planning those two together next. We could share the page-entry behavior across sections once the keyboard
interaction is settled.

### PRs

- [#7390](https://github.com/scode/farhelm/pull/7390/changes) keeps save errors visible and shows the reason.
- [#7393](https://github.com/scode/farhelm/pull/7393/changes) takes search to the result and restores editor focus.
- [#7396](https://github.com/scode/farhelm/pull/7396/changes) explains ntfy subscriptions and test results.

### Checks run, reused and skipped

All 684 Settings tests passed after correcting the focus and visibility assumptions in several new tests. After
strengthening the subscription test and formatting the link, all five affected tests passed again. All 45 credential
tests passed after moving **Resume** above earlier delivery warnings. All 685 Settings tests passed again after the
final wording change. I reused the screenshot review because the later edits affect only a credential state and a switch
refusal absent from those scenes. I inspected the four changed light and dark screenshots and published them.
Formatting, spec, instruction, changelog, TODO and test-delay checks passed with existing warnings. I skipped the full
workspace matrix because the changes are confined to Settings. The click tests simulate macOS focus behavior.

Recorded worker runs used `cargo nextest run --locked -p farhelm-gui --lib -E 'test(/settings::/)'` or a narrower filter
to check the affected cases.

- An initial sync failed before testing. Two focus setups failed in `774ded81-095e-49dd-88a6-76f25ec66dee`. Three
  targeted cases passed in `5d4fb4d9-c6db-41b7-a456-fb4df77e7195`.
- A misplaced method prevented compilation in `30a860cd-ae7e-4382-b516-24e344b07ce6`. Three new tests had visibility or
  input setup errors in `5101cfe0-092f-4fa8-a29b-03c43d92df07`. Eleven targeted cases passed in
  `407921e7-f810-4895-9409-e296af6b4a75`.
- Settings passed in `3f72703e-358b-48a2-b6ab-046f5b1dba4d`, ntfy in `8c0ef2c7-ec4d-48ed-aa4d-225669288801`, credentials
  in `f2f3ccb2-db25-48b9-b1d2-ea731b50b402`, final Settings in `c2de069b-c3e3-4309-abd9-50ff418711b9`.
- `scripts/boat/boat-tests.ts goldens … --update` passed at `b4232e4de41860593a4c703f7e0c79d6c81aa913` in
  `4d5914be-9904-4e2d-ad87-bacc048dbfd5`. A duplicate local build stopped before tests and supplied no evidence.
- `cargo fmt -p farhelm-gui --check`, `dprint check …`, `git diff --check`, `python3 -B scripts/spec-for check`,
  `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check` and `python -B scripts/check-test-sleeps.py` checked formatting, references
  and project rules. The spec check passed after correcting a test citation.

### Review gate

Astra reviewed all three drafts at medium effort. The review caught a case where a mouse click on a different row lost
the keyboard user's previous place. The fix and its regression test passed. The combined spec review found that earlier
delivery failures could push **Resume** out of sight. A follow-up review verified the fix. I corrected remaining
comments locally after review. Gemini 4 Neon reviewed the wording at high effort. I aligned the hook error with **Offer
hook setup reminders** and kept the two prescribed messages above.

### Landing

Main changed host delivery warnings. They concern a host's credential selection, separate from the credential editor's
list of missed deliveries. I checked that the template naming switch still feeds quick launches and that search still
finds the expanded dictation help.

The two-part independent review and follow-up reviews caught cases where clicking Edit on one row lost the keyboard's
place on another and where Search hid the reason a credential Save or Delete failed. I fixed both lists' focus handling.
A failed Save with no unsaved changes now marks Credentials while hidden. A failed Delete doesn't claim a Save failed.
Close shows either unseen failure first, even if there is no draft to ask about. The overview can show the reason
without reopening the editor. I also corrected the description of the priority shown after a successful ntfy test. The
exception for missed deliveries and the wording tradeoffs in the report still apply.

I checked templates, Settings and dictation against one another and intervening changes on main. A separate review
reached the same conclusions. All three stacks had full independent spec reviews followed by reviews of the landing
fixes. I kept the other plans' changes in the task list, effort index and spec history.

The SSH worker was unreachable. The recorder ran these checks on x86-64 Ubuntu boats with no runtime skips.

- `cargo nextest run --locked -p farhelm-gui --lib` passed 8,022 tests on 4ad530ed
  (2645a623-9754-46eb-84de-fc97d0da1b72). Nextest skipped 28. I reused that run outside the Settings and voice changes.
  Adding `-E 'test(settings::) | test(voice::) | test(voice_final_minute_fits_above_the_draft)'` passed 878 tests twice
  (974688bb-5c79-4308-a485-685b526b653d and 351f430d-4ff8-42b2-a5bd-1c44177aa634) and 879 with the extra Delete case on
  ececf3c4 (53727183-24d3-44c3-bba0-314bd02b9317).
- `python3 scripts/check-gui-goldens.py --update` produced the same four altered approval scenes on both runs
  (4dadbe2e-fa36-4f03-9e18-db5ce046eed7 and 3fb7bb16-287d-4d8f-b84a-8d0930c327f2). I inspected them, published the
  second set and ran the full comparison without `--update`. All 892 matched on ececf3c4
  (bab78dc4-137e-4090-a752-a9190d33fb72).

Rust and Markdown formatting, test delay rationales, changelog, task assignments and instruction links passed with two
unrelated missing heading warnings in earlier plans. `python3 -B scripts/spec-for check` passed on the rebased stack. I
skipped workspace-wide tests and manual CI because the selected checks cover the interactions and fixes. The earlier
strict Clippy failures were in unchanged code.
