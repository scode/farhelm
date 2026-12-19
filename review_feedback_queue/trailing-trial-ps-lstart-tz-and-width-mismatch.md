# P0 trial restart verification compares ps lstart under different TZ environments and width flags

Reviewed commit: 9236782a9d43bff28bef935e336314d2cd6887aa

## TLDR

If the Mac guest's Terminal environment sets `TZ` to anything other than the system local timezone, P0 trial restart
verification always rejects the restart as ambiguous (`ambiguous restart in Mac observations`) because the foreground
helper and background monitor format `ps` start times in different timezones (and only the monitor passes `-ww`).

## Details

Bucket: `other`. From the trailing review of
`ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### trial_commands.desktop and trial_monitor.local format ps lstart under different TZ environments and width flags

Reviewer record `mac-vm-test-p0-and-brick/f3` (finding, log line 5); location:
`releasing/mac-vm-test/trial_commands.py:55-61`.

- Reviewed commit: `9236782a9d43bff28bef935e336314d2cd6887aa`
- Suggested bucket: other (maintainer P0 trial tooling; triggers only when `TZ` differs from `/etc/localtime` in the
  guest Terminal environment).
- Confidence: confirmed
- `proposed_drop`: none
- `possible_cover`: none

- `releasing/mac-vm-test/trial_commands.py:57-61` (`desktop()`) runs
  `['/bin/ps', '-p', str(pid), '-o', 'lstart=,comm=']` with `env=dict(os.environ, LC_ALL='C')`, preserving any `TZ`
  variable set in the operator's Terminal shell (and omitting `-ww`).
- `releasing/mac-vm-test/trial_monitor.py:44-45` (`local()`) runs `['/bin/ps', '-axwwo', 'pid=,ppid=,lstart=,comm=']`
  with `env={'LC_ALL': 'C'}`, stripping `TZ` so `ps` formats `lstart` in `/etc/localtime`.
- `releasing/mac-vm-test/trial.py:249-255` (`observed_prefix()`) compares the two formatted `start`/`started` strings
  directly for equality (`desktops != [new]` and `desktops not in ([], [old])`).
- Whenever `TZ` is set in the guest shell/Terminal to a timezone differing from `/etc/localtime`, every `desktop()`
  start string disagrees with `trial_monitor.local()`, causing `observed_prefix()` to truncate `steps` before
  `restarted` with `'ambiguous restart in Mac observations'` and block `click-to-upgrade` / `installer-upgrade`.
  (Compare `guest_operations.py:622`, which explicitly passes `TZ='UTC'` alongside `LC_ALL='C'` to avoid both
  env-timezone and DST ambiguity.)
- Additionally, `trial_commands.py:58` omits `-ww` while `trial_monitor.py:44` and `guest_operations.py:305` pass `-ww`
  for `comm=`.

How to verify: Inspect `trial_commands.py:57-61`, `trial_monitor.py:44-53`, and `trial.py:249-255`; compare
`env TZ=UTC /bin/ps -p $$ -o lstart=` vs `env -i LC_ALL=C /bin/ps -p $$ -o lstart=` on a non-UTC host.

Fix: Pass `env={'LC_ALL': 'C', 'TZ': 'UTC'}` (and `-ww`) in both `trial_commands.py:desktop()` and
`trial_monitor.py:local()`.

### Provenance

Trailing code review of `ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `mac-vm-test-p0-and-brick/f3` (finding), group `mac-vm-test-p0-and-brick`, findings log line 5
