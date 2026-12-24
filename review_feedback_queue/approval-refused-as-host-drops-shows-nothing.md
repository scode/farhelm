# An Always allow or Tunnel and open refused because the host just disconnected is reported nowhere

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The user presses Always allow (or Tunnel and open) at the moment the asking host's connection drops or is replaced.
Farhelm refuses the answer and does nothing, but the card disappears with no message, exactly as it does after a
successful answer. After Always allow the user believes the host may now run commands without asking; after Tunnel and
open they wait for a page that never opens.

## Details

Bucket: `other`. A rare race. Nothing is granted or lost, but the user is left believing that the answer worked.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-approvals-1/f2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-FBNMB covers only the 410 race and its notice, not this 409. The "Rare, self-correcting
glitches" filter may apply, since a safe failure whose message is lost fits it. It was not used because the card
vanishes exactly as after success, which is close to the filter's "success reported for an operation that failed"
exclusion.

Location: `crates/gui/farhelm-gui/src/approvals/answers.rs:199`

answer_approval refuses an Always allow whose origin is not live with 409 and ORIGIN_GONE_REFUSAL
(crates/farhelm-helm/src/approvals.rs, the origin_is_live check in the AlwaysAllow arm, about 890-895; text at 86-87).
Tunnel and open folds the same origin_is_live check into 'eligible' and answers 409 'this request cannot open through a
tunnel' (same file, TunnelAndOpen arm). The same lost connection ends the waiting request (ask loop, about 566-578),
which drops the entry and pushes its removal. In the GUI, settle() posts a notice only for status 410 and otherwise
leaves the refusal on OpKey::approval(id) (answers.rs:199-207; module docs 16-20); tunnel.rs's send() uses the same
settle(). The only shipped reader of that failure is Region::card (region.rs:305-326), and Region::render calls it only
for model::selected(&waiting, ..), a request still in the list. When the request has left, render draws the late notice
and other requests' cards only, and Region::observe clears its own refusal too. operations.rs:1030-1032 says the same: a
key whose subject is gone keeps its entry and 'nothing draws it'. answers_tests.rs
a_refusal_racing_the_requests_removal_is_not_a_late_answer (about 299-329) pins no notice and a failure kept on the key;
it does not notice that nothing shows it. Not posting the late notice is right, since its Always-allow form says the
setting may be on; the gap is that nothing replaces it. R-0GZCQ: 'Every failed operation surfaces a concrete, actionable
error in the client'; its list of silent exceptions has no approval answers. Verify: region test with one waiting
request, press Always allow, push its removal, reply 409, and look for the refusal text in the frame. Fix: when a
non-410 refusal settles and the request no longer waits, post a notice with the refusal's words (or a fixed 'did not
take effect; nothing was changed'). Reviewer's bucket suggestion: other. Rare race; nothing is granted or lost, but the
user is left with a wrong belief. Confidence: confirmed by source; not executed. Possible cover: R-FBNMB covers only the
410 case and its notice, not this 409.

R-J5RH7 (CONTRACT/agent-cli-approvals.md) also says "When turning the setting on fails, the card stays up with the
reason", and `answer_approval`'s docs say a 409 for a dead connection means "the card keeps waiting with the reason".
Neither can hold for this refusal, because the same dead connection ends the wait within the ask loop's next check. The
rule should name this case and say where its reason shows.
