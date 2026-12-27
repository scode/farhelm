### What this was about

In the desktop app, an agent running directly in Farhelm could ask for permission in the middle of a form answer. That
put the form away and the next characters could end up in chat.

### Things you should know

The request now appears above the open form. You can keep typing, including while composing text with an input method.
Tab from the field reaches the permission answers. Answering or pressing Escape returns to the field if it's still
there. The agent's reply can't overwrite later edits.

If permission is already pending, a new form waits on the activity line. If the form had opened automatically before the
request and you hadn't started answering, typing still goes to chat and puts the form away. An arrow key takes you into
the form. After the usual pause, Space or a digit can pick a choice and Enter can accept it.

A held Enter can't submit the form after answering a request. A new Enter works as usual in the field, so it can submit
a single-screen answer. A form that grants access still needs an explicit Submit on its review screen.

### Open questions and possible follow-ups

None.

### PRs

- [#7026](https://github.com/scode/farhelm/pull/7026/changes) Keep the form editable during a permission request.

### Checks run, reused and skipped

The first build failed because a test lacked its setup (`bb767d1d-4450-434b-b5b8-24ad520ecf6d`). After I restored it,
three tests passed and the layout test looked up Submit without its drawing number
(`a2524341-ee7c-41bf-821f-d178d5df0dff`). With the usual button lookup, the minimum-size test passed
(`7484ab3a-2824-4b12-b854-c102927d20e7`). At `a76b2d94`, all 1,363 direct-agent and component tests passed
(`cc19ce9a-f692-4585-8003-2849b380ede8`). All 822 Linux screenshots matched their reference hashes
(`cd078fb0-590a-4d2d-82f2-2d6945023103`).

```sh
python3 scripts/record-test-run.py --runner nextest --kind development --selection 'direct agent permission and form focus' --concurrency '4 nextest slots; retries 0' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^direct_agent::/)'
python3 scripts/record-test-run.py --runner nextest --kind development --selection 'permission overlap' --concurrency '4 nextest slots; retries 0' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/a_permission_request_keeps|permission_navigation_preserves|a_long_permission_request_leaves/)'
python3 scripts/record-test-run.py --runner nextest --kind development --selection 'overlap minimum pane' --concurrency '4 nextest slots; retries 0' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/a_long_permission_request_leaves_the_answer_in_view/)'
python3 scripts/record-test-run.py --runner nextest --kind development --selection 'direct agent and text input components' --concurrency '4 nextest slots; retries 0' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^(direct_agent|components)::/)'
python3 scripts/record-test-run.py --kind development --selection 'GPUI app goldens' --concurrency 'one renderer process per CPU' --keep-farhelm-env FARHELM_GOLDENS_DIR -- python3 scripts/check-gui-goldens.py --jobs 16 --update
```

Formatting, GUI lint, test delay, instruction and changelog checks passed. The spec check reported 370 warnings and no
errors. The final archive link leaves that runtime coverage intact. I skipped live agents and unrelated suites because
only the desktop form and permission controls changed.

### Review gate

Opus High flagged shortcut hints, space for long requests and focus on forms with both choices and text. I corrected
those and applied both Gemini 4 Neon High findings about inactive shortcuts. A separate scope review caught a Tab loop
on access reviews. I kept the existing rules for fresh Enter presses and automatically opened forms. Spec review
deferred to landing (#6855).
