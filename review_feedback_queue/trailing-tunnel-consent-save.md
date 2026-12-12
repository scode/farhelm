# Allow tunnels closes before the consent save succeeds

Reviewed commit: dc85cbfa94dfcf70f84d07ac64f0e30f84d6358f

## TLDR

The tunnel question closes before Allow is saved, so a failed save leaves no way to retry in the dialog. The tunnel and
prompt rules disagree about when to close.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `link/l48`, log line 143, reviewed `dc85cbfa94dfcf70f84d07ac64f0e30f84d6358f`.

Location — `crates/gui/farhelm-gui/src/direct_agent/links.rs:768-771`

Reviewed commit: dc85cbfa94dfcf70f84d07ac64f0e30f84d6358f checked at f677bd92fbe8e8a2e05117c293808c31e9ce5f61.

TLDR: If the Mac cannot save your first Allow tunnels choice, the warning has already disappeared. The error appears
over the transcript and you have to start over from the link to retry.

Details: In crates/gui/farhelm-gui/src the new transcript entry direct_agent/links.rs:768-771 reaches
terminal/tunnels.rs:405-425. The question “Allow tunnels from remote sessions?” (:764-785) uses prompt::ask.
prompt.rs:1462-1493 selects Action::Once, and :872-881 closes it before the action runs. But the action is a fallible
preferences write: terminal/tunnels.rs:677-708 reports a refusal or a preferences-key conflict and :712-719 sends the
error to Tunnels::say rather than returning it to the question. The same user can stay in the same session throughout.

R-GYPW2 prompt/CONTRACT.md:359-363 requires “failure shows the reason inside it and arms the answers again”.

R-VMEW7 :376-381 requires focus on the pressed answer during the attempt.

R-0GZCQ CONTRACT/global.md:51-52,223-233 excludes silent exceptions for this save. Use a centered prompt with
keeps_focus_on_empty_click and ask_fallible (prompt.rs:1556-1578, R-X70QV prompt/CONTRACT.md:407-411) until the
preferences save settles. Leave the subsequent open failure in the tunnel notice under R-14Z7Z.

Check one refused save, a retry with the same URL, and no open on refusal.

Bucket other.

Confidence confirmed by source for close before save and no retry in the question. No execution. No consent bypass or
data loss. Distinct from l37: requires only one Allow with a failed save, no duplicate prompt or subsequent click.

possible_cover: inherited terminal flow, terminal/attached/tests.rs:6502-6529 expects a busy notice on a second Allow.
proposed_drop: false. Basis: no explicit exception in R-GYPW2 or R-Z0J91 (CONTRACT/open-url-and-tunnels.md:284-288) for
closing before permission is saved. The single-save failure path is in crates/farhelm-helm/src/lib.rs:797,
preferences.rs:271-285,301-305,341-343 (a preference store write error becomes an HTTP error),
crates/gui/farhelm-gui/src/operations.rs:655 and terminal/tunnels.rs:689-695,715-718. No concurrent user action needed.
prompt/CONTRACT.md:423-430 R-PT006 permits losing the question on reset or subject loss because the action cannot then
be tracked. This case has a response in the same live session. prompt.rs:36-48 explicitly contrasts the settings save
prerequisite for a YOLO answer with ordinary one-shot answers. The new direct_agent/tests.rs:2801-2901 checks successful
persistence, :2904-2953 checks a refusal after existing consent. Neither checks the first save failing. Confirmed the
relevant implementation files unchanged at tip. The shared renderer predates this patch, the new ACP caller uses it for
a fallible change in consent. Revision after checking the changed R-CJBKS detail: treat this as a confirmed contract
conflict over retry behavior. crates/gui/farhelm-gui/src/approvals/INTERNALS.md:109-115 explicitly says “The warning's
Allow closes it before the consent save comes back” and now includes the transcript among the sources. This explains how
the claim outlives the warning. It does not explain why the failed preference save should be exempt from
prompt/CONTRACT.md:361-363 R-GYPW2 requiring a reason and retry within the question.

possible_cover additionally includes that exact close-first text. The implementation follows it.

R-0GZCQ alone does not determine the retry UI because the refusal is reported over the transcript. Reconcile the rules
before changing shared behavior. If the early close is intentional, explicitly scope and justify it as an exception and
test the single-save refusal on the ACP path. Otherwise use the fallible prompt as described above. No proposed drop. No
change to priority or source-only status.
