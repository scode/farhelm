# A message refused while the user fills in a form gets no return note until the form closes

Reviewed commit: 02b3bf76ef492f457419520344b99e66b521dd9c

## TLDR

While answering an agent question, the user can miss that a message came back, especially with the transcript scrolled
away.

## Details

Review messages-9/l2 at 02b3bf76ef492f457419520344b99e66b521dd9c (form visibility promise over placement introduced by
6a14eb78efda24869ad0080499f599da11513e97)

In crates/gui/farhelm-gui/src/direct_agent/view.rs:11068-74 the engaged form prevents put_back, which assigns a place at
6772-6797. At 11741-47 the note filters out every return without a place. A delayed refusal after opening a form with a
newer draft already occupying the editor will not update the note until the form is put away. R-A70GF requires the note
below an open form. tests/questions.rs:2910,2939 refuses before opening, so misses this order. Account for pending
returns while the form is engaged without claiming the editor has been restored, or place history-bound ones
immediately. Check both orders in the form test. Additional source verification: direct_agent/view.rs:3901-04 and
outbox.rs:370-74 change the state without assigning a place. view/question_dock.rs:545-554 only shrinks a busy form if
not engaged. The user can open an optional form after submission, before the reply, or send while it is minimized and
reopen it. The supervisor flushes public events before a private refusal
(crates/farhelm-supervisor/src/service/direct_stream.rs:251-65). The separate missing-file reminder at view.rs:12063 is
independent at tip. This finding concerns the return note. Synthesis: distinct from codex-5 l5. That gap ends on
delivery of the private refusal. Here the refusal has arrived, so outbox.rs:84-90,104-110,370-374 and view.rs:1581-1587
protect the unplaced text on quit via drafts.rs:1035-1042. The missing information is the pinned note while answering.
The form can already be optional and minimized per R-YC4WY, so its opening does not depend on a new question arriving
during the send.

Suggested bucket: other, temporary missing explanation, message retained. Confidence: confirmed by static analysis of
the optional form and independent reply paths. Static analysis only.

Possible coverage: R-A70GF
