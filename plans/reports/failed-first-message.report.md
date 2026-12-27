### What this was about

The launcher closes when the host accepts a session. If the agent then failed to start, the first message could vanish
with the launcher. The decision was to let users copy it even without an editor or a conversation to resume.

### Things you should know

Copy first message works on the failed session, even if its host has since gone offline. The desktop keeps the original
text until you quit or the desktop session resets. It never sends that copy automatically.

An integrated agent can report a read, a definite loss or an uncertain handoff. Farhelm releases the copy on a confirmed
read. If a new environment starts but Farhelm can't identify its session, the launcher keeps the draft and warns you to
check the session list before launching again.

### Open questions and possible follow-ups

For terminal agents, even a launch error can come from a program that ran. I kept delivery uncertain because the host
doesn't say whether the agent read its arguments. After an exit without a captured conversation, Farhelm says the first
message may have reached the agent and asks you to check before sending it again. A normal exit with a resumable
conversation hides that warning. Otherwise you can see it even after a successful session. I kept Copy available there
because the same exit can follow a failed start. More precision would need new host evidence outside this plan.

### PRs

- [#6968](https://github.com/scode/farhelm/pull/6968/changes) keeps the first message available after a failed start.

### Checks run, reused and skipped

- On Linux, `cargo nextest run --locked -p farhelm-gui -E 'test(/first_message|launch_tests::|card_tests::|drafts::/)'`
  passed 118 tests on 1603fac2 (ff7d7e6a-65a8-4632-aac7-5bc5a5753710).
- After review,
  `cargo nextest run --locked -p farhelm-gui -E 'test(/launcher::|direct_agent::|session_pane::|drafts::|templates::|notices::/)'`
  passed 3,077 tests on the tree in 4a56171a (07a4e981-4c81-4398-914d-ce81569d267e). Both runs used four slots and no
  retries. They used simulated hosts, so they cover desktop recovery and absence of replay without a live agent.
- `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings` failed on an unnecessary clone in an existing test
  for agent action notes. The same line is on main. I left it alone because it exercises unrelated commands. Adding
  `-W clippy::cloned-ref-to-slice-refs` gave the same error. With `--force-warn` for that lint the check finished with
  only that warning.
- After the wording changes,
  `cargo nextest run --locked -p farhelm-gui -E 'test(/first_message|environment_launch_tests::|main_view_tests::|card_tests::|ended_draft/)'`
  passed 101 tests on 0f3ede10 (c5886794-bf07-4cb1-a861-5ef75a0b86e1), also with four slots and no retries.
- Formatting, changelog, instruction, test delay and spec checks passed with 384 existing spec warnings. I reused the
  broader suite from 4a56171a for unchanged behavior. Only the archive link, wording, tooltip selection and a text
  assertion changed. No existing screenshot scene submits a first message and then fails to start, so I skipped
  screenshot tests.

### Review gate

Opus High found warnings after normal exits and during a restart, and gaps when a host went offline or the new
environment's session couldn't be read. I corrected these locally and added regression tests. Gemini 4 Neon High
suggested clearer recovery instructions and tooltips. I applied all four suggestions. Spec review deferred to landing
(#6855).

### Landing

If the host confirms creation but Farhelm can't identify the session, the session launcher now offers Copy first
message. You can still find the copy in New after closing or editing the returned form. This covers a failed lookup
after a sandbox or container starts and a replacement that starts but leaves the old session behind. Check the session
list before trying again. The message may already have reached the agent.

The full landing review caught that copying from the draft could give you the visible spelling of a hidden character.
Copy now uses the original submission. Each saved message gets its own button, even after repeated launches from the
same form.

An agent with permission can start another session in the same environment before the desktop reads the list. The two
sessions can have the same timestamp, the clock can go backwards or the original can already be gone. The desktop uses
the supervisor's creation order to identify the first session. If the list is incomplete or the first session can't be
identified, the copy stays in the launcher. I corrected the assumption that there would always be exactly one session
and made sure launcher reviews include the rules for that list.

I applied the wording review's corrections to the replacement notice, recovery instructions and labels for multiple
copies. The Started notice remains specific to New and Clone, including quick launch.

The same round covers confirmation before deleting an interrupted session (#6969). Copy works independently of that
question and of the batch replacement retry check already on main. The review instructions, council records, sign-in and
file transfer clarifications, template and switcher notes and queue edits did not change recovery. I kept both sets of
entries in the shared records.

Independent follow-up reviews covered the recovery changes. I also documented how the supervisor numbers the first
session so the desktop can still recognize it after the session list changes.

I ran the following on the aarch64 Linux test worker through the recorder with four slots and no retries. The combined
selection covers both plans and the interactions between the launcher, list, drafts and session pane.

- `cargo nextest run --locked -p farhelm-gui --lib` with
  `-E 'test(/^(session_list|session_pane|launcher|drafts)::|first_message/)'` passed 2,421 tests at `1166a66f`
  (`cef696da-3779-4b51-9599-b11c69a0e5a9`), 2,423 at `948c49dc` (`7f68bd14-7cec-4372-bbef-53aa7ea96618`), 2,424 at
  `0bffbfeb` (`3abeeb57-5297-4a5c-b404-0ab1c225fa65`) and 2,425 at `182a88c0` (`3c6b1a86-2143-4212-8ee7-22bb2e85d81c`).
  No runtime skips.
- During the repairs, the same command with
  `-E 'test(/a_failed_session_read|a_huge_title_leaves_an_environment|interrupted|first_message/)'` passed 33 tests
  (`8288991d-200c-4931-b0bd-bb08434313bb`).

I reused the 2,425-test run at `182a88c0` for unchanged code after documentation and queue updates. Rust formatting,
test delay, instruction, changelog, whitespace and structural spec checks passed. The spec checker reported 384
warnings. The first Markdown check found a wrapping issue in the parity guide and differences in the triage archive. I
corrected the guide and checked the two appended entries against dprint separately because reformatting the whole
archive would rewrite unrelated history. Other changed Markdown passed.

I skipped the wider suite and live agents because the behavior under test is in the desktop and the tests supply the
host replies. No reference screenshot shows either recovery state or the new question. I didn't repeat the full lint run
given the pre-existing unnecessary clone in a test for agent action notes. CI runs on request.
