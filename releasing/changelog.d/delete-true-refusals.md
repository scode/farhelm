---
kind: fixed
---

Deleting a session no longer fails because of a terminal tab that was already closed. Deleting a chat session that failed
now says why Farhelm can't end its agent, instead of telling you to try again.

The first lasted for as long as a closed tab's last cleanup kept failing: Delete said that it couldn't read a tab the
app no longer showed. The second is about a session whose agent process belongs to another session or was started
by a newer Farhelm. Stop and Restart already gave that reason.
