# "Don't ask again on this host" leaves the batch's other YOLO questions open

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

After a host reboot a user marks eight ended sessions that ran without approvals and can't be resumed, and presses
Restart/Replace. The host is set to ask before such launches, so a large red question appears under each of the eight
rows. The user answers the first with "Start, and don't ask again on this host".

Only that one session starts. The other seven questions stay open and still say that the host asks before every such
launch, which is no longer true. Each has to be found by scrolling and answered separately, and until then that session
can't be stopped, replaced, deleted or renamed. The marks are gone and nothing says how many questions are left, so a
user who scrolls no further believes that all eight were started.

## Details

The batch sends each Replace without consent. A refusal asks on its own row, and the host's queue moves on. The test
`a_yolo_refusal_asks_on_its_row_and_the_queue_moves_on`
(`crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs:1041`) pins this. `replace_yolo::ask`
(`crates/gui/farhelm-gui/src/session_list/replace_yolo.rs`, about line 189) stores one question per session. The
permanent answer runs `stop_asking_then_launch` (`crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs:661`), which
saves the host's setting and then settles only its own launch. Nothing in `replace_yolo.rs` watches that setting or
revisits the host's other questions. The sentence saying that the host asks is fixed when each question is built.

A question scrolls its row into view only if the user has pressed nothing since the batch started, and one whose row is
hidden by a filter waits there unseen, as the module's own note says.

How to verify: in a test with two marked YOLO sessions on one host, have both refused and give the permanent answer on
the first. The second question is still open.

Fix: for a batch, ask one question per host that names the sessions it covers. The smaller fix is to let a successful
permanent answer send the host's other waiting Replaces with consent.

Possible cover: R-E517W says that a marked Replace's question asks on its row, and R-W3WBW says that the permanent
answer sets the host and retries. Neither says what happens to other questions already open. The queue item
`hidden-row-yolo-question-disables-header.md` is about one hidden question that disables the open session's header, and
its fix would not remove this.

Suggested bucket: other. It needs several YOLO sessions that can't resume on one host, and nothing is lost. One of the
three reviewers who found it suggested high, because the answer contradicts its own words in the recovery after a
reboot. Confidence: confirmed from source.

From the whole-product user-experience review at the reviewed commit. Everything here comes from reading the source, the
tests and the rules. Nothing was built or run. The behavior is the same on `main` at `f3cacd97a`.
