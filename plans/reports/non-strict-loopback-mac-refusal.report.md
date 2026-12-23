### What this was about

A localhost link printed in a session on a remote host means that host's localhost. In the Mac app, a plain click still
opens it on your Mac, and ⌘-click opens it on the remote host through a tunnel. Farhelm shows which host the link means
before either click counts.

That protection only covered links Farhelm can open through a tunnel. A few kinds of localhost link can't be: clickable
text whose hidden address a program wrote in an unusual form (`http:localhost:5173`, or with a space in front of the
address), addresses over 4096 bytes, and addresses on port 0. Farhelm treated those as ordinary web links. ⌘-click on
one opened whatever runs on the same port of your Mac, with no warning, when you had asked for the remote host.

You chose to protect every link that leads to localhost, however it is written. At planning you chose to keep the
unusually written ones clickable, with the full protection, rather than make them plain text.

### Things you should know

- Pointing at one of these links in a remote session now shows the port and host, says Farhelm can't open the link
  through a tunnel so ⌘-click won't open it, and says a plain click opens it on your Mac. That is the same panel
  ordinary localhost links get, with a different last line.
- ⌘-click on one opens nothing. A message says Farhelm can't open the link through a tunnel, and how to open it on your
  Mac instead.
- Neither click works until Farhelm knows whether the session is on your Mac, as with other localhost links. For these
  links that wait is new, and it covers sessions on your Mac too, where they used to open at once. A click that comes
  too early is refused with a message.
- A plain click now needs the whole panel to be visible first. An address over 4096 bytes can be too long to fit in a
  small window. The click is then refused, and the message says to enlarge the window. Before, it opened without a panel
  if it was printed as text.
- Once Farhelm knows a session is on your Mac, its links open as before. Farhelm on Linux is unchanged.
- The plan called for no release note. I left a short one for the release to consider, because the change is a fix users
  can see.

### Open questions and possible follow-ups

- One rare spelling of localhost still has no protection: `http://[::ffff:127.0.0.1]:5173`, the IPv4 address written
  inside an IPv6 one. On a Mac it reaches your Mac's own localhost, but Farhelm treats it as an ordinary web address, so
  either click in a remote session opens it on your Mac without a warning. It was like this before. I left it because
  the rule you approved protects the addresses on Farhelm's list of localhost addresses, and that list leaves this one
  out on purpose. Protecting it would widen the rule, which is your decision. I recommend leaving it unless you see a
  program print it. If you do, the small fix is to give it the same warning and ⌘-click refusal, without tunneling it.

### The PRs

- [#6009](https://github.com/scode/farhelm/pull/6009/changes): protect remote localhost links on the Mac whether or not
  they can be tunneled.

### Checks

Run on this change (the tests through the test recorder):

- The link tests of the shared terminal model (`cargo nextest run -p farhelm-grid-model`, filtered to the links tests):
  54 passed, run `9ef8e680`.
- Every desktop app test of terminals and of directly integrated agents (`cargo nextest run -p farhelm-gui`, filtered to
  those two areas, 1164 tests): passed, run `4fef54b2`. Two things changed after it. First, code review led me to
  rewrite one test. The rewritten test failed once because its made-up terminal output was invalid (run `90f3af2f`), and
  passed once that was fixed (run `e03a7f8e`). Second, the wording review changed one sentence of the new panel text,
  the only app change since the big run. The 85 localhost and tunnel tests then passed on the final version (run
  `c3977aeb`).
- Formatting, lints with warnings as errors for both crates, the test-delay check, the changelog format check, the spec
  check and the instruction-file link check: passed.

Reused: none from outside this plan.

Skipped:

- The desktop app's image comparisons, because no compared screen shows these links.
- Any run on a real Mac. The tests run the Mac behavior on Linux through the app's own platform setting, and this change
  adds no code that only a Mac can run.
- The helm, supervisor and web suites, because none of their code changed.

### Review gate

- Code review (opus, high effort): no bugs found in the app. It raised four smaller points, and all are fixed: leftover
  lines in the feedback index, one test that didn't cover what it claimed, a missing caveat in the release note draft,
  and one imprecise rule summary.
- Spec-compliance review: reviewed, then corrected locally. It found one rule summary that forgot to say the ⌘-click
  refusal applies only in remote sessions. The app already behaved correctly.
- User-facing text review (Gemini 4 Neon, high effort): one finding on the hint's wording, applied with a small change
  so the hint still mentions ⌘-click.
