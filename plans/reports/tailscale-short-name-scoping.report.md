## What this was about

A short Tailscale name could select a machine shared from someone else's tailnet. That choice determined whose SSH key
Farhelm trusted and where your sign-in answers went. As agreed at planning, a short name now selects only a machine in
your own tailnet, even if another tailnet has a machine with the same name. For a shared machine, change the saved
address in Host settings to its full Tailscale name or IP. There is no automatic migration.

## Things you should know

- If Tailscale assigns names but Farhelm can't identify your tailnet, short names stop before SSH. Use a full name or
  IP. An assigned name with no tailnet suffix can't establish membership either. Use the IP in that case. On networks
  that assign no names at all, reported hostnames still work except for peers marked as outside your tailnet.
- When a name stops working, the message points to Tailscale's machine list and may show unverified machines reporting
  the old name. A shared machine with that short name appears separately. Farhelm never connects to a suggestion on its
  own. As agreed, even with an alias, these refusals can show candidate addresses to agents as well as to you.
- If a host holds containers or recipe images and Farhelm never recorded its machine and account, you can't edit its
  address. The existing message suggests a rename. That cannot restore a shared machine's short name or help while the
  local tailnet is unknown. The accepted fallback, **Forget this host**, loses Farhelm's records of the host, containers
  and images. It leaves the machine itself alone.

## Open questions and possible follow-ups

No outstanding decision. The plan explicitly kept the existing rename message. I left a pointer for the next docs
refresh about short names and the recovery exception because code plans leave the help pages to that refresh.

## PRs

- [#6782](https://github.com/scode/farhelm/pull/6782/changes) limits short names to your own tailnet and explains how to
  find a replacement address.

## Checks run, reused and skipped

- On the same tree as 07695f2e, recorded `cargo nextest run --locked -p farhelm-helm -E 'test(/tailscale/)'` on Linux
  passed all 43 selected tests with no runtime skips (be318104-e300-4daf-9861-f503b7fa2fe6). These exercise selection
  and refusal text from status fixtures. Rustfmt, dprint, changelog format and test delay checks passed. Instruction and
  spec checks passed with 15 and 379 existing warnings respectively.
- Reused all-target helm Clippy with warnings denied on 56563183. Only message composition changed afterward.
- Skipped live Tailscale, GUI goldens and the full workspace suite. The change is confined to interpreting status and
  composing errors before SSH, with no transport or layout change.

## Review gate

I addressed four Opus findings including how to handle single-label names and how to distinguish ambiguous machines. The
two-part spec review found a missing hint for an unnamed machine when the local tailnet is unknown. I added that case
and a regression test, and an independent delta review passed. I then applied all three Antigravity wording fixes and
verified them locally. They separate lists, label unverified hints and use the name people see in Tailscale.
