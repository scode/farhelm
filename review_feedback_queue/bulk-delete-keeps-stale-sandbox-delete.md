# An open Delete question still destroys the whole sandbox after the sandbox has reconnected

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A laptop wakes up and its sandboxes are still reconnecting. The user marks one finished session in each of several
places and presses Delete. For the sandbox session the question warns that Farhelm can't reach the sandbox to delete
just this session, so the entire sandbox will go.

A few seconds later the sandbox is connected, and the list behind the question shows it. The question still says that
Farhelm can't reach it. A user who confirms loses the sandbox's other sessions, files and unpushed changes, although by
then Farhelm could have deleted the one marked session. Cancelling and pressing Delete again would give that much
smaller Delete, and nothing says so.

The question about a single session does the same. If it was opened while the sandbox was reconnecting, it keeps saying
that Farhelm can't reach the sandbox and keeps offering only to delete all of it.

## Details

When the question opens, each marked session gets either its own Delete or the Delete of its whole environment. It is
the whole one when the host's listed state is anything but connected
(`crates/gui/farhelm-gui/src/session_list/environment_delete.rs`, about lines 120-130). `reconciled`
(`crates/gui/farhelm-gui/src/session_list/bulk.rs:836-868`) rewords the open question when sessions change, but passes
the environment part back in as it was first drawn. So statuses and tabs are refreshed, and the claim that the sandbox
can't be reached is not. `confirm_bulk` (lines 1146-1163) checks only marks and visibility, and the Delete is sent "with
no check of the environment's phase". The helm's `delete_whole_environment`
(`crates/farhelm-helm/src/sessions/sandbox.rs`, about line 511) does not refuse a sandbox that is connected again.

A single session's question is frozen in the same way and is never reworded. `ask_about_row`
(`crates/gui/farhelm-gui/src/session_list/menu.rs:648-692`) keeps nothing with which the open question could be changed,
and the only callers that reword a question are the two for marked sessions (`bulk.rs:1499` and `:1519`,
`bulk_environment.rs:738`). The answer carries the choice made when the question was asked, and sending it checks only
whether the environment is already being deleted (`environment_delete.rs:228-243`).

How to verify: open the bulk question in a test over a session whose host is reconnecting, push the host as connected,
and confirm. The request is still the whole Delete.

Fix: when a listed environment connects while the question is open, change that row to the Delete of the session alone.
That only narrows what is destroyed, and a reworded question already demands a fresh answer. Do the same for the single
session's question. If the frozen choice has to stay, withdraw the question and say that the sandbox is reachable again.

Possible cover: R-F6ZZ7 and R-FMMJV tie the whole Delete to an environment the helm "could not ask when the question
opened". That states the freeze and gives no reason for it. The comment on the test
`a_reword_keeps_the_lane_the_question_was_asked_in` (`crates/gui/farhelm-gui/src/session_list/bulk_tests.rs`) does give
one: the answer may authorize only the consequence the question drew. That rules out changing the Delete behind the
user's back. It does not explain leaving a false statement on screen, and rewording the row visibly before a fresh
answer respects it. The test itself covers a sandbox that is suspended while the question is open, and not one that
reconnects. `reconnecting-environment-delete-gives-wrong-advice.md` is about the advice in the single session's question
while the sandbox is still reconnecting. Choosing better words when the question opens would not help here, because the
open question would still go stale.

Suggested bucket: highest, because it is unclear whether the consent holds. The question does say that everything goes,
and it starts on Cancel, but the reason it gives is no longer true when the user answers. If the disclosure is judged
enough, this is high. Confidence: confirmed from source.

From the whole-product user-experience review at the reviewed commit. Everything here comes from reading the source, the
tests and the rules. Nothing was built or run. The behavior is the same on `main` at `f3cacd97a`.
