# Fake ACP agent can discard a form response while a nested prompt is running

Reviewed commit: 66f4bfc9cdba803844c6c5cc1ec92d30e9db4202

## TLDR

A client can answer the fake agent correctly yet the test hangs waiting for the outer turn to finish.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `questions-3/l16` at `crates/farhelm-fixtures/src/fake_acp.rs:742`.

crates/farhelm-fixtures/src/fake_acp.rs:63-72 explicitly includes forms in default nested turns. At :714-746 a second
prompt received before the answer calls handle, which enters the nested turn synchronously (:460-471,489-505). While the
inner turn waits, e.g. in await_path (:750-768), an answer to the outer form is consumed and passed to handle. Its
methodless response branch at :473 silently returns Ok. receive (:289-313) has no per-request holding area. When the
inner turn finishes, the outer loop still awaits an answer it has already read. Keep replies for outstanding outer
requests until their own waits resume. Check the nested-turn test at crates/farhelm-fixtures/tests/fake_acp.rs:374 with
the outer response arriving before the inner turn ends. R-S4ME6 allows a prompt already taken for delivery to overlap a
new request.

Suggested bucket: other, fixture reliability only.

Confidence: confirmed from source for the documented default nested mode. No execution.

Possible cover: --prompt-mid-turn intentionally ends the outer prompt but is not the default.

Proposed drop: none
