# A cloned Cursor session accepts a hidden template prompt that Enter can send to the replacement agent

Reviewed commit: b6913e8adcae70703f332af438f55d705cdc6c78

## TLDR

When cloning a Cursor session, Enter on a replacement agent can send a template’s first message without showing it.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `picker/p35`, log line 90, reviewed `b6913e8adcae70703f332af438f55d705cdc6c78`.

Location — `crates/gui/farhelm-gui/src/launcher/view.rs:2098-2117`

Source at b6913e8adcae70703f332af438f55d705cdc6c78, unchanged at f677bd92fbe8e8a2e05117c293808c31e9ce5f61. Paths below
relative to crates/gui/farhelm-gui/src unless qualified. launcher/draft.rs:555-557,626-656,668-697 starts a Clone with
the saved agent and no old initial prompt. A prompt-only template chosen by tl: (launcher/view/search.rs:568-574,
launcher/view.rs:1093-1111,1135-1163) reaches templates/apply.rs:107-117,268-322 with the selected harness.
crates/farhelm-proto/src/launcher.rs:916-920 requires an offered agent only for fields.agent. Its lines 1001-1021 reject
a supplied prompt on an incompatible selection but still admit it on Cursor because
crates/farhelm-proto/src/launch.rs:275-290 retains the prior capability. Formatting can also pass launcher.rs:538-551.
templates/apply.rs:201-238 installs the new prompt. launcher/view.rs:2098-2117 returns a summary without it
(launcher/recents.rs:373-407), skipping the preview, read-only explanation and Clear at 2133-2179.
launcher/request.rs:542-548 also considers it inactive. With a stable registry and complete draft,
components/radio_group.rs:584-592 and components/mod.rs:505-523 run the choice and main action synchronously.
launcher/view/choices.rs:120-132,455-482 and launcher/draft.rs:874-889 retain that prompt on the switch.
launcher/view.rs:1416-1419,1452-1483,1498-1512 and launcher/request.rs:542-548,707-723 now include it for a supported
agent in the same create, with no intervening presentation. Refuse the new initial prompt field atomically when the
resulting selection is retired, or show the escaped pending prompt and a Clear action.

Check prompt-only application to a Cursor clone separately from preservation of omitted prompts in
templates/apply_tests.rs:659-722. Additional checks establish that this is a producible template and that Enter uses the
button path. crates/farhelm-proto/src/launcher.rs:614-616,1586-1624 permits a prompt-only template. In the GUI,
templates/dispatch.rs:247-255,273-287,544-580 forwards that template to apply without a preview note.
launcher/request.rs:500-524 builds a selection even for Cursor. launcher/view/choices.rs:385-391 uses GenericContainer,
making radio false at components/radio_group.rs:643, so Enter chooses first. launcher/view_tests.rs:1347-1364 exercises
this order with an incomplete draft. For a complete ordinary Clone on an awake host,
launcher/view.rs:1586-1596,1614-1640 hands the built request to launch::start and closes the launcher on dispatch. The
tests were read only.

**tldr** — Apply a template that supplies a first message without choosing an agent while cloning a saved Cursor
session. The launcher gives no prompt preview or Clear control. Pressing Enter on an available agent can send that
message immediately, even if its formatting should have been spelled out.

**basis** — CONTRACT/templates.md:40-41,198-203 R-94924 “A template with an inapplicable field, or one changing a field
the launcher mode holds, is refused naming the field and applies nothing.” CONTRACT/session-creation.md:78-79,367-369
R-C4JRZ “A template prompt holding invisible formatting shows escaped and read-only until cleared”. A newly supplied
prompt is accepted against an existing selection where the launcher neither offers it nor considers it active.

**bucket** — other

**confidence** — confirmed

**caveats** — Source only. Requires a saved Cursor Agent launch, a deliberate template application and a launchable
replacement with no other question pending. A separate click to select the replacement first exposes the prompt. No
Cursor admission, unauthorized action, leaked data or loss of work established.

**possible cover** — R-VR614 and R-P62NG in CONTRACT/session-creation.md:76-85 support retaining drafts and using
templates on create. R-04NHW in crates/gui/farhelm-gui/src/templates/INTERNALS.md:99-100,478-480 addresses an omitted
prompt. R-YPHS5 in CONTRACT/launcher-composer.md:431-444 permits immediate Enter. None explicitly accepts assigning a
new prompt to a selected retired agent with no visible field. A partial template with no agent selected is a different
supported case.

**proposed drop** — false

## Triage note (Grok (old))

The `grok-build` plan (#5306) routed retired Grok (old) sessions and templates through the same retired-agent handling
as Cursor. During triage, check whether this finding applies to Grok (old) as well and widen the outcome if so.
