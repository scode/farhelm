+++
kind = "area"
scope = "? menu, Welcome dialog, announcements queue and signed feed, Send feedback dialog and its HTTPS path, no agent feedback path"
+++

# Feedback, announcements and help

This part covers the **?** (Help) menu at the foot of the host rail, the Welcome dialog it opens, the announcements the
helm queues and shows, and the Send feedback dialog with the path a submission takes to the maintainer. The What's new
in Farhelm dialog and upgrade highlights are in the app-updates part; the bell and its notices are in the notifications
parts.

## Summary

**The Help menu**

- R-QDVED: A ? button below the rail's settings gear opens a menu: Send feedback, Chat on Discord, Documentation,
  Keyboard shortcuts, Release notes, Welcome (additions in detail).
- R-5RMR8: Help's Chat on Discord, Documentation and Release notes open fixed URLs in the system browser; Keyboard
  shortcuts opens its dialog (URLs in detail).
- R-KRCD6: After the helm has shown an announcement, Help lists Announcements directly after Release notes, described
  "Shows previously shown announcements again".
- R-CZ05J: The installed desktop app's ? menu adds Check for updates as the last item.
- R-9F8FY: Help's Welcome item opens the Welcome dialog.
- R-7HEVW: Opening Release notes from Help does not advance the What's new in Farhelm dialog's own release record.

**Welcome**

- R-F9QM7: Welcome opens as a dialog only when the user asks for it from Help.
- R-Y8HCE: Welcome opens a "Welcome to Farhelm" modal mirroring the empty main pane; focus starts on Start a session (or
  Add a remote host); Escape and × return focus as R-DK175 says (? if it held focus; known gap).
- R-B54V2: Welcome's actions: Start a session opens the launcher; Add a remote host and Send feedback open their
  dialogs; Read Get started opens the guide and keeps Welcome open.

**What the helm queues**

- R-E3G2F: The helm keeps a durable queue of announcements and a history of what it has shown.
- R-72AWX: Each announcement has a stable, never-reused id, a title, a plain-text body, and optional display details or
  a labelled link.
- R-G0RMF: Enqueueing an announcement id again does nothing, even after dismissal, and never replaces the text this helm
  first received.
- R-ZFF3B: The announcement queue, dialog and history do not depend on where an announcement came from.
- R-HYST4: The compiled-in release announcement table holds only announcements the maintainer explicitly chose during
  the release procedure, never all of Breaking.
- R-RE0VT: Before serving clients the helm enqueues release announcements newer than its creation version and no newer
  than its running build (edge cases in detail).
- R-PD3JQ: Stable release announcements include their release's notes link; prerelease ones omit it.
- R-GYTPT: The desktop app selects upgrade highlights separately from the announcement queue, using screenshot links
  from the finalized release notes feed.

**The network feed**

- R-5T6FG: While **Check for announcements** is on (R-RASPD), released helms check the signed network announcement feed
  at startup and every 12 hours, including on fresh installs.
- R-SW54T: Feed entries can target inclusive SemVer bounds, macOS, Linux or both, and an expiry; an expired entry is not
  enqueued.
- R-SH5NN: A network-delivered announcement follows the same permanent ID and history rules as release announcements.
- R-RASPD: **Check for announcements** is on by default on macOS and Linux; off stops the helm requesting the
  announcement feed; it is shared by this helm's windows.
- R-CFCNH: Turning network checks off in Settings → Notifications keeps already queued announcements available.

**Showing announcements**

- R-ZQ22V: Once per window start or reset the client checks pending announcements and shown history; an empty queue
  opens nothing.
- R-MVTNR: A failed announcement read is logged silently and retried at a later window start or reset.
- R-9NRGH: The automatic announcement check and recording a dismissed announcement batch fail silently (logged only).
- R-QKS1Y: A ready announcement batch behind another modal waits for that modal to close.
- R-E5TRM: A live announcement delivery raises a bell notice and does not open the dialog by itself.
- R-DKAM9: The Announcements dialog is titled "Announcements" with "Updates and information from Farhelm."; pending
  entries show newest first with title, body and extras.
- R-NVX5W: Announcement text is plain: blank lines separate paragraphs and text is never interpreted as markup.
- R-2TR71: In the Announcements dialog focus moves inside, global chords are inactive, and Got it, × and Escape all
  close it.
- R-ZVVKE: Dismissal records only the entries that dialog showed, moving them to the helm's shared history; a failed
  write still closes and leaves them queued.
- R-V6067: After one successful showing, Help keeps an Announcements item that reopens all shown announcements, newest
  first, writing nothing.
- R-Q3A03: Closing the history view returns focus as R-DK175 says (Help if it held focus; known gap); closing an
  automatic batch restores initial focus and lets the upgrade highlights check proceed on eligible apps.

**Sending feedback**

- R-6M9NX: Send feedback opens a dialog with a required message, an optional contact field, and a plain display of the
  version, desktop-app marker and OS.
- R-F22Q7: The displayed fields are the whole feedback submission; no logs, session content, host names or paths are
  attached.
- R-964CS: No feedback leaves the machine until the user presses Send.
- R-YSHDZ: The helm sends feedback on the UI's behalf; the window never sends it itself.
- R-QYGEJ: Sending feedback is a UI action only; no agent request or `farhelm` CLI command that sends feedback may be
  added.
- R-47EVZ: Feedback goes only to the maintainer, not a public tracker, and needs no account; opening a public issue
  stays possible.
- R-F41JK: Feedback travels over HTTPS to a project-run service that uses the sender IP only for rate limiting and
  stores it as a private issue only the maintainer reads.
- R-BCJ78: An intercepting proxy trusted by the OS can read feedback message and contact; feedback privacy does not
  extend to it (known gap).
- R-MQZ1J: On success the feedback dialog thanks and closes; on any failure it says sending failed and keeps the text;
  nothing is queued or retried.
- R-CASHR: The feedback dialog offers "Rather talk in the open? Chat on Discord", opening the Discord invite while
  keeping the dialog and draft open.

**The remembered contact**

- R-5HNH1: While the contact field is not blank, the feedback dialog shows "Re-use for future feedback", checked by
  default, with hover text.
- R-5X29S: A successful send remembers exactly the sent contact when reuse is checked and clears it otherwise, in a
  separate best-effort preference write; a failed send changes nothing.
- R-21G3S: The remembered contact is a helm shared preference shared by every client; each dialog starts with it and
  reuse checked.
- R-8B8DK: Every successful send writes the contact preference in a separate best-effort write after success; the
  submission itself is unaffected.

## Rules

### R-QDVED: The ? menu

The host rail's foot has a **?** button below the settings gear. Its small menu holds, in order: **Send feedback**,
**Chat on Discord**, **Documentation**, **Keyboard shortcuts**, **Release notes** and **Welcome**. **Announcements** is
inserted directly after **Release notes** once the helm has shown an announcement (R-KRCD6), and the installed desktop
app adds **Check for updates** last (R-CZ05J).

enforced_by:
test:crates/gui/farhelm-gui/src/help_menu/tests.rs::the_items_keep_specs_order_with_the_update_check_and_the_linux_notices_last,
test:crates/gui/farhelm-gui/src/help_menu/tests.rs::the_help_button_sits_below_the_gear_with_its_name_and_help

### R-5RMR8: Help's links

- **Chat on Discord** opens the project's Discord invite, `https://discord.gg/G3bukxTjXR`, the same way as
  Documentation.
- **Documentation** opens the docs site, `https://farhelm.io/docs/`, in the system browser.
- **Keyboard shortcuts** opens the dialog described in the desktop-chrome-and-ui part.
- **Release notes** opens the general release notes page, `https://farhelm.io/docs/release-notes/`, the same way,
  whether or not an update is waiting.

enforced_by: test:crates/gui/farhelm-gui/src/help_menu/tests.rs::the_link_items_open_their_pages_and_close_the_menu

### R-KRCD6: The Announcements item appears

It reopens the shown-announcement history (R-V6067).

enforced_by:
test:crates/gui/farhelm-gui/src/help_menu/tests.rs::announcements_appear_after_a_showing_and_open_the_history

### R-CZ05J: Check for updates

The update check itself is in the app-updates part.

enforced_by:
test:crates/gui/farhelm-gui/src/help_menu/tests.rs::check_for_updates_is_offered_only_with_an_updater_and_asks_it_to_check

### R-9F8FY: Welcome from Help

enforced_by: test:crates/gui/farhelm-gui/src/help_menu/tests.rs::welcome_closes_to_help_without_writing

### R-7HEVW: Release notes leaves What's new alone

The **What's new in Farhelm** startup dialog has its own release record.

enforced_by: review

### R-F9QM7: Welcome never opens by itself

enforced_by: test:crates/gui/farhelm-gui/src/welcome/tests.rs::an_unseen_helm_opens_no_automatic_welcome

### R-Y8HCE: The Welcome dialog

**Welcome** opens **Welcome to Farhelm**, a modal in the session launcher's style with the same introduction, marks and
actions as the empty main pane. Focus starts inside the dialog, on **Start a session** when that action is available and
on **Add a remote host** otherwise. Global chords stay inactive while it is open. Escape and × close it and return focus
to where it was before Help opened (R-DK175): to the **?** button only if it held focus then. R-DK175's known gap
applies.

enforced_by: test:crates/gui/farhelm-gui/src/help_menu/tests.rs::welcome_closes_to_help_without_writing,
test:crates/gui/farhelm-gui/src/help_menu/tests.rs::welcome_dialog_focuses_add_host_while_start_is_unavailable, review

### R-B54V2: Welcome's actions

**Start a session** closes Welcome and opens the session launcher. **Add a remote host** and **Send feedback** close
Welcome and open their dialogs, which return focus as R-DK175 says when closed, to the **?** button only if it held
focus before Help opened (R-DK175's known gap applies). **Read Get started** opens the first-session guide in the
browser and leaves Welcome open.

enforced_by: test:crates/gui/farhelm-gui/src/help_menu/tests.rs::welcome_dialog_start_hands_off_to_the_session_launcher,
test:crates/gui/farhelm-gui/src/help_menu/tests.rs::welcome_dialog_and_pane_can_coexist_and_the_links_return_to_help

### R-E3G2F: A durable queue and history

enforced_by:
test:crates/farhelm-helm/src/announcements.rs::announcement_queue_is_durable_and_duplicate_ids_are_immutable

### R-72AWX: What an announcement holds

enforced_by: test:crates/farhelm-helm/src/release_announcements.rs::release_announcement_table_rejects_invalid_content,
review

### R-G0RMF: Enqueueing is idempotent

enforced_by:
test:crates/farhelm-helm/src/announcements.rs::announcement_queue_is_durable_and_duplicate_ids_are_immutable,
test:crates/farhelm-helm/src/release_announcements.rs::release_producer_keeps_original_content_and_shown_state_on_restart

### R-ZFF3B: The source does not matter

The sources are the compiled-in release table and the network feed.

enforced_by: review

### R-HYST4: The release table is curated

Announcements are chosen explicitly by the maintainer during the release procedure, never taken wholesale from the
changelog's Breaking section.

enforced_by: review

### R-RE0VT: Which release announcements a helm enqueues

Before the helm serves clients, the release-table producer enqueues entries newer than the version that first created
this helm and no newer than its running build, comparing in full SemVer precedence including RC and dev versions and
ignoring build metadata. So skipping releases includes their announcements, intermediate release candidates included. A
fresh installation receives nothing from its own version or earlier. An older helm without a recorded creation version,
or one created by a build from main, counts as older than every entry. A running build from main (`0.0.0-unreleased`)
enqueues none.

enforced_by:
test:crates/farhelm-helm/src/release_announcements.rs::release_producer_uses_full_precedence_and_orders_skipped_releases,
test:crates/farhelm-helm/src/release_announcements.rs::release_producer_respects_fresh_legacy_and_unreleased_baselines,
test:crates/farhelm-helm/src/store.rs::announcement_creation_build_is_recorded_only_on_fresh_creation

### R-PD3JQ: The release notes link

Why: curated notes need not exist yet for a prerelease.

enforced_by:
test:crates/farhelm-helm/src/release_announcements.rs::release_producer_uses_full_precedence_and_orders_skipped_releases

### R-GYTPT: Upgrade highlights are separate

enforced_by: test:crates/gui/farhelm-gui/src/whats_new/tests.rs::announcements_precede_upgrade_highlights, review

### R-5T6FG: The feed's schedule

Development builds do not check the feed. While the switch is on, the checks run at startup and every 12 hours while the
helm runs.

enforced_by: review

### R-SW54T: Targeting and expiry

enforced_by:
test:crates/farhelm-helm/src/network_announcements.rs::an_active_feed_filters_locally_and_retains_text_from_unsafe_links

### R-SH5NN: Feed entries follow the same rules

R-72AWX and R-G0RMF apply to a fresh delivery from the feed as to release announcements.

enforced_by:
test:crates/farhelm-helm/src/network_announcements.rs::delivery_is_idempotent_and_only_the_last_dismissal_resolves_the_bell

### R-RASPD: The Check for announcements switch

The switch is searchable in Settings.

enforced_by:
test:crates/farhelm-helm/src/network_announcements.rs::opt_out_prevents_fetching_and_refuses_an_inflight_result,
test:crates/gui/farhelm-gui/src/settings/search/tests.rs::announcement_search_reaches_the_shared_opt_out, review

### R-CFCNH: Turning checks off keeps the queue

Turning network checks off stops future checks only.

enforced_by:
test:crates/farhelm-helm/src/network_announcements.rs::opt_out_prevents_fetching_and_refuses_an_inflight_result, review

### R-ZQ22V: When the client looks

enforced_by:
test:crates/gui/farhelm-gui/src/announcements/tests.rs::the_pending_batch_opens_at_window_start_newest_first,
test:crates/gui/farhelm-gui/src/announcements/tests.rs::an_empty_queue_or_a_later_push_opens_nothing

### R-MVTNR: A failed read waits for the next look

enforced_by: review

### R-9NRGH: Announcement failures stay quiet

Why: a failed read or save only postpones those announcements to a later window start or reset.

enforced_by: test:crates/gui/farhelm-gui/src/announcements/tests.rs::a_failed_record_still_closes_the_batch, review

### R-QKS1Y: A batch waits behind another modal

enforced_by: review

### R-E5TRM: Live deliveries go to the bell

enforced_by: test:crates/gui/farhelm-gui/src/announcements/tests.rs::an_empty_queue_or_a_later_push_opens_nothing,
test:crates/gui/farhelm-gui/src/rail_notices/tests.rs::network_announcements_open_from_the_bell_and_record_only_the_displayed_batch

### R-DKAM9: The Announcements dialog

The dialog is titled **Announcements**, with **Updates and information from Farhelm.** underneath. Each pending entry
shows its title, body and supplied extras (display details, labelled link).

enforced_by:
test:crates/gui/farhelm-gui/src/announcements/tests.rs::the_pending_batch_opens_at_window_start_newest_first, review

### R-NVX5W: Plain text only

enforced_by: test:crates/gui/farhelm-gui/src/announcements/tests.rs::bodies_split_into_paragraphs_at_blank_lines,
test:crates/gui/farhelm-gui/src/announcements/tests.rs::text_is_never_markup_and_the_link_opens_in_the_browser

### R-2TR71: Focus and closing

enforced_by: test:crates/gui/farhelm-gui/src/announcements/tests.rs::escape_and_the_header_close_close_the_history,
test:crates/gui/farhelm-gui/src/announcements/tests.rs::enter_on_the_dialog_itself_presses_got_it, review

### R-ZVVKE: Dismissal records what was shown

Dismissing the dialog moves only the entries that dialog showed into the helm's shared history, with a shown time. A
failed write still closes the dialog and leaves those entries queued for a later window start or reset. The helm keeps
this state, not the client.

enforced_by:
test:crates/gui/farhelm-gui/src/announcements/tests.rs::each_dismissal_records_exactly_the_shown_entries_once,
test:crates/gui/farhelm-gui/src/announcements/tests.rs::a_failed_record_still_closes_the_batch,
test:crates/farhelm-helm/src/announcements.rs::announcement_dismissal_failure_keeps_the_whole_batch_pending

### R-V6067: The shown history

Beyond R-KRCD6 (where the item appears): after at least one successful showing, **Announcements** stays in the **?**
menu. It opens the same dialog listing all shown announcements, newest shown first, and reopening writes nothing.

enforced_by:
test:crates/gui/farhelm-gui/src/announcements/tests.rs::the_history_shows_shown_announcements_newest_first_and_writes_nothing,
test:crates/gui/farhelm-gui/src/announcements/tests.rs::with_nothing_shown_the_history_opens_nothing

### R-Q3A03: Where closing returns focus

Closing the history view returns focus to where it was before Help opened (R-DK175): to the **?** button only if it held
focus then, and R-DK175's known gap applies. Closing an automatically shown batch restores ordinary initial focus and
lets the upgrade highlights check (the app-updates part) proceed on eligible apps.

enforced_by: test:crates/gui/farhelm-gui/src/announcements/tests.rs::escape_and_the_header_close_close_the_history,
test:crates/gui/farhelm-gui/src/whats_new/tests.rs::announcements_precede_upgrade_highlights, review

### R-6M9NX: The Send feedback dialog

Send feedback is a lightweight, private way to tell the maintainer something. The dialog has a required message, an
optional field for how to reach the user, and a plain display of everything else that will be sent: the Farhelm version,
that this is the desktop app, and the operating system the user is on.

enforced_by: test:crates/gui/farhelm-gui/src/feedback/tests.rs::send_sends_exactly_what_is_shown_then_thanks_and_closes,
test:crates/gui/farhelm-gui/src/feedback/tests.rs::the_attached_os_names_the_platform

### R-F22Q7: Nothing else is attached

enforced_by: test:crates/gui/farhelm-gui/src/feedback/tests.rs::send_sends_exactly_what_is_shown_then_thanks_and_closes,
test:crates/farhelm-proto/src/feedback.rs::refuses_unknown_fields,
test:crates/farhelm-helm/src/feedback.rs::forwards_the_submission_unchanged_and_answers_204

### R-964CS: Nothing leaves before Send

enforced_by:
test:crates/gui/farhelm-gui/src/feedback/tests.rs::it_opens_on_the_remembered_contact_and_sends_nothing_before_send

### R-YSHDZ: The helm sends

enforced_by: test:crates/farhelm-helm/src/feedback.rs::forwards_the_submission_unchanged_and_answers_204, review

### R-QYGEJ: No agent path to feedback

Farhelm offers agents no way to send feedback. This is about what Farhelm offers, not containment: anything that runs
commands as the user can reach a public URL.

Why: feedback sent that way would leave the user's machine without the user pressing Send.

enforced_by: review

### R-47EVZ: Private, to the maintainer

enforced_by: review

### R-F41JK: The path a submission takes

The submission travels over HTTPS to a service the project runs (on Vercel). That service sees the helm machine's IP
address, uses it only to rate-limit sends and never puts it into the feedback, and stores the submission as an issue in
a private GitHub repository that only the maintainer can read.

enforced_by: test:crates/farhelm-helm/src/feedback.rs::production_sends_to_the_project_endpoint,
test:crates/farhelm-helm/src/feedback.rs::a_redirect_is_not_followed, review

### R-BCJ78: Intercepting proxies

Known gap: an intercepting proxy whose certificate the operating system trusts can read the feedback message and contact
information.

enforced_by: review

### R-MQZ1J: Success and failure

On success the dialog thanks the user and closes. On any failure (offline, the feedback service unreachable or refusing)
it says sending failed, in plain words, and keeps the typed text so the user can retry or copy it. Nothing is queued or
retried later.

enforced_by: test:crates/gui/farhelm-gui/src/feedback/tests.rs::send_sends_exactly_what_is_shown_then_thanks_and_closes,
test:crates/gui/farhelm-gui/src/feedback/tests.rs::a_failed_send_says_so_and_keeps_the_text_for_a_retry,
test:crates/gui/farhelm-gui/src/feedback/tests.rs::a_refusal_is_shown_in_plain_words,
test:crates/farhelm-helm/src/feedback.rs::an_unreachable_endpoint_is_a_502

### R-CASHR: Chat on Discord from the dialog

The offer sits under the header summary. Its **Chat on Discord** link opens the same invite through the same browser
opener as the Help menu item.

enforced_by: test:crates/gui/farhelm-gui/src/feedback/tests.rs::chat_on_discord_opens_the_invite_and_keeps_the_draft

### R-5HNH1: The Re-use checkbox

enforced_by: review

### R-5X29S: What a send remembers

A successful send remembers exactly the contact sent when **Re-use for future feedback** is checked. When it is
unchecked, or when the user emptied a prefilled contact field, a successful send clears the remembered contact. A failed
send changes nothing. The remembering is a preference write of its own that nothing retries (R-8B8DK), and each new
dialog starts from the contact in the preferences the helm pushes, so a contact remembered once seeds every later
dialog.

enforced_by:
test:crates/gui/farhelm-gui/src/feedback/tests.rs::a_successful_send_remembers_only_an_opted_in_nonblank_contact,
test:crates/gui/farhelm-gui/src/feedback/tests.rs::a_successful_send_clears_or_rewrites_the_remembered_contact,
test:crates/gui/farhelm-gui/src/feedback/tests.rs::a_failed_send_and_cancel_leave_an_edited_contact_unremembered,
test:crates/gui/farhelm-gui/src/feedback/tests.rs::a_pushed_contact_seeds_the_next_dialog_but_never_the_open_one

### R-21G3S: The contact is shared

enforced_by:
test:crates/gui/farhelm-gui/src/feedback/tests.rs::it_opens_on_the_remembered_contact_and_sends_nothing_before_send,
test:crates/farhelm-helm/src/preferences.rs::feedback_contact_is_bounded_private_and_clearable

### R-8B8DK: Remembering is a separate write

A successful send writes the preference even when it looks unchanged locally.

enforced_by:
test:crates/gui/farhelm-gui/src/feedback/tests.rs::a_successful_send_clears_or_rewrites_the_remembered_contact, review
