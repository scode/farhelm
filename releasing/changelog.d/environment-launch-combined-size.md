---
kind: fixed
---

A new sandbox or container launch whose title, command and initial prompt are too large together is now refused before
the environment starts, instead of after a sandbox was created (and, on Tensorlake, billed) and then torn down. An
agent's request for such a launch is refused without showing an approval card.

Context for curation: each field was already checked on its own before the environment started, but the 64 KiB limit on
all of a session's text together was only checked by the new host once it existed. Farhelm now applies that combined
limit up front too.

Caveat: for a launch that clones a GitHub repository into the new environment, part of the session's text (the folder
paths on the new machine) is not known until the environment exists, so Farhelm counts it at its smallest beforehand. A
checkout launch that is only just too large can therefore still be refused after the environment starts, as before.
