## What this was about

One mistaken click in Trash could permanently erase the only copy of work you hadn't committed or pushed. You asked to
name the checkout, explain the loss and start on Cancel.

## Things you should know

Delete and Retry now ask directly below the checkout, so the name and warning stay with the row even in a long list.
Focus starts on Cancel. Enter on Cancel and Escape both keep the checkout. Confirming leaves Trash open. A refresh can't
switch the request to a new row, and reconnecting the host invalidates the old confirmation.

Delete all still starts on Delete permanently and closes Trash on submission, even for a single checkout.

## Open questions and possible follow-ups

The bell's Retry now still immediately retries a cleanup that already failed. It requires a current failure on that
host. The decision covered Trash rows and kept the notice actions on their existing path. I'd consider asking there too
for consistency, since a retry can still erase files.

The session list guide still says a row deletes without asking. The next docs refresh should correct that line. Website
guide edits are reserved for the docs flow.

## PRs

- [#6897](https://github.com/scode/farhelm/pull/6897/changes) asks before deleting a checkout from its Trash row.

## Checks run, reused and skipped

On Ubuntu x86-64, `cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^(trash::|rail_notices::tests::)/)'` passed
all 107 tests at 19cde2f4 (run `fca1b643-f737-46e0-80dc-35e6e95972c4`). The new scrolling test initially failed because
the helper missed focus after the last Tab (run `78e4dd81-4848-401f-8937-679ce6f8837e`). It passed alone after the fix
(run `311dca89-e91b-4ebd-8c3f-f41e2e6bec32`) and in the combined run.
`python3 scripts/check-gui-goldens.py --scene '*trash*'` matched existing screenshots at 4a056e2d (run
`2cfe7eb0-d3a5-4caa-927d-a8db4ba5a69e`). The new question's visibility is covered by the scrolling test. Reused those
checks for unchanged behavior. After the screenshots, only tests, comments, Markdown and one refusal message changed.
After the combined run, only the archive link and that refusal changed. The test
`a_rows_answer_uses_the_latest_completed_listing` passed again at de47fadb with the final message (run
`5acbb4de-c7ac-4d59-a7ae-546d03e7ac85`). Formatting of Rust, changed Markdown and the new archive entry, test delay
rationales, changelog, instruction links and spec structure passed. The spec warnings concern unrelated rules and
references. Skipped filesystem deletion tests because the request and host cleanup are unchanged.

## Review gate

Opus High caught the risk of scrolling the warning out of view and a needless refusal during routine refreshes. Both are
fixed and covered. Gemini 4 Neon High suggested clearer wording when a checkout changes while the question is open.
Applied and retested. Spec review deferred to landing (#6855) under the approved plan.
