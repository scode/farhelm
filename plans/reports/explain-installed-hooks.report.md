### What this was about

Turning off conversation hook setup stops future installation and updates. A hook already on a host can still tell
Farhelm which conversation to resume. The guides had implied that turning off setup would always disable Restart.

### Things you should know

The Grok, Antigravity and Agent hook injection guides now explain how to stop those reports. Turn off setup, then remove
Farhelm's Grok hook file or the whole Farhelm plugin folder on every host where you started that agent with setup on. If
you installed a reporting hook yourself, check it separately even on hosts where setup was never on. Removing Farhelm’s
files leaves those hooks alone. The same distinction applies if a host prevents setup. Antigravity (Farhelm) tracks
conversations without these hooks.

This changes only documentation. No host files or settings changed.

### Open questions and possible follow-ups

I recommend stopping here for this part of the user experience effort. The existing controls work as intended. The
Custom commands guide also mentions opting in without explaining what happens after opting out. I left that page for the
next docs refresh because the approved correction covers only the three guides above. It already links to the corrected
instructions.

### PRs

- [#7148 — Explain when installed hooks keep reporting](https://github.com/scode/farhelm/pull/7148/changes)

### Checks run, reused and skipped

I checked the three guides with setup on, with no hook installed, and with a hook left on disk after setup was turned
off. I also checked the host policy and manual hook cases against the product rules. Formatting, whitespace checks, the
spec checker and the website build including internal links passed. The spec checker reported 369 warnings. The only one
naming an edited file concerns an unrelated tunnel rule referencing the TODO list. No checks reused. I skipped runtime
tests because the change affects only documentation and its review mapping.

### Review outcome

Opus reviewed the guides. I clarified which hosts to check, when Grok's hint clears, and how to restore missing hooks.
Both parts of the spec review covered the full change together. I corrected the Antigravity wording locally and verified
it against the manual hook case. A manually installed hook can also supply a conversation ID. I skipped the in-app text
review because no app wording changed.
