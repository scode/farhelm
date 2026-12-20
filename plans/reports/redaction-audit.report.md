# Redaction audit

## Since the last review

The landing monitor caught a startup regression in [#5766](https://github.com/scode/farhelm/pull/5766/changes). It chose
to keep reading background jobs' error output on your behalf. That decision is in the list to revisit.
[#5758](https://github.com/scode/farhelm/pull/5758/changes) clarifies where SSH errors may appear.
[#5770](https://github.com/scode/farhelm/pull/5770/changes) clarifies which JSON errors may appear and includes the
storage cause when the supervisor can't save an agent's model and effort.
[#5762](https://github.com/scode/farhelm/pull/5762/changes) now spells out invisible characters in Podman errors.
Without that, two paths differing only by a direction control could look identical. It also keeps the command status
when long output fills the display and shows both causes when a build and its cleanup fail. The same four PRs remain in
the stack.

## What this was about

Farhelm sometimes hid the only clue to a failure. For example, after SSH asked a question during an update, the app
could tell you to try again without showing why SSH refused the connection. You approved showing ordinary command
errors, including after a prompt, while protecting saved secrets and keeping private errors out of agent replies.

## Things you should know

- If SSH prints an answer itself, you can see it in the app and in anything you copy from that message. Farhelm doesn't
  retain answers to look for echoes. Post-question error output stays out of logs, saved state and agent replies.
  Automatic updates also show failures in the app, even when you didn't join the sign-in.
- Host details now show what failed while delivering credentials. Settings syntax errors give a location without quoting
  the file. A failed upload carrying secret bytes still omits the command output. File access failures can show the
  operating system's error.
- Podman errors keep ordinary proxy hosts and bypass lists visible. Farhelm masks the entire username and password
  together in a proxy URL, even for short passwords. If a tool prints the password alone, it can appear when shorter
  than four characters. A tool that transforms a password before printing it can evade exact matching. Farhelm keeps the
  user manager's environment private. Long messages lose context. Podman setup errors show the last 12 nonempty lines,
  up to 2,000 characters, so the excerpt can start partway through an escape. Failed captures and supervisor restarts
  quote up to the first 1,024 bytes of masked error output. If several steps fail, each gets a shorter excerpt to leave
  room for the others.
- The app shows a short, single-line excerpt of login shell errors if it can't get PATH. The first draft closed the
  reader when the shell finished, which could kill a background job on its next write. After setting PATH, the app now
  discards further output until the last writer closes. Startup doesn't wait for those jobs. A job that fills the buffer
  while the app sets PATH can pause briefly. Output doesn't accumulate on disk. One reader thread can stay around as
  long as the app and a writer are both running.
- An agent that fails to report its home folder now leaves its error output and any observed exit status in the launch
  refusal. An answer still counts even if the process later fails. The supervisor log explains when it can't set
  BROWSER, including the executable path.
- The helm logs local database errors. Importing a damaged configuration still gives a fixed refusal. A recipe or host
  credential selection that won't decode can now show the offending text. These fields hold names and URLs. Requests
  carrying actual credentials keep fixed errors.
- Tensorlake errors can show up to 1,024 characters of a server message. The ntfy Send test button can show up to 512
  characters of a refusal, with the topic and token masked. Background sends ignore the reply body. Both services now
  explain connection failures without including the request URL.

## Open questions and possible follow-ups

No decisions outstanding. A very short session title can obscure unrelated words in an ntfy connection error because the
helm masks every occurrence. A storage failure can produce two warnings when the helm also explains why it dropped an
alert. A future docs refresh can mention the SSH echo caveat for host setup.

## PRs

- [#5758](https://github.com/scode/farhelm/pull/5758/changes) shows SSH setup and credential delivery errors.
- [#5762](https://github.com/scode/farhelm/pull/5762/changes) explains Podman check and build failures.
- [#5766](https://github.com/scode/farhelm/pull/5766/changes) explains startup and credential file failures.
- [#5770](https://github.com/scode/farhelm/pull/5770/changes) explains connection, storage and configuration errors.

## Checks run, reused and skipped

All runtime selections used recorded Linux `cargo nextest run --lib` with four slots and no retries.

### This revision

- On the rebase to 991178ce, the TODO conflict only needed the completed entry removed. The new agent status handling
  and database migration on main were independent of the changes here. The new model and effort warning needed the
  underlying storage error. On the rebased code at a9877187, 415 sign-in, credential, launch, ntfy and UI channel tests
  passed (d50120aa-fcc9-4f3f-be84-f745136698fa).
- Nine desktop startup and supervisor tests passed, including a background job writing after the login shell exited
  (f357a790-4184-4c79-80c3-e4611ad21fea). Two focused reruns checked that local credential removal logs omit the
  supervisor's private message (495c2f0e-df71-4a98-b2b0-f2b8224fd494) and that storage warnings include the SQLite cause
  without quoting secret JSON (3a743bb9-6b7a-4857-9dde-2a398c369d2c).
- On bd6a00b5, 278 Podman, command capture, diagnostic, launch and agent reply tests passed
  (342531bf-5e93-40c5-8960-ebefa3a40f9a). These included the saved Rebuild message and a waiting launch.
- All 88 Podman and launch checks passed on c67034e6, covering simultaneous failures
  (efe6682d-1061-438a-8c55-bca220146a38). All 115 Podman, capture, launch and diagnostic checks passed on 5119222f,
  including a local spawn refusal (0747a0c5-eb86-4307-a175-fec0d297f4a4). I checked the OS wait error path by
  inspection. I didn't force the OS to fail a wait.
- All 334 selected ntfy, Tensorlake, Podman, command capture and credential file tests passed on dbe69197 after wording
  changes (c3a72ae1-7752-4914-a20c-0d8492cf582e). No runtime skip messages appeared.
- The final diff passed `git diff --check`, Rust formatting for helm, desktop and supervisor, dprint for amended
  Markdown, changelog validation, test delay and instruction checks and `spec-for check` (460 spec warnings and one
  existing archive citation warning). Reused `cargo clippy --tests -- -D warnings` for helm, desktop and supervisor at
  5119222f. Only string literals changed afterwards.

### Earlier work and reuse

- SSH, provisioning, credentials and UI channel tests passed 557 cases on ef857548
  (b8016f9c-2bf3-4c3e-8957-bd8de593d1e4) and 223 focused cases after corrections on 0dc4e7b3
  (82d03d6f-f5f4-4d72-97ee-8d8935f16fe0).
- A Podman callback lifetime error prevented compilation (ea49d490-b965-4466-b38f-f9f9189fd503). After correction, 85
  Podman and launch tests passed (4cea4dd4-b739-4d57-b7b6-c156544fe12f). Expanded coverage of proxy masking, SSH limits
  and agent replies passed 276 cases on 8348cf16 (69ab053e-5567-4e4e-9947-09c28efd4052).
- Startup and managed file checks passed 224 cases (9326b9c3-07aa-4be0-a8c7-943506660141), then 225 on 8055257a
  including a process that leaves stdout open after exiting (2d0d4892-23bb-4666-a494-9f4b6f704ac1). Seven desktop login
  tests passed (9704338e-f972-421d-b64e-55007e2a5c6f).
- The helm run found two stale host warning expectations and a test whose masked ntfy reply was too short to exercise
  truncation (28071b16-2b73-412a-957f-d67126eaa397). All three reproduced in isolation
  (a742687a-09f5-4e14-a3d3-dc9173156f76). Both host tests passed after correction
  (1c1f412e-e353-4150-8c68-82a62292573e). All 370 storage, recipe, host and HTTP tests passed on 54973a6f with the
  longer fixture and interrupted reply cases (62aecafd-e526-4108-882f-607841616aa9).
- The combined run caught a Tailscale uninstall test that looked for the user's refusal in debug output
  (bd6e9137-718a-41f3-8338-e90e39064759, reproduced in 7916dd7a-4d46-4f1c-b6da-d338eb6d4237). The test now checks the
  actual message. All 1,203 selected tests passed on a0499234 (5f545ccb-6fea-450d-a316-bf4acf8f1592), including local
  and SSH updates. The selection covered sign-in, setup, host and credential handling, UI channel, Podman, agent launch,
  desktop login and Tensorlake. No runtime skip messages appeared.
- On a0499234, `git diff --check`, `dprint check` on changed Markdown outside fragments, `cargo fmt` and
  `cargo clippy --tests -- -D warnings` for the five affected crates passed. So did the spec, agent instruction, test
  delay and changelog checks. The spec checker reported 464 warnings and the instruction checker one existing archive
  citation warning.
- Reused the common file reader checks on 8055257a and configuration import checks on 54973a6f. Subsequent edits left
  those readers and response paths unchanged. Skipped the full workspace, installer, GUI snapshots and live service
  tests. The changes affect diagnostics on existing paths, with no installation, layout or wire format changes. Local
  fixtures cover the failed commands and HTTP responses.

## Review outcome

Each draft received a fresh Opus 5.5 high review. The first three passed spec review after fixes and independent delta
reviews. The fourth passed a fresh full review after aligning the Tensorlake summary and recording a size allowance for
the notifications spec. All four parts of the combined spec review passed at be03b076. The Antigravity Gemini 4 Neon
high review identified ten wording issues. The revisions clarify host names, failure causes and retry instructions while
keeping command details. Both parts of that delta review passed at a0499234.

After the landing review, Opus reviewed the startup and storage changes again. The four-part review of 991178ce through
4e7adb37 found the invisible-character issue. Independent reviews of the fixes caught lost exit status, simultaneous
failures and missing OS errors. The last of these reviews passed at 5119222f. The final Gemini 4 Neon high review raised
eleven wording suggestions. I applied seven, including the shared recipe label and the removal failure message, and
verified the wording changes locally. I kept the explicit explanation of who stopped a check, the complete SSH
diagnostic, the quoted credential refusal and the actual settings check status. An exit status alone doesn't prove that
a file is a symlink.
