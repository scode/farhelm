---
kind: fixed
---
If removing an SSH host or confirming **Forget this host** takes more than 20 seconds, the question closes and Hosts
shows progress. If the request then fails, the reason replaces the progress message. Previously, Remove could show
progress indefinitely and Forget could leave you looking at an error while the work continued.
