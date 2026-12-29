### What this was about

When a remote host failed, people had to read past a long command to find the error. Setup sometimes showed literal
escapes, a refused session operation could name a host by number, and a stopped remote Mac could send someone looking
for a way to start Farhelm by hand.

Hosts now shows the reason first, with the step, command and exit status below it. Copy keeps the same evidence. Setup
preserves line breaks and offline refusals name the host, say what happened and make clear that nothing was queued.

### Things you should know

- Add host and Host settings explain SSH ports. For a new address use `ssh://user@host:2222` or set Port in SSH config.
  Tailscale needs the config entry. Earlier addresses can still be saved unchanged, imported and reused.
- Hosts, the attention list and the session card distinguish cancellation, expiry and an SSH refusal when the running
  app can tell. A second question alone proves nothing because two servers can ask for the same key. Farhelm never
  blames a particular answer. After a restart it keeps the wait for a retry and uses general wording.
- If SSH reached the machine but Farhelm is stopped or missing, the app points to Update in the host menu when that
  command can help. On a Mac with the desktop app, Update can direct you back to that app. A connection drop alone never
  triggers this advice. The menu explains when Update reinstalls the same version. Its description stays put while the
  menu is open so a reconnect doesn't interrupt a choice.
- If a host reports a different identity, the refusal directs you to compare both identities in Hosts. Shortening them
  in the refusal could hide the only difference.

### Open questions and possible follow-ups

The work addressed all seven findings and a separate complaint that Update always promised a newer version. The shared
error formatting helped across Hosts and setup. What to do next depends on the host's state, so I recommend continuing
with the already planned Hosts panel work on finding the right explanation, deletion context and setup errors. Reassess
after that before scheduling more of the remaining unverified reports.

SSH messages that the app can't confidently classify still get general wording. For example, a banner imitating
Farhelm's internal connection marker across the instant an answer is sent could obscure a refusal. The sign-in command
itself doesn't emit that marker. I left that artificial case alone because the original error remains available and the
app avoids guessing.

### PRs

- [#7303](https://github.com/scode/farhelm/pull/7303/changes) Put the failure before the command and make setup errors
  readable.
- [#7309](https://github.com/scode/farhelm/pull/7309/changes) Name offline hosts and explain how to enter an SSH port.
- [#7315](https://github.com/scode/farhelm/pull/7315/changes) Explain sign-in outcomes and repeated questions.
- [#7320](https://github.com/scode/farhelm/pull/7320/changes) Point stopped hosts to Update and distinguish reinstalls
  from upgrades.

### Checks run, reused and skipped

I ran recorded Linux nextest selections for the changed behavior. The selections overlap. I reused earlier results where
later work left the tested behavior alone.

- Diagnostics and setup, 1,260 passed at `ddaeb2f1`. SSH address and refusal checks, 813 passed at `efa37897`, then 17
  passed at `9639dedc` after changes to the advice.
- Sign-in, 183 helm and 630 GUI and protocol tests passed at `63c59b02`. After the review fixes, 43 targeted tests
  passed at `6ec4f73c` including repeated and partial error lines and the identity refusal.
- Recovery, 327 helm tests passed at `c4bf603f`. Three GUI failures exposed the menu closing during reconnection. All
  three passed after the fix, then all 653 selected GUI and protocol tests and all four host connection end-to-end tests
  passed at `8e9c9f4e`.
- After the wording review, 769 of 770 helm tests passed at `4b65ad28`. I updated the remaining test's punctuation
  expectation. It and all 614 selected GUI and protocol tests passed at `0e0a448d`. The other 769 results still apply
  because only the test expectation and screenshot references changed.
- I inspected the 20 changed Linux screenshots in light and dark mode. The last full comparison covered the earlier
  changes too. Formatting, changelog, TODO, instruction, test delay and specification checks passed with existing
  warnings. Interrupted builds and a partial source build supplied no passing evidence. I skipped the full workspace
  suite because the changes concern host diagnostics and recovery guidance.

<details>
<summary>Linux recorder runs and nextest selections</summary>

The recorder ran `cargo nextest run --locked` with the packages and targets below and the numbered `-E` filter. Some
worker commands stopped before recording began and have no run ID.

```text
e4bbc6e2-e7ab-4b6f-88f4-aaee4919df90  build failed  -p farhelm-helm -p farhelm-gui -p farhelm-proto --lib  filter 1
3f690476-3f05-4bde-b1c3-ae2cbd3b33e5  passed  -p farhelm-helm -p farhelm-gui -p farhelm-proto --lib  filter 2
666512b8-7810-49d6-903f-fbb103309800  passed  -p farhelm-helm -p farhelm-gui -p farhelm-proto --lib  filter 3
0e740cc7-4f94-49e9-b92e-d17bf476122c  passed  -p farhelm-helm -p farhelm-gui -p farhelm-proto --lib  filter 4
e4ea33eb-3df7-4cbd-bc1f-ad72f3fe16e0  passed  -p farhelm-helm -p farhelm-gui -p farhelm-proto --lib  filter 5
017c96c4-5d0d-4eee-a816-a0a862046b2c  interrupted  -p farhelm-helm -p farhelm-gui -p farhelm-proto --lib  filter 6
13163e34-6a9d-4dbb-8fcc-6221f88f6411  interrupted  -p farhelm-helm -p farhelm-gui -p farhelm-proto --lib  filter 6
b0b726ca-3544-45f4-84b4-c8d1117d664e  passed  -p farhelm-helm --lib  filter 6
4827c60c-71cc-42ea-8f22-0aca0d614470  passed  -p farhelm-gui -p farhelm-proto --lib  filter 6
177123e9-22a1-463f-8b23-19df868af41d  interrupted  -p farhelm-helm -p farhelm-gui -p farhelm-proto --lib  filter 7
1cb2c75e-bfc4-4940-99e7-620ab1c42ace  passed  -p farhelm-helm --lib  filter 7
d0dedd5c-c40d-4dae-93fa-364418dfd90e  test failure  -p farhelm-gui -p farhelm-proto --lib  filter 7
6f3b3326-20be-4ffa-9ce6-924fdde81c22  passed  -p farhelm-gui -p farhelm-proto --lib  filter 8
01449437-4d9f-4e5f-89ba-89b9fdbbd466  passed  -p farhelm-gui -p farhelm-proto --lib  filter 7
fbac1f8a-a280-4e86-954d-e57e46315bcd  passed  -p farhelm --test e2e  filter 9
19aacf83-8a31-4e2f-9549-f431cd114751  passed  -p farhelm-helm --lib  filter 10
6d4956ad-4073-465c-9775-b24a081c2364  passed  -p farhelm-helm --lib  filter 10
825b666c-a916-485c-8493-cc45b1b217a0  test failure  -p farhelm-helm --lib  filter 11
8fd46f80-d2c9-4dc5-8a30-8988dda7f1f2  passed  -p farhelm-helm --lib  filter 12
45a9d171-0285-40ba-9baa-96828259e83b  passed  -p farhelm-gui -p farhelm-proto --lib  filter 13

1  test(/^diagnostic::|^manager::.*(failure|remedy|ssh|sign_in)|^provisioning::(backend|setup_sign_in)::|^environment::podman_probe::|^hosts::|^session_pane::unavailable|connection_failure/)
2  test(/^diagnostic::|^manager::tests::|^provisioning::(backend|setup_sign_in|tensorlake_backend)::|^environment::podman_probe::|^hosts::|^session_pane::unavailable|connection_failure|codex_none_enters_setup_without_an_endpoint|backend_failures_leave_saved_values_and_safe_warnings|a_failing_step_is_reported_with_escaped_host_stderr|startup_output_reaches_manual_update_but_not_automatic_update_logs|^ssh::tailscale::|^ssh_sign_in::|automatic_sign_in::|a_tailscale_failure_reaches_hosts/)
3  test(/^diagnostic::|^manager::tests::|^provisioning::(backend|setup_sign_in|tensorlake_backend)::|^environment::podman_probe::|^hosts::|^session_pane::unavailable|connection_failure|codex_none_enters_setup_without_an_endpoint|backend_failures_leave_saved_values_and_safe_warnings|a_failing_step_is_reported_with_escaped_host_stderr|startup_output_reaches_manual_update_but_not_automatic_update_logs|^ssh::tailscale::|^ssh_sign_in::|automatic_sign_in::|a_tailscale_failure_reaches_hosts|^provisioning::tests::|^transport::|a_failed_uninstall_keeps_the_host_and_a_retry_finishes_it|a_startup_exit_is_neither_absence_nor_an_unreadable_version/)
4  test(/^hosts::|^sessions::.*(refusal|unreachable|replace|non_connected|stale_list|idle)|^manager::.*(stalled_greeting|startup_output|duplicate|status)|bare_port|option_shaped_destinations|a_bad_file_fails_loudly|host_management_refusals|refusals_never_echo_bundle_values|invalid_tailscale_addresses|^ensure::|^environment::auto_suspend::|cache_clear_requires_a_connected_host|recipe_session_task_reports_settled_connection_failures_before_cleanup|a_refusal_about_an_aliased_host|non_connected_state|refusal_text|hosts_refusal|a_hosts_status_names|replace_on_an_unreachable_host|creating_on_a_non_connected_host|a_terminal_socket_on_a_down_host|the_stale_list_survives|^store::.*(destination|tailscale|ssh)|^agent_requests::.*(host|refus|offline)/)
5  test(/^sessions::.*(refusal|non_connected|unreachable|stale_list|offline)/)
6  test(/^ssh_sign_in::|^sign_in::|^sign_in_form::|^hosts::|^session_pane::unavailable|^session_list::attention::|^ui_channel::|sign_in_evidence|agent_discovery_omits_private_connection_failures|ssh_expiry|ssh_answers|sign_in_uses_the_completed_attempt_or_only_the_known_phase|^diagnostic::|^manager::.*(ssh|sign_in|sign-in)|^provisioning::setup_sign_in::/)
7  test(/^manager::tests::|^hosts::|^session_list::(attention|row_tests|summary_tests|compact_tests|status)|^session_pane::unavailable|unreachable_causes_serialize_to_their_wire_labels|stopped_remote_refusal_points_to_update_in_hosts|^transport::|refusal_text|^ui_channel::/)
8  test(/a_new_build_a_lost_connection_or_a_greyed_command|connection_updates_keep_rerun_and_remove_actionable|remove_freezes_the_current_phase/)
9  test(/^host_connection::/)
10  test(/^ssh_sign_in::|^sessions::.*(non_connected|refusal)|a_refusal_about_an_aliased_host|^manager::.*sign_in/)
11  test(/^provisioning::|^sessions::.*(refusal|non_connected|unreachable)|^store::.*(destination|ssh)|bare_port|^agent_requests::.*(refusal|refus|offline|host)/)
12  test(/a_failed_cleanup_keeps_the_first_reason_once/)
13  test(/^hosts::|^sign_in::|^session_list::attention::|^session_pane::unavailable/)
```

</details>

### Review gate

Opus reviewed each PR. I addressed the findings, including the wording for a host that's still suspending and a refusal
followed by a disconnect. The full specification review found issues with identity comparisons, sign-in evidence, a port
guidance summary and comments. Two follow-up reviews covered the corrections. The last passed at `7cbb3931`. Gemini
reviewed the wording across all four PRs. I addressed all ten findings, including how the app names containers,
describes a reinstall and reads sign-in messages aloud. I checked those wording changes and updated screenshot
references locally. No specification obligation changed.

### Landing

All four PRs merged. The round also landed launcher-recents-and-waits, container-recipe-diagnostics and
agent-cli-ergonomics. Container-recipe-diagnostics builds on the same error text. The two fit together: Hosts and its
Copy button can show several lines, while a recipe's line in Settings still puts its reason on one line.

The only merge conflicts were in the index of the user experience effort, where I kept every removal and corrected the
counts.

**What I changed.**

- **Emoji in error output.** Farhelm spells out invisible characters in a host's error text, so that nothing can hide in
  it. This plan's version also did that to the invisible character that belongs to some emoji. A build script that
  prints "⚠️ mirror unreachable" would have shown up with `\u{fe0f}` after the warning sign. Farhelm already had a rule
  for leaving real emoji alone, and the error text now follows it. A test covers it. Two fresh reviewers checked the fix
  and found nothing wrong.
- **A test that would have failed on main.** This plan reworded the message you get when you use a sandbox that's being
  deleted, but one test still looked for the old words. The executor's test selections didn't include it. The new
  message is right, so I corrected the test.
- **A reference picture that was out of date.** Main had made copy buttons a little wider since this plan drew its
  picture of an unreachable host. I refreshed it. The report's screenshots otherwise still match.
- **Small corrections.** I gave one long type a name to satisfy the lint. I updated a test comment that still described
  the old advice for a stopped host. I added missing tests to the specification's lists of what enforces its rules. I
  also corrected two notes in the review queue that pointed to a finding this plan resolved. I checked these myself
  without a new review.

**Reviews.** I read the whole change and looked at every changed screenshot. Five fresh reviewers checked it against the
specification, and another compared the round's four plans with each other and with what main had gained. They found the
emoji problem, which I had missed, and the outdated comment.

**Leftovers.**

- **Emoji in the quoted output below an error.** The command details in Hosts quote what a command printed, and that
  quote still shows `\u{fe0f}` after an emoji, as it did before this plan. The error line above it is right. I left it
  because the plan said to leave that quoting alone, and nothing is lost or hidden.
- **Small differences in wording.** A few messages from this plan use a straight apostrophe where others use a curly
  one, or differ in whether "Choose Uninstall again" starts with a capital. I left them because they don't change what a
  message means, and changing them would have meant another round of review and screenshots.

**Run at landing.** Everything ran on one Linux machine, because the test worker couldn't be reached. The machine
restarted once during the round, and I ran everything it interrupted again from the start. The checks covered all four
plans together, on the finished version unless I say otherwise.

- All 7,860 of the desktop app's unit tests passed (`9b2b5613-897b-4317-b18e-b8d76f33dd75`). Another 28 tests run only
  on request. Most are speed measurements, and a few are parts of the screenshot comparison.
- Of 6,925 tests of the protocol, helm, supervisor and `farhelm` command, 6,924 passed
  (`f5dd68a9-5141-4826-81e2-c83317d0328c`). These included the end-to-end tests for host connections, restarts and
  restored backups. The one failure was a test that still expected host-ssh-error-clarity's old wording. After I
  corrected it, all 30 sign-in, grouped Stop and error text tests passed (`eac2352d-dc6b-467f-aa7b-560580e7350e`).
- These two runs were just before my last corrections. Those changed only that test, a type's name, two reference
  pictures and some notes.
- The first screenshot comparison found one picture out of date (`86717a75-a123-42ba-b5f6-d58f267b1bd9`). It showed the
  Hosts page with an unreachable host. Host-ssh-error-clarity had drawn it before main made copy buttons a little wider
  to fit "Copied". I refreshed it in both themes, and the full comparison then passed
  (`c30cea82-ce15-4b6d-b6e5-d8ebd0b6207d`).
- The lint passed for the desktop app, protocol, helm, supervisor and `farhelm` command after I gave one long type a
  name. I allowed three kinds of warning that main already had (`large_enum_variant`, `err_expect` and
  `cloned_ref_to_slice_refs`), because fixing them means changing code these plans don't touch.
- The changelog, instruction, test delay, formatting and whitespace checks passed. The specification check reports one
  error that isn't from this round. The queued plan terminal-input-and-scroll cites a rule that it will add itself. The
  error goes away when that plan lands.

```sh
cargo nextest run --locked -p farhelm-gui --lib
cargo nextest run --locked -p farhelm-proto -p farhelm-helm -p farhelm-supervisor -p farhelm \
  --lib --bins --test e2e --test agent_cli --test spawn_cli \
  -E 'not binary(e2e) | test(host_connection::) | test(restart) | test(restored_backup)'
cargo nextest run --locked -p farhelm-helm --lib \
  -E 'test(grouped::) | test(ssh_sign_in::) | test(/^diagnostic::/)'
python3 scripts/check-gui-goldens.py
cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings <3 older lints off>
cargo clippy --locked -p farhelm-proto -p farhelm-helm -p farhelm-supervisor -p farhelm \
  --all-targets -- -D warnings <3 older lints off>
python3 -B scripts/spec-for check
python3 releasing/check-changelog.py format
python3 scripts/check-agents-md.py
python -B scripts/check-test-sleeps.py
rustfmt --edition 2024 --check <changed Rust files>
dprint check <changed Markdown files>
git diff --check
```

**Reused.** Nothing from the executor. Its test selections ran again as part of the wider runs above.

**Skipped.** I didn't connect to a real remote host or a stopped Mac. The tests simulate those failures.
