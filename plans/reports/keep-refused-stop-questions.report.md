### What this was about

A confirmation could disappear when Farhelm couldn't start Stop, Suspend or Stop and suspend. If the session had
scrolled out of view or a filter hid it, the only explanation could disappear with it. The question in the middle of the
window now stays open and explains what prevented the request.

### Things you should know

The user can cancel immediately. Retrying takes a fresh press after the explanation appears and keeps the original
session and safeguards. This also applies to the extra Stop and suspend choice for containers and to Suspend after a
partial failure. Once Farhelm sends the request, the question closes. Any later failure appears on the session so the
same confirmation cannot repeat work.

Stop now checks the original host even when the row is hidden. It explains if deletion is underway or needs another try
in Hosts, even when another operation also has the session busy. Questions beside a row or header button still close on
confirmation. When Stop asks and what it warns about are unchanged.

### Open questions and possible follow-ups

None.

### PRs

- [#7066 Keep Stop and Suspend dialogs open on a refused start](https://github.com/scode/farhelm/pull/7066/changes)

### Checks run, reused and skipped

All 446 selected GUI tests passed on the final tree in recorded Linux run `446a4d4e-8881-4178-a933-4c82c4724d8e`. The
selection covered prompts, session actions, headers and bulk actions with
`cargo nextest run --locked -p farhelm-gui --lib -E 'test(/session_list::environment_tests|session_pane::header_tests|session_pane::environment_tests|session_list::bulk_tests|session_list::bulk_environment_tests|session_list::lifecycle_tests|prompt_tests::/)'`.
The same selection first failed to build in `a8867988-7b1e-4dc2-a0b0-daad796b1e00`. Adding an explicit argument type
fixed it. A later run (`fd42c60d-f1e8-4f8c-9d48-6b54acf8360d`) exposed a test that expected both session messages to
store the action prefix the same way. The corrected assertion passed alone
(`cargo nextest run -p farhelm-gui --lib invalid_stop_routes_leave_a_reason`, run
`1d131869-97c7-4cae-90d6-85e4dfa8cd82`) and in the final run.

Formatting, diff, agent instructions, changelog and test-delay checks passed. The spec checker found no errors and 371
warnings across the repository. No earlier test results were needed. Skipped the full suite and screenshot refresh
because the change concerns GUI dispatch and refusal handling and leaves the screenshot scenes unchanged.

### Review outcome

Opus high prompted additional coverage for disabled answers during deletion and requests that cannot be sent. Scope
review found no unnecessary mechanisms. The full spec review found no behavior issues. Two comments were corrected and
verified locally. Antigravity's Gemini 4 Neon High review caught repeated action names in two failure messages. Both
were shortened and checked locally with the updated tests.
