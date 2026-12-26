### What this was about

When a program held a lock on an installed version of Farhelm on a Mac, uninstall said the suggested command would
identify the program to quit. The list can also include programs keeping sessions alive. Quitting one could end live
work and leave uninstall blocked.

### Things you should know

As agreed in triage, the message and guide warn against quitting a program just because it appears in the list. They
suggest quitting Farhelm Desktop and stopping Farhelm commands you started before trying again. The lock check, exit
status and removal steps are unchanged. When the path is unsafe to paste, the message still gives only the path in place
of the command.

### Open questions and possible follow-ups

None.

### PRs

- [#6882](https://github.com/scode/farhelm/pull/6882/changes) qualifies the Mac uninstall process list.

### Checks run, reused and skipped

- Both refusal tests passed on Linux x86-64. A temporary Mac layout with a held lock exercised the warning, path quoting
  and fallback, and the notice after stopping a test supervisor. This checks the wording. Native Mac file behavior and
  actual `lsof` output were not tested because neither detection nor file handling changed.
- Recorded `cargo nextest run --locked -p farhelm --bin farhelm` with four slots and no retries, selecting
  `a_version_in_use_refuses_naming_it_and_removes_nothing` and
  `a_refusal_after_the_stop_says_the_supervisor_was_stopped`. Runs 0560e88c-7c4f-43a9-a515-622999fea5e5 and
  9eb196da-0711-477d-9d46-1eb1ea402adc covered earlier wording. Run 12002220-9a18-4aed-a6cf-cc7270e2e064 covered the
  final wording. Interrupted attempts at the uninstall suite, two targeted runs and a lint run returned no results. No
  recorder IDs were available for those attempts.
- Rust formatting, Markdown formatting on the edited documents and archived entry, whitespace, instruction, spec
  structure, test delay and changelog checks passed with existing warnings. Reused CLI Clippy at 7ee05136 because only
  message and test literals and the archive link changed afterwards.

### Review gate

Opus High recommended concrete recovery steps and clarifying that another program can hold the lock. Gemini 4 Neon High
suggested plainer language for the lock and a shorter warning. Both reviews' changes are in the draft. Spec review
deferred to landing (#6855).
