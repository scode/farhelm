---
kind: fixed
---

A host that must be updated before it can reconnect now keeps its Update required row and its Update button in the
attention list above your sessions when its credentials were not delivered or its last setup or update failed, so
Update all and Always update include it. A host whose connection is blocked, for example by an identity mismatch, a
version mismatch or a stopped environment, now stays red on the host rail and in Hosts when its credentials were not
delivered, instead of turning amber.

Context for curation: the undelivered credentials and the setup or update warning still show in the host's details in
Hosts, and a setup or update warning still gives the attention row its amber edge. Credential warnings on ordinary SSH
hosts are new in this release (the SSH host credentials entry); the setup or update warning and environment hosts'
credential warnings shipped before, which is why this is an entry of its own rather than part of that one.
