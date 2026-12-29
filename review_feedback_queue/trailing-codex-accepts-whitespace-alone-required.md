# Codex accepts whitespace alone as a required free-text answer

Reviewed commit: 4202cc9c28b46500c00eb1f7758f80980186f53e

## TLDR

A user can submit a required Codex text question with only spaces. Farhelm treats the question as answered.

## Details

Review codex-8/l2 at 4202cc9c28b46500c00eb1f7758f80980186f53e

Static trace at range end. crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:2153-2154 R-FW5K0 requires nonblank
free text. crates/farhelm-supervisor/src/direct_agent/codex/requests/forms.rs:120-147 gives standalone text only a
one-character minimum. crates/gui/farhelm-gui/src/direct_agent/question.rs:433-442,491-493 preserves spaces and uses the
shared checks. crates/farhelm-proto/src/direct_agent/question.rs:665-685,763-785 rejects blank choice alternatives but
counts standalone whitespace as characters. forms.rs:160-186 forwards the same string after that check, via
codex/requests.rs:406. Apply a shared nonblank check to consequential text answers at field and submission time while
preserving ordinary ACP semantics and nonblank text verbatim. Cover both text and write-in fields. Synthesis:
crates/farhelm-proto/src/direct_agent/question/tests.rs:164-193 tests defaults, required fields and valid reattachment.
Lines 196-233 reject whitespace for a choice write-in only. Neither checks the standalone text value sent by Codex, so
those tests can pass despite this omission.

Suggested bucket: other, explicit submission still required and impact limited to an invalid response. Confidence:
confirmed by source only.

Possible coverage: none
