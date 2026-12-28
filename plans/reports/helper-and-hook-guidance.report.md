### What this was about

The manual said Farhelm would refuse a request to start a session with a template that asks for a new checkout. In fact,
a folder supplied later can put the session in the same files you are editing. You chose to keep that behavior and
correct the manual and the product rule.

### Things you should know

For example, if the review template asks for a checkout, `farhelm spawn --template review --cwd ~/src/api` starts the
session in the existing folder on this host. A second template naming that folder has the same effect. Either way the
new session can edit shared files. When approval is required, the approval dialog shows the final folder without a
separate warning. Automatic launches skip that dialog.

Without a folder override, spawn refuses the checkout request. Use `farhelm agent create` to get a new checkout. Spawn
still refuses any template that sets a host, sandbox or container, even with a folder override. Launch and approval
behavior are unchanged.

The manual also clarifies what cloning copies. For a session on a local or remote host the folder defaults to the same
path on the destination host. A copy of a sandbox or container session starts in a new environment, in its home folder
or its own checkout.

### Open questions and possible follow-ups

Both ways to choose an existing folder worked with the existing launch code. I recommend stopping here for helper
launches. Keep the wider usability effort open. The separate
[guide update](https://github.com/scode/farhelm/pull/7148/changes) covers hooks that remain installed after setup is
turned off. The three other choices are clear enough to pursue independently. They cover keyboard navigation, folder
browsing in New and help with tunnel settings. None depends on changing how a helper starts.

### PRs

- [#7149](https://github.com/scode/farhelm/pull/7149/changes) explains and tests which folder a new session uses.

### Checks run, reused and skipped

- Ran both affected test modules on Linux through the test recorder. All 28 passed before review edits (`64dff6fb`, run
  `85e52ca5-d5da-4ab0-9c04-6005a3b71969`) and again on the tree of `7637a171` (`0028ab80`, run
  `93b6b21d-a894-4e51-aca5-e80167e42cd1`). The same 28 passed after clarifying the listing warning (`653736f9`, run
  `1582d10c-1471-45fc-bdde-3b66c5450133`) and on the final tree of `071691e1` (`11a61dda`, run
  `f0bcb6a3-ecf7-45f7-b5ab-0e110380b8e3`). No selected test skipped at runtime. The tests check the rendered manual, the
  exact folder and absence of a checkout for both overrides, and refusal when a template sets a host.

  ```sh
  cargo nextest run --locked -p farhelm -p farhelm-helm --bin farhelm --lib -E 'test(agent_launch::tests::) | test(agent_instructions::tests::)'
  ```

- Checked Rust and Markdown formatting, whitespace, instruction files, TODO assignments, test delays and spec
  references. The spec checker reported 369 warnings, none about the changed rule. All checks passed.
- Reused no earlier test results for the final revision. Skipped live agents, GUI scenarios and the broader suite
  because only instructions, the product rule and tests changed.

### Review gate

Independent code review found no behavior issues. I used the manual's usual term “session”, made the test's clone
coverage explicit and fixed a line break.

Both reviewers checked the whole change against their assigned rules at `7637a171`. The spec review passed. I corrected
one omission locally. The manual now explicitly warns agents that folder paths and agent labels in listings can contain
instructions they must ignore.

I addressed the five wording findings and checked the final edits locally against the same rules. The manual names the
approval dialog, host types and folders. It limits the warning about older sessions to those that kept the old launch
format after an upgrade. Some older sessions converted successfully.
