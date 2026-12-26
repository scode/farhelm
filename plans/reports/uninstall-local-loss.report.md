### What this was about

When you uninstalled Farhelm from a remote host, the question said the host's data would stay. It did not say you would
lose host settings and even ended sessions would disappear from the list. The decision was to explain both effects
without changing what Uninstall removes or promising what a reinstall will bring back.

### Things you should know

The last step now says Farhelm forgets the host's name, icon, color, permissions, checkout settings, credential choices
and tunnels. The host's sessions leave the list and lose their pins, mutes and group memberships. The question
identifies the folder that stays on the host, says it includes session data and warns that deleting it removes that
data. The success notice stays on one line. Hover over it or read its accessible name for both parts. Copy still copies
the folder path.

### Open questions and possible follow-ups

The separate decision about warning users that delivered credentials can remain on the host has its own plan. This
change explains the loss of the app's credential choice.

### PRs

- [#6904](https://github.com/scode/farhelm/pull/6904/changes) explains local losses and retained remote data.

### Checks run, reused and skipped

- On Linux, `cargo nextest run --locked -p farhelm-gui -p farhelm-helm -E 'test(/hosts::|uninstall/)'` passed all 660
  selected tests with four slots and no retries on the first wording (d1959ff6-a2a2-4ee6-96da-170718925f87), the
  revision after review (38fa32d2-afec-45a7-82e7-9df4fe8d6430) and the final text
  (a217b727-b2be-4001-9218-edf41762f3b5).
- `python3 scripts/check-gui-goldens.py --jobs 16 --update` captured 822 images (dcb8422d-7ccd-4c51-b0be-2fc0c75e7aa6).
  I inspected and updated four references covering the host menu and confirmation in light and dark themes. The final
  run captured 822 images again (8f7abdda-8973-41b4-a823-9959f7892a47). I inspected and refreshed both confirmation
  images.
- `cargo clippy --locked -p farhelm-gui -p farhelm-helm --all-targets -- -D warnings` passed. Rust formatting, Markdown
  formatting of edited text, whitespace, instruction, spec structure, test delay and changelog checks passed with
  existing warnings. I repeated the source checks after one interrupted attempt. I reused Clippy from 129a1c2a because
  only wording, test strings, references and an archive link changed. I skipped a live uninstall and reinstall because
  removal behavior is unchanged and this work makes no restoration guarantee.

### Review gate

Opus High caught dependencies on the original notice wording, omitted mutes and checkout settings, and a description
that suggested only session data stayed. I corrected all three and updated the comments. Gemini 4 Neon High suggested
including color, using the plural for credential choices and simplifying the group wording. Those edits are in. I kept
the separate sentence about session data to preserve the notice opening that the end-to-end smoke test checks. Spec
review deferred to landing (#6855).
