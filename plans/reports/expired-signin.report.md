## What this was about

An SSH password or code question could disappear after two minutes, sending the last characters and Enter to the
terminal behind it. No actual password disclosure was reported. You chose to keep expired questions open until
dismissed, with the same deadline.

## Things you should know

The question clears the answer and stops accepting input. The keyboard stays on the notice, so finishing the password
and pressing Enter there cannot send it to a terminal or answer a different host. Escape or Dismiss closes the notice.
Add host and the address editor keep the draft so you can try again.

The helm reports expiry as it removes the question. That lets the window distinguish a timeout from a successful answer
even if the clock changes or a reply is still on its way. Only the connection between the window and its embedded helm
changed. Remote supervisors need no update for this. Security key and browser notices still close when SSH stops
waiting.

## Open questions and possible follow-ups

No decision needed. The Manage hosts guide mentions the two-minute limit. I'd explain dismissal and retry there at the
next docs refresh because the docs flow owns guide changes.

## PRs

- [#6916](https://github.com/scode/farhelm/pull/6916/changes) keeps expired SSH questions open until dismissed.

## Checks run, reused and skipped

On Ubuntu x86-64, 775 tests passed at df071cf0 in run `2daec345-fef4-41a5-a846-ccbce4a35875` with
`cargo nextest run --locked -p farhelm-gui -p farhelm-helm -p farhelm-helm-client -p farhelm-proto --lib -E 'test(/^sign_in::/) | test(/^hosts::/) | test(/^layers_tests::/) | test(/^store_tests::/) | test(/^ssh_sign_in::/) | test(/^ui_channel::/) | test(/^collections::/) | test(/^channel::/)'`.
They cover timeout during typing, terminal input and focus return, a late refusal, a successful answer, mixed removals,
clearing the answer, and editing and retrying after dismissal.

The first implementation used the displayed time. I discarded it and its test results because a clock adjustment could
misidentify a timeout. One build of that version failed to compile in the reply handler (run
`a1e4cf07-ded3-4dd5-bd84-e0b771ff0a48`). With the helm reporting expiry, all 775 passed at 2ff8678f (run
`a02d1680-f3a6-4589-97ee-27d2556827bf`). A new retry check then tried to click a field outside the visible area (run
`505498f1-4b4a-4b2e-85f8-49db3905baba`). Using Tab to reach the field, it passed in isolation with
`cargo nextest run --locked -p farhelm-gui --lib -E 'test(=hosts::add::tests::expired_add_question_keeps_the_draft)'`
(`45fc49eb-8513-4fdd-a3ef-0158e2508065`) and in the final selection.

After the wording review, 579 sign-in, host and layer tests passed at f9b58ef7 (run
`ec9d382f-baac-47ca-940f-d37cf6d89738`, same command limited to farhelm-gui and the first three filters). I reused the
remaining results because only prompt wording and the archive link changed. The test delay checker hit its time limit
once and passed on retry.

Rust and Markdown formatting for the changes, the appended archive entry, changelog, instruction links, test delay
rationales and spec structure passed. The spec checker reported 386 existing warnings. No reference scene shows the
expired question. The tests used a stand-in SSH process and simulated window input, including the Mac click rule on
Linux. No real passwords, live host or Mac desktop were needed.

## Review gate

Opus High identified the timing and focus races. After the change to use the helm's decision, the second review found no
correctness defect. I switched to the shared focus indicator and tested editing and retrying after dismissal. Gemini 4
Neon High suggested clearer retry instructions and button help. Applied all four suggestions, spelling out that Add
keeps the destination and alias so the message cannot suggest it keeps the password. Spec review deferred to landing
(#6855).
