# Launching says what really happened

A launch uses the model and template you chose last, and Farhelm says so when it cannot. When a launch fails, is dropped
or loses its answer, the session launcher says what happened and gives advice that works.

## Goal

- **Typed model.** Typing a model and then pressing Launch, or leaving the field any other way, uses that model. If it
  cannot be used, the text stays, also when you go back to the field, the reason shows under it, and Launch is refused
  until it is settled. This holds in New, Clone, Replace with and Restart with. Escape still discards the text.
- **Template waiting for the model list.** While a picked template is still waiting, Launch and Save as template are
  refused with a reason and the template is kept. Once it has applied, both work again.
- **Your later edit wins.** Editing the form while a template waits drops that template, and the launcher says so before
  anything launches. The edit is never overwritten. A model typed before the template was picked does not drop it.
- **Launch sends what was on screen.** In every launcher mode, a Launch press made before the screen shows a template
  that has just applied does nothing. The next press, with the template on screen, launches.
- **Replace with, new session started.** If the new session started but the old one could not be removed or checked, the
  launcher shows that message without "Not launched.", and the notice says that the new session started.
- **Lost answer.** If the link to the host drops after a launch was sent, New, Clone and Replace with say that the
  session may still start, not "Not launched."
- **Failed checkout folder.** If Farhelm could not prepare the folder for a new checkout, Launch no longer says to wait.
  It says that the folder is not ready and what to do.
- **Dropped checkout launch.** A launch that was waiting for its checkout folder and is dropped, because the folder
  could not be prepared or had to be looked up again, always says why where launch refusals appear. If your own edit
  dropped it, the launcher says that instead.
- **Second press.** Pressing Launch again while an answered launch waits for its checkout folder shows no contradicting
  message. The launch starts once, and its session opens if nothing was pressed after that second press. A model typed
  meanwhile is never left out.
- **Guarded answer.** "Start guarded session instead" launches only in the checkout folder shown with the question. If
  the folder is another one by then, nothing launches and the launcher says that the checkout folder changed. If the
  host was suspended meanwhile, nothing is woken or launched, and the launcher says so.
- **Restart with.** A successful Restart with removes the "interrupted" card as soon as Restart does.
- **Quick launch after Dismiss.** When a New form waiting for you holds back a quick launch, the shortcut brings that
  form back with its draft and error, also after its notice was dismissed. So do Cmd+J, the template sequence keys and
  template picks in the quick switcher. No template is applied.

## Outcomes

- `typed-model-dropped-by-launch-press.md` (fix spec+code): apply the typed model when the field loses focus, as the
  folder field does. The alternative given is to keep the text and refuse the launch in every mode until it is applied
  or cleared. PR 1.
- `waiting-template-dropped-by-launch.md` (fix spec+code): refuse Launch and Save as template, with a reason, while a
  template is waiting. The alternative given is to hold the launch and send it once the template applied. PR 2.
- `waiting-template-overwrites-later-choices.md` (fix spec+code): drop a waiting template when the user edits the form
  after picking it, with a short note saying so. The alternative given is to hold the form's fields. PR 3.
- `launch-sends-template-applied-after-frame.md` (fix code): count applied template batches in every launcher mode and
  ignore a Launch press whose frame had not shown the current count. PR 4.
- `replace-with-says-not-launched-after-create.md` (fix spec+code): have the helm mark a reply after which the new
  session exists; have the launcher show the helm's words without the lead, with a notice saying that the new session
  started but the old one remains. Settle the next finding in the same change. PR 5.
- `launch-lost-host-answer-says-not-launched.md` (fix spec+code): answer a launch whose reply was lost after sending the
  way the helm's timeout is answered (the same status, or a new marker), so that the launcher uses its existing "may
  still start" words and notice. PR 5.
- `failed-checkout-preview-says-wait.md` (fix code): give the failed state its own refusal that says to choose the
  repository again, or add a Retry that uses the existing retry counter. PR 6.
- `dropped-checkout-launch-gives-no-reason.md` (fix code): return a short refusal sentence for a failed or overtaken
  preview in every case, and show it where launch refusals appear. PR 7.
- `second-launch-press-contradicts-answered-launch.md` (fix code): ignore a second press while a launch is waiting for
  its preview and show Launch as busy, or let the newer press take over the waiting launch. PR 8.
- `guarded-answer-launches-in-unseen-checkout-folder.md` (fix code): carry the folder shown with the question into the
  wait. If the new preview names another folder, do not launch, and show the existing message that the checkout folder
  changed. Size gate: if the diff goes over about 100 lines (code, tests and docs, not counting `TRIAGE_OUTCOMES.md`,
  the queue removal or the changelog fragment), execution blocks and brings the item back to the maintainer. PR 9.
- `restart-with-keeps-recovery-card.md` (fix code): call the same dismissal from the launcher when a Restart with
  succeeds, with a test. PR 10.
- `dismissed-launch-notice-blocks-quick-launch.md` (fix spec+code): after `menus-act-on-what-you-chose` lands, make a
  quick launch pressed after Dismiss bring back the waiting form, or say why nothing happened. The alternative given is
  to let Dismiss drop the form. PR 11.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

### By the maintainer (2026-12-24)

- What you typed or chose last always wins. Launch waits for, or includes, what you see being filled in, and focus and
  typed text stay where they are. (Findings of PRs 1, 2 and 3.)
- Whatever was dropped or refused is reported where you acted, or in the notifications if you have moved on. The only
  reason to leave a case unfixed would be rarity and consequence against extreme complexity. (PR 11 and the dropped
  checkout launch in PR 7.)
- Every untrue message gets the smallest correction that makes it true. Most change only words; a few need Farhelm to
  find out what really happened first. (PRs 5, 6 and 8.)
- A message is tied to what it is about and goes away with it. (PR 10.)
- On ignoring stray input: go with the council's opinion, which includes the finding of PR 4.
- The guarded answer's folder was recorded without asking, because R-JKVMN and R-3AJV4 already settle it. (PR 9.)

### By the planner

- **A typed model is applied, not only refused.** It is the first form in the criteria and matches the folder field. The
  refusal remains only for text that cannot be applied. Leaving the field resolves the text as Enter does, so there is
  one meaning for typed text. The press itself applies nothing: Replace with and Restart with may only send what their
  frame showed. Consequence: an unfinished filter left in the field becomes a custom model id, as Enter already makes
  it. The field shows it before the next press.
- **Moving a highlight without typing chooses nothing on leaving.** The outcome is about typed text, and arrowing
  through the list and pressing Tab is browsing. With text typed and a model row highlighted, leaving picks that row, so
  a half-typed filter never becomes an id (R-95K17). A highlighted "Show models from all agents" row counts as no
  highlight.
- **Switching to another app does not apply the text.** `app-switch-wipes-typed-model.md` decides that case, in another
  plan. This plan leaves it as it is.
- **Waiting templates refuse Launch rather than hold it.** It is the first form in the criteria, needs no second waiting
  state, and the wait is normally very short.
- **Kept model text counts only where a model field is shown.** Choosing Grok or a shell drops it, and the Command tab
  ignores it. Otherwise Launch would be refused with nothing to correct.
- **Text that could not be applied is tried again by itself.** This happens when a harness is chosen or the model list
  arrives. The user has already left the field, so the text is a choice. Without it, the first Launch press after fixing
  the cause would be refused.
- **A press whose own edit drops a template launches nothing.** Enter on a choice button or on a recent setup both edits
  and launches. Launching would hide the message that the template was dropped.
- **An edit drops every waiting template.** Later templates build on earlier ones, so keeping some would apply a
  combination nobody asked for.
- **The two waiting-template findings are separate PRs.** They share the queue, but each stands alone and is 90 to 100
  lines.
- **A lost answer gets the timeout's status (504), not a new marker.** The launcher already does the right thing for it.
  The one new marker is for a replacement that exists.
- **A replacement marked as created covers both the failed removal and the failed copy of group, pin and mute.** In both
  the new session exists.
- **The notice says that the old session "may still be there".** When the answer to its removal was lost, "remains"
  would be another untrue message. The launcher shows the exact outcome.
- **A failed checkout folder gets words, not a Retry button.** It is the smaller of the two forms allowed.
- **A second Launch press takes over the waiting launch.** Ignoring it would still count as moving on, so the session
  would start and not open. R-C6E1B counts from the last answer, which is this press.
- **Cancelling a waiting checkout launch by editing the form says so on a plain line.** The maintainer's answer covers
  whatever was dropped. It is not a refusal, so it gets no alert. Closing the form withdraws the launch and says
  nothing.
- **A held-back quick launch brings the form back whether or not its notice still shows.** One behavior is simpler than
  two, and it is what New does.
- **A brought-back form does not get the template applied.** The user has not seen the form's error yet, and a template
  would overwrite the draft it is about.

## Implementation outline

Paths are under `crates/gui/farhelm-gui/src/` unless they start with `crates/`.

### PR 1: typed model

Extend `launcher/view/model_field.rs` and `refusal` in `launcher/view.rs`. `press_at` does not change.

- Split the resolving part of `model_enter` into one helper that turns the typed text and the highlighted row into a
  choice or an error through `model_enter_target`, `pick_model` and `choose_custom_model`. Enter keeps its behavior.
- `model_blurred` calls the helper when text was typed and `window.is_window_active()`. On success the list closes and
  the field shows the chosen model. On an error the list closes and the text stays.
- Text that stays always has an error in `ModelField::error`, so `model_pending` keeps its test. A family word typed
  before the model list is read gets one too: "Models are still loading." It is drawn as ordinary text, not in the
  warning color (R-QXVGM), and still counts as pending. If the list cannot be read, the field says so as an error.
- `model_focused` keeps text that could not be applied, with its reason, and opens the list filtered by it. It empties
  the field only when nothing is kept. Today it clears both on every focus, so going back to correct the text would lose
  it and Launch would use the old model.
- Kept text counts only while the Agent tab shows the model field. Choosing an agent type without a model choice
  (`offers_model`), or Reset choices, drops it with its error. On the Command tab it does not refuse Launch.
- Retry the kept text once when what blocked it goes: a harness is chosen, or the model list answers. The retry waits
  while the field has focus, so that it never changes what the user is typing (R-RBT5F); leaving the field resolves the
  text anyway. Do not retry after a highlighted row left the list (R-0S9JG, R-WHFSN). That text stays refused until the
  user types, moves the highlight or presses Enter in the field.
- `refusal` checks `model_pending` in every mode, with "Choose a model before launching" outside Restart with, or "Wait
  for the model list to load before launching" while the text only waits for the list. A press that arrives while the
  field still holds unapplied text is therefore refused, never sent with the old model.
- Any later choice that sets the model (search, recent setup, Clone prefill, template) drops the kept text and its
  error.
- `apply_batch` resolves typed text through the helper before it applies or queues a template, so that text typed before
  a pick counts as the earlier choice. This holds even if the field keeps focus and the template is then refused
  (R-Y78T9 changes to say so). The early return for a YOLO answer in flight or an open Save as template stays ahead of
  it (R-MC5FK, R-B589R).
- `model_row` resets the text when the layer manager closed the list. Keep that for Escape (the field still has focus),
  and leave the text for the blur when focus has gone.
- The hook-setup offer and the escalation check run as after Enter, because the same methods apply the model.
- Not built: applying on an app switch, telling filters from ids, or applying text inside the press itself. In Replace
  with and Restart with, a press may only send what its frame showed (R-2PHC8, R-MSEN9), so a model applied by that
  press could not be launched by it.
- Tests in `launcher/view_tests.rs`: type an id, click Launch, and the create carries it; the same with Tab and then
  Launch; the same for Clone and Replace with; an id with no harness keeps the text and refuses, and in New and Replace
  with the first press after choosing a harness launches with it; a family word is applied when the list answers; typed
  filter plus highlighted row sends the row's model; a filter whose highlighted row left the list is never sent, also on
  a second click; a highlight without typing changes nothing; Escape discards; a model picked by search after an error
  is the one sent; an inactive window applies nothing; an id refused for want of a harness survives leaving, returning
  and leaving again, and Launch is still refused; the model list arriving while the field has focus changes no text;
  with an unapplied id, choosing Grok, a shell or the Command tab launches. `leaving_the_model_field_closes_its_list`
  pins the old behavior and changes; if it is renamed, R-JE7NV's `enforced_by` follows. In
  `launcher/restart_with_tests.rs`, leaving the field with a valid model restarts with it. In
  `templates/dispatch_tests.rs`, a refused template press with an id typed in the focused model field applies the id,
  shows the refusal and leaves focus in the field.
- Uncertain: whether every press outside the field moves focus, and a frame is drawn, before the button's handler runs.
  When not, the press is refused and the next one launches. Check that such a press is not read as Escape.
- Rules honored: R-YPHS5, R-95K17, R-0S9JG, R-WHFSN, R-JE7NV, R-CE2QH, R-58YZZ, R-98DHP, R-PZTP9, R-HX6HR, R-XCQ5R,
  R-TBNWK, R-2PHC8, R-MSEN9, R-RBT5F, R-QXVGM, R-DGSFQ, R-8TXJ4, R-MC5FK, R-ESBSE.

### PR 2: Launch and Save as template wait for the template

Extend `refusal` and `open_save_panel` (`launcher/view.rs`, `launcher/view/save.rs`).

- `refusal` returns "Wait for the model list to load before launching" while `waiting_batches` is not empty, after the
  check for the open save panel. Restart with says "before restarting". A refused shortcut can wait in the same queue,
  so the words name the list and not a template.
- `open_save_panel` sets `save_refusal` to "Wait for the model list to load before saving a template" and returns,
  instead of clearing the queue.
- `continue_launch` (`launcher/view/hook_question.rs`) returns silently when the launcher refuses. Set `pressed` there,
  so that "Launch without" shows the reason beside Launch.
- Remove the clearing of `waiting_batches` in `submit`, `begin_host_wake` and `open_save_panel`, which can no longer
  meet a non-empty queue. Check each path first.
- `read_catalog` applies the queue whether the read succeeded or failed, so the refusal always ends.
- A launch with no template waiting must still go out while the model list is being read
  (`a_clone_launches_while_the_catalog_read_is_out`).
- Not built: a launch that is held and sent later.
- Tests in `templates/dispatch_tests.rs`: `launch_drops_the_batches_waiting_for_the_catalog` becomes "refused with a
  reason, sends nothing, and the template applies when the read answers"; the same for
  `a_press_waiting_for_the_catalog_is_dropped_when_save_as_template_opens`; a failed read also ends the refusal; a model
  typed before the pick does not lose the template; "Launch without" shows the reason; a waiting template that is
  refused when the list arrives shows its refusal and leaves Launch available. In `templates/rows_tests.rs`, Launch
  right after a switcher pick keeps the pick.
- Rules honored: R-0GZCQ, R-P2NN2, R-Y78T9, R-THAAP, R-MRGZF, R-DRAAD, R-ZZS4P, R-94924.

### PR 3: an edit drops a waiting template

Extend `changed` in `launcher/view.rs`, where every edit ends, and the `Note` enum.

- If `waiting_batches` is not empty, `changed` clears it and sets a new `Note` variant: "Template not applied, because
  you changed the setup." `changed` keeps this one variant, because the next typed character would otherwise clear it.
  `command_notices` in `launcher/view/search.rs` draws it on the line it already uses for `Note::Refusal`.
- `submit` and `apply_now` already replace `note`. `apply_batch` clears this variant when another template is queued.
- Typing in the model field does not reach `changed`. Give `model_typed` the same drop, so that later model text is
  never overwritten by an earlier template.
- A press may not launch before the user could read the line. The variant records that its frame has been shown
  (`prompt::when_shown`, or an `ActionFrame` as in PR 4), and `press_at` returns until then. Drawn is not enough: a
  second quick Enter can make GPUI draw the frame just to dispatch that key (R-TS3VJ). This covers Enter on a choice
  button (`press_after_choice`) and Enter on a recent setup (`take_start_row`), where one key both edits and launches.
  The next press launches.
- `read_catalog` takes the whole queue before applying it, so several queued templates still apply in order. Take the
  queue first, then retry PR 1's kept model text, which is always older, and then apply the queue.
- Check the callers of `changed` for any that is not a user's edit. Such a caller must not drop the queue.
- Not built: holding the form's fields. That one mechanism would settle PR 2's finding too, but it would block typing
  against the decision that typed text and focus stay where they are.
- Tests in `templates/dispatch_tests.rs`: pick a template, type a name, answer the read, and the name stays, the
  template is not applied and the line shows; it survives a second character; the next template pick clears it; two
  queued templates with no edit both apply; typing in the model field drops the template; Enter on a permission button
  and Enter on a recent setup each apply the choice, show the line and send nothing; a second Enter before the line's
  frame is shown sends nothing (`test_support::show_next_frame`), and the next press after it launches.
- Rules honored: R-Y78T9, R-DSP39, R-01R5P, R-XENXN, R-QR5S8, R-REJTJ, R-TS3VJ, R-G9KB0, R-765KA.

### PR 4: Launch only from a frame that shows the template

Extend `apply_now`, the footer's Launch handler and `press_current` in `launcher/view.rs`.

- Raise `template_revision` in every mode, and withdraw the hook-setup answer (`state.show_launch`) in every mode.
- Capture the revision for New and Clone in an `ActionFrame`, as `default_folder_frame` does. The click handler and
  `press_current` ignore a press whose shown revision is not the current one. A launcher with no applied batch accepts
  presses as today.
- `take_start_row` in `launcher/view/search/start.rs` calls `press_at` directly. It makes the same check before it fills
  the form, because a recent setup keeps the draft's initial prompt, which a template may just have set.
- Replace with and Restart with keep their check in `shown_consent`, which can still explain a live refusal.
- Out-of-sight quick launches do not go through these handlers and must not be affected.
- Not built: giving New and Clone the `SourceAction.available` rule, or a guard for edits other than templates.
- Tests in `templates/dispatch_tests.rs`: in New and in Clone, apply a template and click Launch before the redraw
  (`test_support::click_before_redraw`), and nothing is sent; after a redraw it is. The same with Enter, with Enter on a
  recent setup, and for the hook-setup answer.
- Rules honored: R-DT3YT, R-G9KB0, R-5NHH8, R-XRNS6, R-WRWWN. The last three accept early input but do not require it.

### PR 5: launch outcomes

Two helm changes and one launcher change, in one PR because the outcomes require it.

- **Lost answer.** In `do_create_session_with_environment` (`crates/farhelm-helm/src/sessions.rs`), attach a typed
  context to the failure of `create_session_with_extras` when its cause is a `SupervisorTransportError` other than
  `NotSent`, the test `finish_replacement` already uses. This one dispatch serves New, Clone, checkouts and Replace. Do
  not map transport errors in `error_kind` in general: other requests read only, or mean something else (R-R73TB).
- The context's own text is neutral: "the host gave no usable answer to the launch". `http_error` answers it with 504
  and adds that the session may still start and to check the session list before launching again. Record the reason
  there (R-R73TB, citing R-JEEEJ and R-9972H). A launch into a new environment reports its failure as "Not launched.
  ..." and then removes the environment (`finish_session_launch` in
  `crates/farhelm-helm/src/provisioning/tensorlake_add.rs`), so "may still start" would contradict it there.
- Update the comments this makes untrue. Each states the local consequence and cites the rule: `error_kind`, which says
  that the REST caller always gets `Internal` (R-9972H); `HelmMarker::CreateUnaccepted`, whose absence no longer means
  only that the create may still happen (R-WBB7X); in `launcher/launch.rs`, the module paragraph on the host's timeout
  and the doc of `complete`, which gains a second meaning; and `Notice::LaunchMayStillStart`, which speaks of a timeout
  only.
- Plain Replace goes through the same route and gets the same status and words. Agents' requests keep their own
  classification (`transport_outcome` in `crates/farhelm-helm/src/agent_requests.rs`), because the transport error stays
  in the chain. Their message gains the neutral text only.
- **Replacement exists.** Add a `HelmMarker` (`crates/farhelm-proto/src/ui_channel.rs`, header constants in
  `crates/farhelm-proto/src/http.rs`). One typed error whose display is the message replaces the two texts
  `finish_replacement` builds after the create: the context for a failed copy of the viewer state, and the error for a
  failed delete. `http_error` sets the header from that type only, never from a supervisor's words. Status and text
  stay. The 20-second bound covers the create and the removal together, so a slow removal can still end in a plain 504
  without the marker. That stays, since the launcher's words for it are true.
- **Launcher.** In `settle` (`launcher/launch.rs`), a refusal with the new marker comes back as `complete`, so no lead
  is drawn, and posts a new `Notice`: "The new session started, but the old one may still be there. Open the session
  launcher to see the details." `complete` alone cannot choose the notice, since a failed environment launch sets it
  too. Update the exhaustive matches in `notices.rs` and `main_view.rs`, and `withdraw_notices`.
- Reword `Notice::LaunchMayStillStart` and `EARLIER_SETUP_TIMED_OUT`, which say "timed out", so that they are true for
  both causes, for example "The host didn't confirm that the session started, so it may still come up."
- Not built: opening the new session from the notice, blocking another launch of the same draft, or a change to Restart
  with's lost answer, which the finding does not name.
- Manifests: add `crates/farhelm-helm` and `crates/farhelm-helm/src/sessions` to `participants` in
  `crates/SHARED/agent-relay.md`, and R-Q8HQG to `implements_rules` in `crates/farhelm-helm/CONTRACT.md` and in
  `layers/CONTRACT.md`, which owns the notices' words.
- Tests: in `crates/farhelm-helm/src/sessions_tests.rs`, a create that gets no usable answer after sending answers 504
  without the "unaccepted" marker, for a plain folder, a checkout and Replace; `NotSent` and a lost read of the source
  do not; both failures after a replacement carry the marker with their text unchanged, and a refused create does not; a
  Replace whose removal outlasts the 20-second bound answers a plain 504 without the marker. An environment launch's
  lost answer still reads "Not launched." without "may still start". An agent's lost create keeps its kind and remedy.
  In `launcher/launch_tests.rs` and `launcher/replace_with_tests.rs`, the words, the missing lead and the notice. The
  marker list test in `crates/farhelm-helm/src/ui_channel_tests.rs`.
- Rules honored: R-5ET5A, R-FZD2N, R-FG7RX, R-WPQ75, R-QH0VN, R-VQ08N, R-DEQC2, R-4NHYT, R-74FT7, R-0NTQR, R-R73TB,
  R-VZZNA, R-MBTTZ, R-V6QWK, R-YFS7C, R-K9Q1A, R-5MTN3, R-M97AP, R-86HKJ, R-JT4JY.

### PR 6: Launch explains a failed checkout folder

- `checkout_refusal` in `launcher/request.rs` gives `Preview::Failed` its own sentence: "The checkout folder isn't
  ready. See the error by Folder, then change the name or choose the repository again." `Preview::Waiting` keeps
  `WAIT_FOR_PREVIEW`, which `submit_or_wait_for_preview` compares.
- `checkout_summary` in `launcher/view/checkout.rs` says "(folder unavailable)" for a failed preview.
- Choosing the same repository again already asks for a new preview, because `choose_repository` counts each choice.
- Not built: a Retry button.
- Tests in `launcher/checkout_tests.rs`: `a_checkout_launches_only_with_a_repository_and_a_current_preview` gains the
  failed sentence; choosing the repository again sends a preview.
- Rules honored: R-0GZCQ, R-2FHV4, R-KBF6F, R-9T3AG.

### PR 7: a dropped checkout launch says why

- `settle_waiting_launch` in `launcher/view/checkout.rs` sets a reason through `wake_refused` in every dropped case. A
  failed preview gives the host's words, as after a wake today.
- An overtaken one gives "Farhelm had to look up the checkout folder again because the host connection, name or checkout
  settings changed. Check the folder and launch again." It must not say that the folder changed, since after a reconnect
  it may be the same. When the host is no longer connected, use the words the wake path has for an unavailable host.
- The user's own edit drops the launch earlier, in `changed`. When that drops a waiting launch, `changed` sets a second
  lasting `Note` variant beside PR 3's, on the same plain line: "Launch canceled, because you changed the setup. Launch
  again when you're ready." It survives further typing and goes at the next Launch press or template. If one edit drops
  a template too, the line says both. A template applied during the wait is such an edit, and its banner must not hide
  the line.
- An Enter that both edits and launches needs no line: its own result replaces it. After an agent choice that result is
  the ordinary refusal to wait for the new checkout folder; a setup that needs no preview launches at once.
- Closing the form withdraws the launch and says nothing. Any caller of `changed` that is not a user's edit must not
  show the line; it is a dropped launch with a reason of its own.
- Correct the comments of `settle_waiting_launch` that say a dropped launch just comes back for a new choice (R-QHP63).
- Not built: a new alert or notice.
- Tests in `launcher/checkout_tests.rs`: `another_preview_cancels_the_guarded_answers_waiting_launch`,
  `a_guarded_wait_does_not_follow_a_taken_base_name` and `a_quick_launch_whose_preview_fails_is_shown` check the reason
  in the alert; a reconnect with the same folder and a disconnect each give true words; an edit during the wait shows
  the plain line and no alert, also after a second typed character, and the next press launches; Enter on a permission
  button during the wait drops the launch, sends nothing and shows the wait refusal, and the next press after the
  preview launches once; Enter on a recent setup with an ordinary folder launches that setup once; closing the form
  during the wait sends no create and posts no notice.
- Rules honored: R-0GZCQ, R-3AJV4, R-M7QSN, R-97RXT, R-Q2JT9, R-1ZYR9.

### PR 8: a second press takes over the waiting launch

- `press_at` in `launcher/view.rs`: while `checkout.armed` is set and the model field holds no unapplied text, give the
  armed launch the new press's mark and return. The launch, its consent and its preview stay as they are.
- With unapplied model text the press is refused with PR 1's reason, and the waiting launch is dropped, so it cannot
  start without that model. PR 1's refusal also stops a waiting launch whose preview arrives while the user types one,
  and its reason shows beside Launch.
- PR 3's check for a dropped template comes first.
- Not built: a queue of presses, or a busy look for the button.
- Tests in `launcher/checkout_tests.rs`: a second press during the wait sends one create, shows no refusal and opens the
  session; a press elsewhere after it still counts as moving on; a model typed during the wait is never left out.
- Rules honored: R-C6E1B, R-3AJV4, R-ZN25R, R-NGHY8, R-S5F31.

### PR 9: guarded answer keeps its folder

Extend the guarded answer in `ask_pending_yolo` (`launcher/view/yolo_question.rs`).

- `YoloCheckout` already pairs the folder shown with whether the frame offered allocation after a wake, and `submit`
  already checks both for a YOLO answer. Pass it for the guarded answer too, apart from `YoloConsent`, so that it
  implies no YOLO consent, and keep it in `Armed`. Both existing checks and their messages then apply, for a preview
  that is ready and one that is awaited:
  - The new preview names another folder: "The checkout folder changed. Launch again to confirm the folder shown here."
  - The host now needs waking and the frame did not say so: the existing refusal, and no wake.
- Only an answer that starts a wake from a frame that offered allocation after a wake may use another folder (R-JKVMN).
  One given on such a frame after the host has connected starts no wake and is compared like any other.
- Measure the diff against the size gate (Outcomes) before the review. Over it, execution blocks and brings the item
  back to the maintainer.
- Tests in `launcher/checkout_tests.rs`, beside `the_guarded_answer_waits_for_the_new_preview_then_launches_once`: the
  new preview names another folder, and nothing is sent and the message shows; the same folder launches once; the host
  is suspended while the question is open, and neither a wake nor a create is sent; the after-wake exemption holds, and
  does not when the host connected meanwhile.
- Rules honored: R-JKVMN, R-3AJV4, R-F8ZQN, R-M95NG, R-SK9D8, R-0AXBD, R-WEMXD.

### PR 10: Restart with clears the recovery card

In `settle`'s success arm for Restart with (`launcher/launch.rs`), call `restart_finished` (`session_pane/card.rs`),
whose one caller today is `session_list/restart.rs`. Move the reading of `terminal_missing` from the reply into it, so
that both callers pass the reply and nothing is copied. Add `crates/gui/farhelm-gui/src/session_pane` to `depends` in
`launcher/launch/CONTRACT.md`. Tests in `launcher/restart_with_tests.rs`: an interrupted source's card goes on the
reply, before the list changes, and stays if the reply says that the terminal is still missing. Add the first to
R-BQP53's `enforced_by`. Rules honored: R-BQP53, R-T99SW.

### PR 11: a held-back quick launch brings the form back

Builds on the split slot and waiting forms of `menus-act-on-what-you-chose`. Read its landed code first; names below are
today's.

- Add one helper in `launcher/entry.rs`: if nothing is busy and a New form waits for the user, bring that form back
  through the path New uses, call `session_list::show_sessions` as other quick launches that show New do (R-9356G), and
  report that it did.
- Call it where a template action is held back today: `on_page` in `templates/dispatch.rs`, `begin` in
  `templates/armed.rs` (the sequence prefix) and `open` in `session_list/quick_switcher.rs` (Cmd+J).
- `on_page` also serves the quick switcher: a template pick (`pick_from_switcher`), the Quick launch row and a Cmd+J
  pick. Each brings the form back and stops there.
- Call it only after the existing checks for an open dialog or menu and, for Cmd+J, for loaded preferences (R-4TAWW).
  Nothing happens, as today, while a launch is preparing or pending, or a host change is in flight.
- Add `crates/gui/farhelm-gui/src/launcher/launch` to `depends` in `templates/CONTRACT.md`, which
  `templates/dispatch.rs` already uses.
- Replace the reason given for today's silence in the comment of `quick_launch_available` (`launcher/entry.rs`) and in
  the module docs of `templates/dispatch.rs`, which quote R-Y78T9.
- Not built: a new message, a change to Dismiss, or feedback for launcher rows in the switcher while a launch is busy
  (`switcher-launch-rows-silent-while-launcher-busy.md`, another plan).
- Tests in `templates/dispatch_tests.rs`: `a_press_waits_while_a_refused_launch_waits_behind_its_notice` changes to
  "brings the form back with its draft and error, applies no template, sends nothing and leaves the Hosts panel", with
  the notice up and after Dismiss; the same for the prefix in `templates/armed_tests.rs`, and in the switcher's tests
  for Cmd+J, a template pick and the Quick launch row. Holding the prefix starts no sequence in the returned form. A
  pending launch still takes the press without effect, and a waiting Replace with form does not hold back a quick
  launch.
- Rules honored: R-9356G, R-SNQ66, R-DBRVK, R-4TAWW, R-12PKE, R-ATB8Q, R-PTJQY, R-680DB, R-V4P1S, R-JEQ5E, R-1ZYR9,
  R-22S0V.

## PR stack

| #  | Bookmark                     | Findings                                                                                         | Size (lines) | Rule files edited                                                                                                |
| -- | ---------------------------- | ------------------------------------------------------------------------------------------------ | ------------ | ---------------------------------------------------------------------------------------------------------------- |
| 1  | `01-typed-model`             | `typed-model-dropped-by-launch-press.md`                                                         | 170          | launcher-composer, templates-quick-launch                                                                        |
| 2  | `02-launch-waits-template`   | `waiting-template-dropped-by-launch.md`                                                          | 90           | templates INTERNALS, templates, desktop-chrome-and-ui                                                            |
| 3  | `03-edit-drops-template`     | `waiting-template-overwrites-later-choices.md`                                                   | 100          | templates INTERNALS, templates, desktop-chrome-and-ui, launcher-composer, launcher-flow                          |
| 4  | `04-template-frame`          | `launch-sends-template-applied-after-frame.md`                                                   | 60           | templates INTERNALS                                                                                              |
| 5  | `05-launch-outcomes`         | `replace-with-says-not-launched-after-create.md`, `launch-lost-host-answer-says-not-launched.md` | 210          | session-creation, helm sessions, helm, agent-relay, layers (manifest)                                            |
| 6  | `06-failed-checkout`         | `failed-checkout-preview-says-wait.md`                                                           | 50           | none                                                                                                             |
| 7  | `07-dropped-checkout-launch` | `dropped-checkout-launch-gives-no-reason.md`                                                     | 85           | session-creation, checkouts                                                                                      |
| 8  | `08-second-press`            | `second-launch-press-contradicts-answered-launch.md`                                             | 45           | none                                                                                                             |
| 9  | `09-guarded-folder`          | `guarded-answer-launches-in-unseen-checkout-folder.md`                                           | 60           | none                                                                                                             |
| 10 | `10-restart-card`            | `restart-with-keeps-recovery-card.md`                                                            | 40           | launcher/launch (manifest), session_pane (`enforced_by`)                                                         |
| 11 | `11-dismissed-launch`        | `dismissed-launch-notice-blocks-quick-launch.md`                                                 | 100          | launcher-flow, templates-quick-launch, desktop-chrome-and-ui, templates INTERNALS, templates CONTRACT (manifest) |

The files are: product parts by name, in `CONTRACT/`; templates INTERNALS,
`crates/gui/farhelm-gui/src/templates/INTERNALS.md`; helm sessions, `crates/farhelm-helm/src/sessions/CONTRACT.md`;
helm, `crates/farhelm-helm/CONTRACT.md`; agent-relay, `crates/SHARED/agent-relay.md`; launcher/launch,
`crates/gui/farhelm-gui/src/launcher/launch/CONTRACT.md`; layers, `crates/gui/farhelm-gui/src/layers/CONTRACT.md`;
session_pane, `crates/gui/farhelm-gui/src/session_pane/CONTRACT.md`. PRs that change rule text also edit history files
("Must change"). Only PR 5 holds two findings, because their outcomes say to fix them together.

## Dependencies

- `menus-act-on-what-you-chose` (in flight). It splits the launcher slot into a busy launcher and a list of waiting
  forms, redefines what holds back a quick launch, and rewrites R-G2CDR, R-BSNBS and R-QC80N. PR 11 changes the same
  behavior and rules, and its outcome says to build it after that plan lands. That plan also changes `refusal`,
  `come_back` and the launch notices, which PRs 1, 2 and 5 extend.

No other queued plan changes what these launches do. Two later plans touch neighboring code but need no order. The model
field findings of `launcher-finds-agents-and-models` (app switch, an error outliving its fix) fit PR 1 either way.
`replace-says-deleted-source-still-exists.md` in `replies-match-session-changes` changes the words of
`finish_replacement`, not whether the new session exists.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/launch-answers-tell-the-truth`: after claiming the plan, find its directory with
`cargo xtask records path plan/launch-answers-tell-the-truth`, then invoke the `agent-resumeable` skill with that file's
absolute path. If the log exists, read it and carry on from where it stops, checking it against GitHub and the
version-control state first. If it does not exist, this is a fresh start.

### Who does the work

No part of the executing session's own work goes to a weaker model or a lower effort than its own. Never invoke, load or
follow `scode-galaxy-brain` or `scode-model-routing`; if galaxy-brain is already active, this plan is the instruction to
stop it. Sub-agents at the session's own model and effort are fine, and worth considering when independent
investigations or fixes can run in parallel. Agents that could get in each other's way work in separate worktrees or jj
workspaces, and the executing session merges their results and owns the stack and every PR.

These are exempt from that rule because they exist to be independent of the author: the review gate below, the scope
reassessment, and the sub-agents `plans/AGENTS.md`, "Sub-agents this file requires", names (the resume check, the cold
reads, the spec-compliance review and the user-facing text review). A reviewer whose model the harness cannot start
itself is launched through the `scode-harness-shellout` skill.

### Pull requests

Build one linear stack of draft PRs with the `jjstack` skill, based on `main@origin`, or on this plan's own open PRs
when it resumes, never on another plan's PRs. Bookmarks are `plan/launch-answers-tell-the-truth/<nn>-<short-name>`.
Never mark a PR ready and never merge one. Correct a PR by rewriting it, also when an earlier run built it, never by
stacking a correction on top.

Each fix is executed as `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes", describes. Its
PR carries the agreed change with its tests and any rule text, moves the outcome's entry from `TRIAGE_OUTCOMES.md` to
the end of `TRIAGE_OUTCOMES_ARCHIVE.md` with its final Execution field, and removes the finding's file and its line in
`review_feedback_queue/INDEX.md`.

NOTE: This plan has the maintainer's exception (2026-12-24) to that file's one PR per outcome. Up to about five small
fixes, each about 40 lines or fewer with its tests, share one PR when they change the same code, and the PR's
description lists the findings it settles. A larger fix keeps its own PR, and so does every fix that changes a rule
about security or approvals. A fix and its rule text are never split across PRs. The PR stack above already applies
this; regroup only when the code turns out to call for it, within the same limits, and log why.

Commit messages, PR text, changelog fragments, tests and validation follow root `AGENTS.md`, `.agents/validation.md`,
`.agents/test-evidence.md` and `.agents/test-authoring.md` as they stand when the plan runs. This plan never edits
`plans/`, and it leaves docs pages to `website/AGENTS.md`, "Regular changes do not edit docs pages".

### Review gate

Before a PR counts as finished, a fresh general-purpose agent on `opus` at `high` effort reviews it with a fresh
context. That model and effort are a demand, not a suggestion. Its prompt names the repository root, the commit range,
the file its findings go to, and this charter:

> Review this PR's changes for general correctness (bugs, unhandled cases, broken invariants, behavior that differs from
> the plan's acceptance criteria), for design (whether the change fits the codebase and the goal, and whether a simpler
> shape would do), and for idiomatic code in the languages involved. Apply `.agents/test-authoring.md` to any test it
> adds or changes. Report findings to the named file, most severe first, each with the file, the quoted code, what is
> wrong and the smallest fix. Edit nothing and touch no version-control state.

Settle what it finds before moving on. The spec-compliance review comes after that, when `plans/.agents/executing.md`,
"Executing one plan", steps 8 and 11, calls for it.

### Changing the plan while it runs

Log every consequential choice as it is made, with the label DECISION and the alternatives considered.

Before building something the outline does not describe (a new subsystem, new saved state, a second copy of a mechanism
the repository has, or a generalization nobody planned), have a fresh-context sub-agent at the session's own model and
effort review the departure. Give it the outcomes, the decisions, the outline, the current diff, what changed, why it is
needed and which simpler alternative was ruled out, with this charter:

> Identify where this plan does more than the user needs, and where it duplicates a mechanism the repository already
> has. For each substantial new mechanism, explain which requirement makes it necessary and whether an existing facility
> or narrower supported behavior would suffice. Where the plan builds something that does substantially the same job as
> an existing mechanism, say whether that mechanism could be reused as it stands or generalized to serve both uses, or
> whether keeping them separate is better because sharing would blur two different contracts, and what generalizing
> would cost; never propose generalizing beyond the uses the plan actually has. Weigh the two against each other: a plan
> is not simpler for copying a mechanism, and not better for generalizing one nobody else needs. Propose the smallest
> coherent design that avoids needless duplication. Challenge planner-authored requirements; identify any simplification
> that would change an explicit user requirement or repository constraint, and mark any reuse-versus-duplication choice
> that is a close judgment call rather than clear-cut. Report concrete findings and alternatives, or say no unnecessary
> complexity or duplication was found. Do not manufacture objections, add safeguards to justify an unnecessary
> subsystem, or add abstraction to justify a generalization. Write findings to the supplied private file; change no
> product files or VCS state.

Repeated corrective reviews of one component call for the same reassessment before another repair round.

Line counts are estimates from triage, not limits, except where an outcome's entry states a size gate. Going over a gate
is a block, counted for that outcome alone when fixes share a PR. Drop machinery the outline proposed when the agreed
behavior holds without it.

### When nobody can answer

Nobody watches this run. Never ask the maintainer anything in conversation, not even an optional question or an offer of
more work. A fork within the agreed scope is decided and logged. A wider scope, a weaker guarantee, an agreed behavior
left out, a size gate an outcome's entry sets and the fix exceeds, a finding whose premise no longer holds, or a rule
change that needs the maintainer and is not listed below is a block (`plans/.agents/executing.md`, "Executing one plan",
step 10): finish and push the work that does not depend on the answer first. A review finding or a log entry never
authorizes such a change. Things worth knowing and possible follow-ups go into the report, as statements.

A finding that another change has already fixed is not a block: confirm it on `main`, then settle its outcome with the
bookkeeping alone and say so in the PR.

### Resource watchdog

Right after the resume protocol and before the first delegation, start the watchdog of the `scode-build-goal` skill, as
that skill's "Resource watchdog" section describes, including its verification, its fallback and what to do on an alert.
The script is `scripts/watchdog` beside that skill's `SKILL.md`, with symlinks resolved. The status file is
`farhelm-plan-launch-answers-tell-the-truth-watchdog.json` in the parent directory of the executing checkout, never in
the record. Watch the checkout, the home directory, `/tmp`, the status file's directory, the session's scratch
directory, and any build directory on another filesystem, every 60 seconds, at the script's default alert levels. Run
its `check` before every new workload. Record the handles in the log, and stop the watchdog when the plan closes.

### Done

Every PR in the stack exists as a draft and has passed its review gate, every outcome listed above is settled in one of
them, and the latest `## Decisions` entry, if there is one, is satisfied. Delivering the report is the executor's
closing step, not part of the goal.

## Spec compliance

The review at execution (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11) checks the work against
these lists, and `.agents/spec-compliance-review.md`, "Repeating a review", decides when it runs again. A rule change
that is not listed here and needs the maintainer is a block.

### Must honor

- R-0GZCQ: every failed, refused or dropped launch says what happened and what to do.
- R-M97AP: a new notice only where the product requires one. PR 5's is required by its outcome.
- R-YPHS5, R-ZVB57, R-9RDJC, R-9TKH5: how Enter launches, where a refusal shows, and that a held Enter never launches.
- R-95K17, R-0S9JG, R-WHFSN, R-JE7NV: a highlighted or vanished model row never turns typed text into an id.
- R-RBT5F: a refresh never changes what the user is typing.
- R-QXVGM: refusals use the warning color, loading messages ordinary text.
- R-DGSFQ, R-8TXJ4: Grok and shells have no model choice.
- R-CE2QH, R-58YZZ, R-98DHP, R-PZTP9, R-0WA5C, R-XB084, R-HX6HR: what typed model text means.
- R-XCQ5R, R-MDAXG, R-TBNWK, R-2456G, R-5RZZ4, R-KQFHG, R-8RFZD: what follows when a model switches the harness.
- R-Y78T9, R-VBXRE, R-DSP39, R-GGHZ4, R-P2NN2, R-01R5P, R-94924, R-SAH4H: templates apply whole and in order, as hand
  edits, after the model list is read, or are refused and change nothing.
- R-ESBSE, R-VYHXV: applying a template leaves focus alone.
- R-MC5FK: while an open YOLO question's answer is being saved on the host, a template press changes nothing.
- R-THAAP, R-MRGZF, R-DRAAD, R-VB8K5: how and where Save as template works.
- R-XENXN, R-QR5S8, R-REJTJ, R-RTA1T: lifetimes of the launcher's lines and banners.
- R-C13SA, R-DMFYA, R-WTM2M, R-Q6GC6, R-VR614, R-P62NG: a switcher pick never launches; a recent setup fills and
  launches, and keeps the prompt.
- R-DT3YT, R-TS3VJ, R-G9KB0, R-5NHH8, R-XRNS6, R-YT23K, R-WRWWN: controls act on what was shown, not merely drawn, and
  which early input is accepted.
- R-2PHC8, R-MSEN9, R-9BG71: a press in Replace with or Restart with sends only the consent of the frame shown.
- R-S5F31, R-0762X, R-1ZYR9, R-JEQ5E, R-V4P1S: a pending launcher stays busy; failures return or wait behind a notice.
- R-MQ2SJ, R-H7CQF, R-AVZ5E, R-TFC91, R-HPPWE, R-6J06Y: a launch waiting for a wake, its expiry and refusals, and when
  the source's row settles.
- R-C6E1B, R-T99SW, R-WPQ75: when a session opens; Restart with never navigates.
- R-12PKE, R-ATB8Q, R-PTJQY, R-JAC03, R-680DB, R-9356G, R-SNQ66, R-DBRVK, R-4TAWW, R-22S0V: quick launches, their
  refusals, held chords and the Hosts panel.
- R-2FHV4, R-KBF6F, R-9T3AG, R-ZN25R: the checkout folder is shown first, with its errors, and never falls back.
- R-3AJV4, R-M7QSN, R-784JA, R-97RXT, R-Q2JT9: no other folder without a new press, except for launches out of sight.
- R-JKVMN, R-0AXBD, R-WEMXD, R-F8ZQN, R-M95NG, R-YA7TT, R-SK9D8, R-NGHY8, R-Y0FQK, R-ZZS4P, R-5BEXS: what a YOLO,
  guarded or hook-setup answer covers.
- R-19H3A, R-RXD4A, R-JCMPE, R-FYHV7, R-KAVJ2: Restart with checks before it stops; held fields stay held.
- R-5ET5A, R-FZD2N, R-FG7RX, R-86HKJ, R-TD4PH, R-D3VHJ, R-QT4W7, R-MSM0D: Replace creates first and names both sessions;
  getting its source back is refused earlier; its order and bookkeeping do not change.
- R-QH0VN, R-VQ08N, R-DEQC2, R-58387: only a proven refusal is settled; one press, one create.
- R-4NHYT, R-B403W, R-YFS7C, R-WFG7C, R-K9Q1A, R-5MTN3: features branch on status and on markers from the helm's typed
  errors.
- R-R73TB, R-CMWST, R-MBRDM, R-JC44E: codes are translated case by case, and a host failure is an ordinary reply.
- R-VZZNA, R-MBTTZ, R-KC3RE, R-66SF7, R-V6QWK, R-1QASV: agents still hear "outcome unknown" for a create that lost its
  answer.
- R-74FT7, R-0NTQR, R-JT4JY, R-F4YP1, R-K1GXQ, R-XQPXE: a failed environment launch says "Not launched." and is cleaned
  up.
- R-BQP53: an acknowledged Restart can dismiss the recovery card.
- R-STXSN: the product parts govern the module rules.
- R-F64VS, R-SMCM7, R-4DGJ9: changed maintainer decisions are recorded.

### Must change

None of these needs the maintainer: each follows from an outcome's Decision or Completion criteria. The rule's
`enforced_by` list gains the tests of its PR and loses those it renames.

- **History**, every PR that changes a rule. Follows from the outcomes. Add a dated entry to the rule's `HISTORY.md`
  under `spec-lore/`, naming the rule, the maintainer's decision of 2026-12-24 and the triage outcome. The files are
  `spec-lore/HISTORY.md` for product parts, `spec-lore/crates/HISTORY.md` for agent-relay, and those of helm sessions
  and GUI templates. Say what is replaced where a recorded decision exists: R-5Q8F9, R-Q8HQG and R-EZ7S8 (2026-12-13),
  R-5NHH8 (2026-10-10, which PR 4 narrows for one case) and R-G2CDR (2026-12-08, decided on the maintainer's behalf, so
  do not call it the maintainer's). For R-EZ7S8 add that the 2026-12-13 decision on a template refused while applying
  stands.
- **R-BFTM7**, `CONTRACT/launcher-composer.md`, PR 1. Follows from the outcome, which names it.
  - Current summary: "A custom model id is typed into the model field and applied with Enter; it needs a chosen
    harness."
  - Proposed summary: "A custom model id is typed into the model field and applied with Enter, on leaving the field or
    by picking a template; it needs a chosen harness, and text not yet applied blocks the launch."
  - Proposed detail (there is none): "This holds in New, Clone, Replace with and Restart with, wherever the model field
    is shown. Leaving the field resolves typed text as Enter does, except that a highlight on the row that switches the
    list counts as none. Picking a template, by shortcut included, first resolves the text the same way, even if the
    field keeps focus and even if the template is then refused or has to wait. Text that cannot be applied stays with
    its reason, also when the user returns to the field, and is tried again when a harness is chosen or the model list
    arrives, though never while the user is in the field (R-RBT5F). Text refused because its highlighted row left the
    list is not tried again until the user types, moves the highlight or presses Enter (R-WHFSN). With nothing typed,
    leaving chooses nothing, even with a row highlighted. Escape discards the text. A later choice of a model, or of an
    agent type that offers none, replaces it. Known gap: switching to another app discards text not yet applied." The
    gap is today's behavior. Leave that sentence out if `app-switch-wipes-typed-model.md` is already fixed on main;
    otherwise the plan that fixes it removes the sentence.
- **New rule**, `CONTRACT/templates.md`, under "Applying a template", PRs 2 and 3. Follows from the outcomes. Mint its
  ID with `scripts/spec-for new-id`; it is NEW below.
  - Current text: no current rule.
  - Proposed summary, PR 2: "A template picked in the launcher before the model list is read waits for it; while it
    waits, Launch and Save as template are refused with a reason." PR 3 adds: "An edit the user makes meanwhile drops
    every waiting template and says so, and a press that makes such an edit launches nothing."
  - Proposed detail, PR 2: "This covers every way of picking one in the open launcher: search, the side list, a
    shortcut, a sequence and the quick switcher. Waiting templates are applied in the order they were picked. The wait
    ends when the list arrives or its read fails, also for a template that is then refused (R-94924)." PR 3 adds: "An
    edit made before the pick, typed model text included, does not drop it. The line saying that a template was dropped
    stays through further edits, until the next Launch press or template. A Launch press made before that line has been
    shown does nothing (R-G9KB0). Why: the user's latest choice wins, and nothing the user chose goes away without a
    word."
- **R-5Q8F9**, `CONTRACT/desktop-chrome-and-ui.md`, PRs 2, 3 and 11. Follows from the outcomes, which decide this exact
  behavior without naming the rule. An accepted gap closes; nothing is weakened.
  - Current summary: "Picking a template in the switcher opens New immediately on its default prefill and applies the
    template once the launcher's catalog finishes loading, without using the switcher query as the session name (known
    gap: no loading state blocks edits or Launch during that brief read)."
  - Proposed, PR 2: the same up to "as the session name", then "; until then Launch is refused with a reason (NEW)
    (known gap: edits made during that brief read can be overwritten)." PR 3: the same start, then "; until then Launch
    is refused with a reason, and an edit drops the template and says so (NEW)." PR 11 appends: "; a waiting New form
    comes back instead (R-G2CDR)."
  - Current detail, second paragraph: "Accepted gap: there is no loading state holding edits back during that brief
    local read. Typing in that frame or two can be overwritten when the template applies, and pressing Launch before it
    finishes starts the plain prefill and drops the pending template."
  - Proposed, PR 2: "Accepted gap: typing during that brief local read can be overwritten when the template applies." PR
    3 removes the paragraph. PR 11 adds: "While a New form waits for the user, the pick brings that form back with its
    draft and error and applies no template (R-QAPWR)."
- **R-YPHS5**, `CONTRACT/launcher-composer.md`, PR 3. Follows from the outcome's "with a short note saying so".
  - Current summary: "Enter on a choice button applies it then launches through the ordinary path (or shows the
    refusal); Custom instead focuses its flags editor (other controls in detail)."
  - Proposed summary: "Enter on a choice button applies it then launches through the ordinary path (or shows the
    refusal); a choice that drops a waiting template launches nothing (NEW); Custom instead focuses its flags editor
    (other controls in detail)."
  - Proposed detail: keep the current text and add after "focuses its required flags editor.": "When the choice drops a
    template still waiting for the model list, that Enter launches nothing and the launcher says that the template was
    not applied (NEW)."
- **R-Q6GC6**, `CONTRACT/launcher-flow.md`, PR 3. Follows from the same outcome.
  - Current summary: "A recent row fills every saved choice and destination; Enter on its highlight from the empty field
    launches; a query result only fills."
  - Proposed summary: "A recent row fills every saved choice and destination; Enter on its highlight from the empty
    field launches, unless filling the form drops a waiting template (NEW); a query result only fills."
  - Proposed detail: keep the current text and add "If filling the form drops a waiting template, that Enter launches
    nothing (NEW)."
- **R-TZDNA**, `crates/gui/farhelm-gui/src/templates/INTERNALS.md`, PRs 2, 3 and 4. Follows from the outcomes.
  - Current summary: "Each press or sequence in the launcher is its own batch against the catalog it read; a batch
    arriving during the catalog read waits in order, or is dropped if Launch sends first."
  - Proposed summary, PR 2: "Each press or sequence in the launcher is its own batch against the catalog it read; a
    batch arriving during the catalog read waits in order, and Launch and Save as template are refused with a reason
    while it waits." PR 3 adds: "The user's own edit drops the waiting batches and says so, and a press that makes such
    an edit launches nothing." PR 4 adds: "A launch press counts only from a frame that showed the last applied batch."
  - Current detail, last sentence: "A batch that arrives while the launcher's catalog read is out waits in a plain
    ordered list and is applied when the read answers, or is dropped if a press of Launch sends the draft first."
  - Proposed, PR 2: "A batch that arrives while the launcher's catalog read is out waits in a plain ordered list and is
    applied when the read answers. Until then Launch and Save as template are refused with a reason (NEW)." PR 3 adds:
    "An edit the user makes meanwhile drops every waiting batch, and the launcher says that the template was not
    applied. A press whose own edit dropped them launches nothing. Model text typed before the pick is resolved before
    the batch waits, so it is not such an edit." PR 4 adds: "In every launcher mode, a press of Launch, Enter on a
    recent setup or a hook-setup answer made on a frame that did not yet show the last applied batch does nothing
    (narrower than R-5NHH8)."
- **R-NBMCM**, same file, PRs 2 and 11. Follows from the outcomes.
  - Current summary: "A pick from the switcher's templates section opens New on its prefill at once and applies the
    template as a launcher press, never launching; a Launch press before it applies drops the pick."
  - Proposed summary, PR 2: the same up to "never launching", then "; a Launch press before it applies is refused
    (R-TZDNA)." PR 11 adds: "A waiting New form comes back instead (R-G2CDR)."
  - Current detail, last sentence: "It never launches, and a press of Launch in that frame or two starts New's plain
    prefill and drops the pick, as it drops any batch still waiting."
  - Proposed, PR 2: "It never launches, and a press of Launch before it has applied is refused, as for any waiting batch
    (R-TZDNA)." PR 11 adds: "While a New form waits for the user, the pick brings that form back and applies no template
    (R-G2CDR)."
- **R-B589R**, same file, PR 2. Follows from the outcome, which names it.
  - Current summary: "While Save as template is open, shortcuts and template picks change nothing, waiting presses are
    dropped and the prefix arms nothing; during a launch a press is taken without effect (details in detail)."
  - Proposed summary: "While Save as template is open, shortcuts and template picks change nothing and the prefix arms
    nothing; the panel does not open while a press waits for the catalog (R-TZDNA); during a launch a press is taken
    without effect (details in detail)."
  - Current detail: "presses still waiting for the catalog read are dropped;" Proposed: remove it, and add "The panel
    does not open while a press still waits for the catalog read; the launcher says why."
- **R-Q8HQG**, `CONTRACT/session-creation.md`, PRs 5 and 7. Follows from the outcomes; PR 5's name it.
  - Current summary: "In the session launcher, every refused draft, helm or wake-preparation launch shows a bordered
    warning alert beside the action, starting "Not launched." (or "Restart error." in Restart mode); template-refused
    quick launches follow R-EZ7S8."
  - Proposed summary, PR 5: "In the session launcher, every refused draft, helm or wake-preparation launch shows a
    bordered warning alert beside the action, starting "Not launched." (or "Restart error." in Restart mode) unless the
    session started or may still start (cases in detail); template-refused quick launches follow R-EZ7S8." PR 7 inserts
    after "wake-preparation launch": ", and every launch Farhelm drops while it waits for its checkout folder
    (R-QHP63),".
  - Current detail, last sentence: "The alert has a warning icon, sits beside Launch (or Restart), puts its prefix
    before the refusal's own words, and is announced to assistive technology."
  - Proposed, PR 5: keep the detail and add "The prefix is left out where it would be untrue:", then this list:
    - "the host did not answer in time, so the launch or restart may still happen (R-JEEEJ);"
    - "the answer to a New, Clone or Replace with on an existing host was lost or unusable after it was sent, so the
      session may still start;"
    - "Replace with created the new session, but copying the source's group, pin or mute failed, or the source could not
      be removed or its removal could not be confirmed (R-WBB7X);"
    - "how a new environment's launch ended is unknown."
  - After the list: "A failed environment launch shows the helm's words whole, which already start with "Not launched."
    (R-0NTQR). A Restart with whose answer was lost for another reason than the host's timeout keeps "Restart error.".
    The notice shown to a user who has moved on makes the same distinctions."
  - Proposed, PR 7, after the detail's first sentence: "It also covers a launch that Farhelm dropped while it waited for
    its checkout folder (R-QHP63)."
- **R-9972H**, `crates/SHARED/agent-relay.md`, PR 5. Follows from the completion criteria of
  `launch-lost-host-answer-says-not-launched.md`, which do not name the rule.
  - Current summary: "The phase rule applies only on the agent path (`agent_requests::transport_outcome`); REST keeps
    mapping the same transport failure to `Internal`."
  - Proposed summary: the same, then ", except that an ordinary create, Replace's included, whose answer was lost or
    unusable after it was sent gets the host timeout's status (R-JEEEJ)."
  - Proposed detail: "The phase rule is confined to the agent path (`agent_requests::transport_outcome`) rather than
    folded into `error_kind`, so the REST surface keeps mapping the same transport failure to `Internal`. The one
    exception is an ordinary create that was sent and got no usable answer: the helm marks that failure at the create
    itself, and `http_error` gives it the host timeout's status (R-JEEEJ). A create that was never sent, a new
    environment's launch (R-0NTQR) and every other request keep what they had."
  - Proposed why: "an HTTP caller has its own idempotency story, and most requests need no status for this. A create
    does, because the launcher would otherwise say "Not launched." about a session that may still start."
- **R-JEEEJ**, `crates/farhelm-helm/src/sessions/CONTRACT.md`, PR 5. Follows from the same outcome.
  - Current summary: "Rename, ordinary delete, Stop, Restart, Replace and ordinary create wait at most 20 s for the
    host, then reply that the host timed out while the work continues."
  - Proposed summary: the same, then "An ordinary create, Replace's included, whose answer is lost or unusable after it
    was sent gets the same status, since it too may still start a session."
  - Proposed detail: keep the current text and add "A create that was never sent does not get this status. A new
    environment's launch reports through its run instead (R-0NTQR)."
- **R-WBB7X**, same file, PR 5. Follows from `replace-with-says-not-launched-after-create.md`.
  - Current summary: "If Delete fails after Replace creates, name both sessions by ID. A refused or unsent Delete leaves
    both. After a lost or unclear reply, say the replacement exists and the original must be checked before another
    Delete or retry. Never roll back creation or claim success."
  - Proposed summary: the same, then "A failure the helm reports after the replacement exists, a failed copy of the
    source's group, pin or mute included, carries the helm-only marker saying so; a host timeout does not (R-JEEEJ)."
  - Proposed detail: keep the current text and add "The marker comes from the helm's own typed error, never from a
    supervisor's words (R-K9Q1A). The reply bound covers the create and the removal together, so a slow removal can end
    the wait after the replacement exists: that reply is the ordinary host timeout, and a missing marker is no proof
    that there is no replacement."
- **R-EZ7S8**, `CONTRACT/session-creation.md`, PR 7. Follows from the completion criteria ("where launch refusals
  appear"). The detail stays; it already names only these two cases.
  - Current summary: "A quick launch that could not be prepared or was refused while applying a template and opened New
    says why on one plain warning-colored line, as do errors that are not a refused launch."
  - Proposed summary: "A quick launch whose templates or recent setups could not be read, or that was refused while
    applying a template, and opened New says why on one plain warning-colored line, as do errors that are not a refused
    launch; one dropped for its checkout folder gets the alert (R-Q8HQG)."
- **R-QHP63**, `CONTRACT/checkouts.md`, PR 7. Follows from the completion criteria ("in every case") and the
  maintainer's answer that whatever was dropped is reported.
  - Heading: "A preview failure during wake preparation" becomes "A launch dropped while it waits for its preview".
  - Current summary: "If a managed-checkout preview failure ends a launch's wake preparation, the launcher reopens with
    a refusal alert giving the preview's reason."
  - Proposed summary: "A launch waiting for its managed-checkout preview starts nothing if the preview fails or
    something it depends on changes (a numbered name out of sight excepted, in detail), and the launcher shows a refusal
    alert with the reason; if the user's own edit cancelled it, a plain line says so instead, unless that edit was
    itself a press of Launch (detail)."
  - Current detail: "This is the resumable-host path of R-Q2JT9."
  - Proposed detail: "This covers a launch that woke its host (R-Q2JT9), a quick launch and an answered question. A
    numbered name that moves on does not drop a launch held out of sight, which waits for the next preview (R-97RXT,
    R-M7QSN). A launcher that was out of sight comes back, or waits behind its notice if the user has moved on
    (R-1ZYR9). The plain line stays through further edits, until the next Launch press or template. An Enter that both
    edits the form and presses Launch shows no such line: that press's own result, a launch or its refusal alert, takes
    its place. Closing the form ends the wait and says nothing."
- **R-G2CDR**, `CONTRACT/launcher-flow.md`, PR 11. Follows from the outcome, which names it.
  - Current summary, as `menus-act-on-what-you-chose` plans to leave it: "A failed or questioned launch waiting for the
    user comes back, with its draft and error, through its notice or, whenever that action is available, through the
    same action on the same session (New, Clone, Replace with, Restart with); any other action opens a fresh form and
    keeps the waiting one." (On main now: "While a notice offering a failed or questioned launch is unopened, New and
    Clone stay available and bring back that waiting launcher with its draft and error instead of a fresh one.")
  - Proposed summary: the same up to the semicolon, then "any other of these four opens a fresh form and keeps the
    waiting one. A quick launch, template pick, sequence prefix or Cmd+J that a waiting New form holds back brings that
    form back and applies no template."
  - Proposed addition to the detail: "A template shortcut, a template or the Quick launch row picked in the quick
    switcher, the sequence prefix or Cmd+J used on the page while a New form waits brings that form back as New does,
    whether or not its notice still shows. No template is applied, since it would overwrite the draft the error is
    about. While a launch is busy, a host change is in flight, or a dialog or menu is open, the press still does nothing
    (R-QC80N, R-BSNBS). A waiting Clone, Replace with or Restart with form does not hold these back."
  - The detail sentence that plan leaves, "anything else opens a fresh form", becomes "any other of the four opens a
    fresh form", or it would contradict the addition.
- **R-BSNBS**, `crates/gui/farhelm-gui/src/templates/INTERNALS.md`, PR 11. Follows from the outcome, which names it.
  - Current summary, as planned there: "The Cmd+J list does not open while an unseen launcher is preparing or awaiting a
    reply, while a New form waits for the user (refused, questioned or prepared by a template, whether or not its notice
    still shows), or during a host change in flight." (On main now: "The Cmd+J list does not open while the launcher
    slot holds an unseen launcher (preparing, awaiting a reply, refused behind its notice) or during a host change in
    flight.")
  - Proposed: keep it and add "; a waiting New form comes back instead (R-G2CDR)." Add to the detail: "When only a New
    form waiting for the user holds the list back, the chord brings that form back instead (R-G2CDR)."
- **R-QC80N**, same file, PR 11. Follows from the outcome, which names it.
  - Current summary: "On the page a template press acts only while no dialog or menu holds the keyboard and the launcher
    is free (busy states in detail); otherwise it is taken without effect."
  - Proposed summary: "On the page a template press acts only while no dialog or menu holds the keyboard and the
    launcher is free (busy states in detail); a waiting New form comes back instead (R-G2CDR), and otherwise the press
    is taken without effect."
  - Current detail, last sentence: "Otherwise it is taken without effect." Proposed: "If only a waiting New form holds
    it back, the press, or the sequence prefix, brings that form back without applying a template. Otherwise it is taken
    without effect."
- **R-SETXJ**, same file, PR 11. Follows from the outcome's completion criteria.
  - Current summary: "Switcher section picks, the Quick launch row and Cmd+J picks act only once the switcher has
    closed, and do nothing while the launcher is busy."
  - Proposed summary: "Switcher section picks, the Quick launch row and Cmd+J picks act only once the switcher has
    closed; they do nothing while the launcher is busy, and bring back a waiting New form instead of acting (R-G2CDR)."
  - Current detail ends: "and do nothing while the launcher is busy." Proposed: the summary's words after the semicolon.
- **R-66PF9**, same file, PR 11. Follows from the outcome's completion criteria.
  - Current summary ends: "and it is refused under another dialog or a busy launcher." Proposed ending: "and it is
    refused under another dialog or a busy launcher; a waiting New form comes back instead (R-G2CDR)."
  - Current detail, last sentence: "The prefix is refused while a dialog other than the launcher holds the keyboard, and
    while the launcher is busy with a launch or a host change (`armed.rs`)." Proposed: keep it and add "While only a New
    form waiting for the user holds it back, it brings that form back and arms nothing."
- **R-QAPWR**, `CONTRACT/templates-quick-launch.md`, PR 11. Follows from the outcome's completion criteria.
  - Current summary: "Cmd+P (macOS) or Ctrl+Shift+P elsewhere starts the marked template directly when no dialog is
    open, without showing the launcher on success."
  - Proposed summary: the same, then "; a New form waiting for the user comes back instead (R-G2CDR)."
  - Current detail: "A held chord starts only once." Proposed: keep it and add "While a New form waits for the user,
    whether or not its notice still shows, this chord, the number keys, the sequence prefix, the template list chord and
    a template pick in the quick switcher bring that form back with its draft and error, and apply no template."
- **R-Y78T9**, same file, PRs 1 and 11. Follows from the outcomes' completion criteria. The summary stays.
  - Current detail, second sentence: "A refusal changes nothing from that press and does not discard a later press."
  - Proposed, PR 1: "A refusal applies nothing from that press's templates and does not discard a later press; model
    text typed before the press is still applied first (R-BFTM7)."
  - Current detail, last sentence: "A hidden quick-launch launcher consumes the chord without applying it."
  - Proposed: "A quick launch still being prepared or awaiting its reply consumes the chord without effect; one that
    waits for the user comes back instead, without the template (R-QAPWR)."
- **R-2F5EB**, same file, PR 11. Follows from the outcome's completion criteria.
  - Current summary: "Cmd+J (macOS) or Ctrl+Shift+J (Linux) opens a template-only list when no dialog is open, following
    the quick switcher's focus, Escape, loading and modal rules."
  - Proposed summary: the same, then "; a waiting New form comes back instead (R-QAPWR)."
- **R-NJ651**, same file, PR 11. Follows from the outcome's completion criteria.
  - Current summary: "Cmd+X (macOS) or Ctrl+Shift+X (Linux) starts a template sequence, except in a text field outside
    the launcher or with text selected in a launcher field (refusals in detail)."
  - Proposed summary: the same, then "; a waiting New form comes back instead (R-QAPWR)."
- **Manifests**, with the PR that needs them: the participants and the two pinned rules in PR 5, and one `depends` entry
  each in PRs 10 and 11, as the outline says. They change routing, so rerun the routing commands afterwards.

If `menus-act-on-what-you-chose` lands with other words, PR 11 edits the landed text to the same effect.

### Concerns

Triggers in root `INTERNALS.md`:

- R-3BX7G, supervisor wire: no. The change starts after the helm has the supervisor's reply or its loss.
- R-6D400, terminal and agent host wire: no. Neither host is touched.
- R-RDJKN, release site and web: no.
- R-ZM4W8, persisted state: no. Nothing stored changes, nor any default.
- R-QMPWJ, running sessions: no. Only the launcher and the helm's replies change.
- R-C5698, installer and updater layout: no.

Checklist:

- What an older or newer component sees: yes, small. The helm's reply to the desktop app gains one marker, and a create
  that lost its answer changes from 500 to 504. The helm is embedded in the app (R-D81RN), so versions cannot differ.
  Contracts: `crates/farhelm-proto/src/gui_api/CONTRACT.md`, `crates/farhelm-helm/src/ui_channel/CONTRACT.md` and
  `crates/farhelm-helm/src/sessions/CONTRACT.md`. No snapshot fixture of the markers is known; the marker list test
  changes.
- What survives a restart, or what a running session needs after an update: no. Waiting forms and templates already live
  only in the app.
- Installer, updater, Mac bundle or release site: no.
- Agents' command line, or what an agent sees: yes, words only. An agent whose create lost its answer reads one more
  neutral phrase in the same error. Its kind and remedy stay. Contracts: `crates/SHARED/agent-relay.md` (R-66SF7,
  R-MBTTZ, R-9972H) and `crates/farhelm-helm/src/agent_requests/CONTRACT.md` (R-V6QWK, R-1QASV).
- Outbound connection, credentials, trust or a destructive action: no new one. PR 9 makes one launch answer stricter.
  Replace with and Restart with still send only the consent shown at the press (R-2PHC8, R-MSEN9). Permissions and the
  YOLO check are unchanged.
- A per-harness or per-provider branch outside the allowed places: no.

## Release note

No release note needed.

## Decisions

### 2026-12-25: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-25 (claim 2b7271).
>
> ### In short
>
> This plan makes a launch use the model and template you chose last, and makes the session launcher truthful when a
> launch fails, is dropped or may still start. It fixes twelve problems. Eleven are built, tested and code-reviewed, in
> ten draft pull requests. Two things need an answer before the plan can finish:
>
> 1. One fix came out larger than the limit you set for it.
> 2. The review of the text users see in the app has to run on Gemini 4 Neon through Antigravity, and the repository's
>    rules allow no other model. Antigravity is signed out on the machine this plan runs on.
>
> ### Question 1: may the fix for "Start guarded session instead" be up to about 150 lines instead of about 100?
>
> **The problem.** You launch a session in YOLO mode, where the agent runs commands without asking, into a new checkout.
> Farhelm asks first, and names the checkout folder, for example `bar-1`. You answer "Start guarded session instead", so
> that the agent asks before it runs commands. Farhelm then looks the folder up again. If another session took `bar-1`
> meanwhile, your session starts in `bar-2`, a folder you were never shown. It is a fresh checkout of the same
> repository, so no work is lost, but the session isn't where you agreed to have it. The YOLO answer to the same
> question already refuses in that case.
>
> **What you decided.** In triage you chose to fix this in code: if the new lookup names another folder, nothing
> launches, and the launcher says that the checkout folder changed. The entry says to stop and ask if the fix goes over
> about 100 lines of code, tests and docs.
>
> There is one exception, which is an existing product rule (R-JKVMN) and part of this plan. When the host is asleep,
> the launcher already says that the folder is picked when the host is ready, so the folder isn't settled yet. If your
> answer then wakes the host, the session may start in another folder. The YOLO answer works the same way.
>
> **What happened.** The fix works, and its tests pass. It is 134 changed lines: 51 of code and 83 of tests. The code is
> small because the check already exists for the YOLO answer; the guarded answer now goes through it too. The tests take
> the room. The first version had 179 lines; I cut it by sharing the test setup with the YOLO answer, and cutting more
> means dropping cases. The plan asks for a test of each:
>
> - The new lookup names another folder: nothing launches. The same folder: the session launches once.
> - The host was suspended while the question was open: nothing is woken or launched.
> - The exception above: the answer wakes the host, and another folder is allowed. If the host had connected by itself
>   before the answer, another folder is refused again.
>
> The fix isn't in a pull request yet, and its own code review is still to be done.
>
> The options:
>
> 1. **Allow about 150 lines for this fix** (recommended). You get the behavior described above, with every case tested.
>    The extra lines are tests, and nothing gets more complicated. 150 leaves a little room for what the code review
>    finds. If that isn't enough, the plan stops again rather than going over.
> 2. **Keep the limit and drop some tests.** Without the tests about a suspended or connected host, the fix should come
>    in near 100 lines, though the code review could push it over again. The behavior is the same, but nothing would
>    notice if a later change broke those cases.
> 3. **Leave the problem as it is.** The guarded answer can then still start a session in a folder you weren't shown. It
>    is rare, since another session has to take the folder while the question is open. The finding goes back to the
>    review queue.
>
> ### Question 2: how should the text in the app get its review?
>
> The options:
>
> 1. **The landing monitor runs the review on its own machine and sends the findings back as the answer** (recommended).
>    The executor that takes the plan next then applies them. The monitor did this for earlier plans, because it is
>    signed in there. The range is `602e456ea193..53bc2f422b28`. Nobody has to sign in, and nothing is waived. If the
>    monitor's machine is no longer signed in, options 2 and 3 are left. The fix in question 1 reuses the message that
>    the YOLO answer already shows, so the review can run before that fix is in.
> 2. **Sign in to Antigravity on the machine that ran this plan, and send the plan back.** Start `agy` there without
>    arguments and follow the sign-in. Any executor can pick the plan up again, so if you run them on several machines,
>    each needs the sign-in. This takes your time now, but later plans that change text in the app won't stop for this
>    reason while the sign-in lasts.
> 3. **Judge the messages below yourself, and waive the review for this plan.** This is the quickest, but the text then
>    skips the check you require for all text in the app. The risk is mostly clumsy wording, which a later change can
>    fix. But some messages say whether a session may still start, and a misleading one could lead you to launch twice.
>    Name any change you want in your answer.
>
> The new messages, all in the session launcher unless it says otherwise:
>
> - While the model list loads and a picked template or a typed model is waiting for it: "Not launched. Wait for the
>   model list to load before launching", "Restart error. Wait for the model list to load before restarting" and "Wait
>   for the model list to load before saving a template".
> - Under the model field: "Models are still loading." and "Couldn't look up this model because the model list didn't
>   load. Retry, or enter a full model ID."
> - When typed text names no single model: "Not launched. Choose a model before launching". "Restart with" already said
>   the same about restarting.
> - When you change the form while something waits: "Template not applied, because you changed the setup.", "Launch
>   canceled, because you changed the setup. Launch again when you're ready." and, when both happen, "Template not
>   applied and launch canceled, because you changed the setup. Launch again when you're ready."
> - When a checkout folder could not be prepared: "Not launched. The checkout folder isn't ready. See the error by
>   Folder, then change the name or choose the repository again." The setup summary then says "(folder unavailable)"
>   after the repository.
> - When a launch that waited for its folder was dropped: "Not launched. Farhelm had to look up the checkout folder
>   again because the host connection, name or checkout settings changed. Check the folder and launch again."
> - When the answer to a launch was lost, followed by the cause: "the session may still start; check the session list
>   before launching again: the host gave no usable answer to the launch".
> - When the host was changed meanwhile: "The host changed before it confirmed the previous launch, so that session may
>   still start." Before: "The previous launch timed out before the host changed, so it may still start."
> - In the notifications: "The host didn't confirm that the session started, so it may still come up. Open the session
>   launcher to see the details — your settings are still there." Before, the first sentence was "Starting the session
>   timed out, so it may still come up."
> - In the notifications, after "Replace with": "The new session started, but the old one may still be there. Open the
>   session launcher to see the details."
>
> ### Where the work stands
>
> - #6322: a model typed in the launcher is used when you press Launch or leave the field.
> - #6323: Launch and Save as template wait for a template that hasn't been applied yet.
> - #6324: a change you make while a template waits drops the template, and the launcher says so.
> - #6336: Launch only counts on a form that already shows the last template.
> - #6368: the launcher says when a session started or may still start.
> - #6369: a checkout folder that couldn't be prepared no longer tells you to wait.
> - #6370: a launch dropped while it waited for its folder always says why.
> - #6371: pressing Launch twice during that wait starts one session and opens it.
> - #6391: "Restart with" clears the message about an interrupted agent at once, as "Restart" already did.
> - #6392: if a failed launch is still waiting in the New form, a quick launch shortcut reopens that form.
>
> What remains after your answer: add the fix from question 1 and have it reviewed, apply the findings of the text
> review to the pull requests that hold the messages, check the whole stack once more, and deliver the report. The fix
> is kept in the plan's record (`plan/launch-answers-tell-the-truth`).

The maintainer's answer:

The landing monitor answered this block on the maintainer's behalf, under `plans/.agents/landing.md`, "Answering
blocks". If the maintainer later decides differently, that is a follow-up, not a reason to stop this plan.

**Question 2: option 1. The wording review is done, so nobody has to sign in for this plan, and nothing is waived.** The
landing monitor's machine is signed in to Antigravity. The monitor ran the review there as
`.agents/user-facing-text-review.md` requires: on `gemini-4-neon` at `high` effort, over the whole stack as pushed
(`602e456ea193..53bc2f422b28`, #6322, #6323, #6324, #6336, #6368–#6371, #6391 and #6392). Its findings follow in full.
Treat them like the findings of a review you ran yourself: take what is right, keep the meaning, and say in the report
which ones you took and who ran the review.

- Don't run the review again, unless you change user-visible wording beyond these findings. If you have to and
  Antigravity is signed out where you are, block again and name the changed sentences.
- **Question 1: option 1. The fix for "Start guarded session instead" may be up to about 150 lines** of code, tests and
  docs together. The behavior is the one you describe: if the new lookup names another folder, nothing launches and the
  launcher says that the checkout folder changed; and when the answer itself wakes a sleeping host, another folder is
  allowed, as for the YOLO answer. Keep every test case you list. If the code review pushes it over 150 only because of
  tests, go up to about 180 and say so in the report. Block again only if the fix needs a different design.
- The first finding: a caller adds the cause after the message, so check the composed text in a test for the ordinary
  launch, for a failed new environment, and for each other place that shows this error. No text may lose the cause, end
  up with two periods, or start a sentence in lowercase.
- The second finding drops "your settings are still there". Take it. The button's help still says that the launcher
  reopens with the settings, where that is the case.
- Where a rule, a test, a changelog draft or a reference picture quotes a sentence you change, change it too. The rules'
  meaning stays as it is.
- Then add the fix from question 1 with its code review, rerun the tests that quote the messages, and finish as you
  planned.

### Findings

1.

- **Location**: `crates/farhelm-helm/src/sessions.rs:1815` and `crates/farhelm-helm/src/sessions.rs:2219` — Session
  launcher refusal alert (standalone after an ordinary create loses its host answer; after `"Not launched. "` on a
  failed new-environment launch)
- **Before**:
  - `sessions.rs:1815`: `"the session may still start; check the session list before launching again"`
  - `sessions.rs:2219`: `"the host gave no usable answer to the launch"`
  - Composed via `{e:#}` on an ordinary create:
    `"the session may still start; check the session list before launching again: the host gave no usable answer to the launch: {transport_error}"`
  - Composed on a failed environment launch:
    `"Not launched. the host gave no usable answer to the launch: {transport_error}"`
- **After**:
  - Ordinary create alert:
    `"The session may still start. Check the session list before launching again. The host didn't confirm the launch: {transport_error}"`
    (avoid adding a second `: ` layer between the advice and the transport cause)
  - `CreateUnanswered` (`sessions.rs:2219`): `"The host didn't confirm the launch"` (composing as
    `"Not launched. The host didn't confirm the launch: {transport_error}"`)
- **Why**: Composed-string hygiene and AI phrasing — the standalone alert starts lowercase (`"the session..."`), chains
  clauses with a semicolon, stacks double colons
  (`...before launching again: the host gave no usable answer to the launch: ...`) with the first colon dangling
  awkwardly off `"before launching again"`, and puts a lowercase `"the"` right after `"Not launched. "` on environment
  launches.

2.

- **Location**: `crates/gui/farhelm-gui/src/notices.rs:92-93` — Window notice banner (`Notice::LaunchMayStillStart`,
  shown when the user moved on from a launch or restart whose host answer timed out or was lost)
- **Before**:
  `"The host didn't confirm that the session started, so it may still come up. Open the session launcher to see the details — your settings are still there."`
- **After**:
  `"The host didn't confirm that the session started, so it may still come up. Check the session list before trying again, or open the session launcher to see the details."`
- **Why**: Preserving real safety / double-launch risk — unlike its sibling `Notice::EnvironmentLaunchUnknown`
  (`"Check Hosts before trying again..."`) and the launcher's own alert, this notice never warns the user to check the
  session list first, and ending with `"— your settings are still there"` invites reopening the launcher and launching a
  second session (`"trying again"` also stays accurate for Restart with and Replace with, which share this notice).

3.

- **Location**: `crates/gui/farhelm-gui/src/main_view.rs:696-701` — Window notice banner `Open launcher` button tooltip
  for `Notice::ReplacementStarted`
- **Before**: `"Reopen the session launcher with your settings to see what happened"`
- **After**: `"Reopen the session launcher to see what happened"` (keep
  `"Reopen the session launcher with your settings to see what happened"` for
  `LaunchMayStillStart | EnvironmentLaunchUnknown`)
- **Why**: Surface accuracy and double-launch risk — `Notice::ReplacementStarted` deliberately drops
  `"your settings are still there"` because the replacement session already started; saying the button reopens the
  launcher `"with your settings"` nudges the user toward submitting a duplicate replacement.

4.

- **Location**: `crates/gui/farhelm-gui/src/launcher/request.rs:229` — Session launcher `Launch` button tooltip and
  refusal alert (after `"Not launched. "`) when a managed-checkout folder lookup fails
- **Before**:
  `"The checkout folder isn't ready. See the error by Folder, then change the name or choose the repository again."`
- **After**:
  `"The checkout folder isn't ready. See the error by Folder. Change the name or choose the repository again to retry."`
- **Why**: Surface accuracy and actionability — `"then change the name or choose the repository again"` implies that is
  always the next step, which doesn't fit when the error by **Folder** asks the user to configure a checkout folder, and
  adding `"to retry"` clarifies why choosing the same repository again helps.

5.

- **Location**: `crates/gui/farhelm-gui/src/launcher/view.rs:334` — Session launcher refusal alert (after
  `"Not launched. "`) when a launch waiting for its checkout folder is dropped by another preview
- **Before**:
  `"Farhelm had to look up the checkout folder again because the host connection, name or checkout settings changed. Check the folder and launch again."`
- **After**:
  `"Farhelm had to look up the checkout folder again because the host connection, session name, or checkout settings changed. Check the folder and launch again."`
- **Why**: Clarity — `"the host connection, name or checkout settings"` can be read as `"host name"` rather than the
  **Name** field (session name).

6.

- **Location**: `crates/gui/farhelm-gui/src/launcher/view.rs:327`,
  `crates/gui/farhelm-gui/src/launcher/view.rs:330-331`, and `crates/gui/farhelm-gui/src/launcher/view.rs:336` — Session
  launcher command-pane warning notices (`TEMPLATE_DROPPED`, `LAUNCH_CANCELED`, `TEMPLATE_AND_LAUNCH_DROPPED`)
- **Before**:
  - `"Template not applied, because you changed the setup."`
  - `"Launch canceled, because you changed the setup. Launch again when you're ready."`
  - `"Template not applied and launch canceled, because you changed the setup. Launch again when you're ready."`
- **After**:
  - `"Template not applied because you changed the setup."`
  - `"Launch canceled because you changed the setup. Launch again when you're ready."`
  - `"Template not applied and launch canceled because you changed the setup. Launch again when you're ready."`
- **Why**: Natural phrasing — the comma before restrictive `"because"` reads stiff and disagrees with sibling
  `"because"` messages in the launcher (`"Couldn't look up this model because..."`,
  `"Farhelm had to look up the checkout folder again because..."`).
