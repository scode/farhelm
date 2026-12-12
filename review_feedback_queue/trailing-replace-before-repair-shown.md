# A delayed template repair can make a greyed-out Replace act before the new launch is shown

Reviewed commit: b6913e8adcae70703f332af438f55d705cdc6c78

## TLDR

Clicking a greyed-out Replace button can delete the original session before you see the repaired launch.

## Details

Recorded in `highest`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `picker/p24`, log line 69, reviewed `b6913e8adcae70703f332af438f55d705cdc6c78`.

Location — `crates/gui/farhelm-gui/src/launcher/view.rs:2574-2576,3170-3194`

At f677bd92fbe8e8a2e05117c293808c31e9ce5f61 a saved Cursor launch is refused by launcher/request.rs:287 and retained by
launcher/view.rs:2098-2117. While its initial catalog read is out, a shortcut for an ordinary supported agent-only
template enters templates/dispatch.rs:451-469 and waits at launcher/view.rs:1093-1110. The catalog response :506-525
applies it via :1135-1169 and templates/apply.rs:546. The same Replace control stays in the footer.
components/button.rs:484-492,1124-1135 deliberately handles presses even when drawn refused. launcher/view.rs:2574-2576
captures only SourceConsent (stop_working and delete at :576-581,1376-1381) with unit offer. With an unchanged source,
prompt.rs:1238-1255 reuses the already shown snapshot even on keyboard redraw. The held destination evades the
default-folder check by design (:1423-1426,1443-1446). The press at :3182-3194,1459-1482 rebuilds from the live draft at
:1498-1523,1596-1635, with no check of the refusal shown or the template revision. A connected source, supported Guarded
replacement, unchanged registrations, no hook question and no other refusal suffice. Gate submission on presentation of
the newly valid offer and the applied template state, including a stale pointer handler. Preserve immediate explicit
choice-and-Enter behavior.

Check a focused refused Replace through a catalog answer before presentation. launcher/view.rs:1294-1334 evaluates
current eligibility and :1043-1058 clears earlier messages without invalidating source_frame.
launcher/view/choices.rs:78-92 only checks registration IDs. launcher/request.rs:790-801 uses the resulting current
create body plus captured guard. crates/farhelm-helm/src/sessions.rs:4811-4829,4843-4909,4932-4948,4972-4987,5039-5074
validates the override and matching source host, incarnation and folder, creates the replacement and calls
delete_session_with on the original. None compares presented launch eligibility. Concrete no-extra-confirmation route: a
running, otherwise ordinary non-container source, normal connected host, no remembered wrapper, Agent template selecting
only Bash. See crates/farhelm-proto/src/launcher.rs:189-197 for clearing model/effort and applying the shell default,
launch.rs:544 for no permission, crates/farhelm-helm/src/yolo_guard.rs:195-233 for the no-question assertion.
launcher/entry.rs:164-170 and templates/dispatch.rs:118-128 accept the shortcut with the launcher on top,
templates/dispatch_tests.rs:1369-1394 pins deferred application. A focused refused footer button takes fresh Enter or
Space at components/button.rs:1466, components/mod.rs:456-471. The unchanged custom ID list at
launcher/view/choices.rs:400-405 cannot prevent it. The launch goes directly to POST at
launcher/launch.rs:493-499,555-588. session_list/replace.rs:131-143 and session_list/delete.rs:87-95 give the running
source an unconditional guard. crates/farhelm-helm/src/sessions.rs:5316-5325 checks the retired container only, :5012
calls finish_replacement. Broader pre-existing same-version path: on an ordinary Agent source, Reset choices at
launcher/view.rs:3129-3145 and launcher/draft.rs:988-1002 can instead supply the missing-agent refusal
(launcher/request.rs:346-349), with a later deferred shortcut supplying the agent. The new Cursor refusal needs no
reset. The shortcut entry is crates/gui/farhelm-gui/src/templates.rs:220-239. templates/apply.rs:472-475,520-546 does
not hold the agent in Replace with. crates/farhelm-proto/src/launcher.rs:2247-2268 asserts shell-template eligibility
and removal of the old choices. A synchronous Enter on a choice is a separate gesture. The focused stable footer is
sufficient here. Include the template revision in the guard, since comparing only the delete guard would still permit
the different launch.

**tldr** — In Replace with, a template can finish changing Cursor to a supported agent just as you press the unavailable
Replace button for an explanation. Farhelm can send the replacement and delete the original session before showing the
repaired draft.

**basis** — CONTRACT/helm-connection.md:81-82,89-90 R-G9KB0 and R-XRNS6 ‘launches that retire a session act only on the
action and consent already shown’. crates/gui/farhelm-gui/src/prompt/CONTRACT.md:154-166,175-180 R-DT3YT, R-TS3VJ,
R-2TZ5M ‘A question or request that goes ahead uses the snapshot that admitted the press.’
CONTRACT/launcher-composer.md:396-401 R-ZVB57 ‘An incomplete attempt says why beside Launch, as does a refused Launch
press’. CONTRACT/templates-quick-launch.md:39-42,225-235 R-Y78T9 leaves Launch to the user.
CONTRACT/helm-connection.md:337-341 R-XRNS6 explicitly says ‘A launch that retires a session is Replace with.’
CONTRACT/sessions-lifecycle.md:128-129,535 R-2PHC8 ‘Replace with’s launch button confirms the delete’. Early input
R-5NHH8 cannot override the named guard R-YT23K (:87-90,333-341). R-NX2GG (:343-348) does not cover an accepted
irreversible request. CONTRACT/sessions-lifecycle.md:535-542 R-2PHC8 known gap concerns a source with more alive, not
the same source and a new offer. CONTRACT/sessions-delete.md:63-68 R-K3WPG removes state and terminates processes.
R-8TXJ4 and R-BJAP4 explicitly allow shell templates without agent options. CONTRACT/harness-shells.md:13-15,22-31
R-BJAP4 ‘Templates may pick either shell as their launch type’.

**bucket** — highest

**confidence** — confirmed

**caveats** — Source analysis only. Requires the asynchronous catalog answer and press before presentation. Source
identity and delete guard stay constant, but the shown action was unavailable. Existing launch snapshot weakness newly
exposed on Cursor repair. No claim of bypassing the YOLO gate. This is a narrow timing window, not automatic submission
on template completion alone. The shortcut is a deliberate edit. The separate press is on a control shown as unable to
submit. No runtime tests executed.

**possible cover** — Distinct from p12/badge7. No highlighted row, narrowing or search interaction. Same general class
of action presentation. R-XRNS6 specifically protects Replace with. No coverage searches.

**proposed drop** — false
