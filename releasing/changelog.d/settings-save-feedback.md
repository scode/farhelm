---
kind: fixed
---
Settings names the credential that didn't reach a host and keeps the warning visible across unrelated edits. Save requires a replacement token.

Host settings → Credentials now shows delivery warnings too. When the host is connected, the warning and the host's menu in Hosts explain that **Retry** reconnects and tries sending the credentials again.

While Settings saves changes, you can't start another save in the credential, recipe or custom agent editor. This prevents closing Settings from retrying a failed save or hiding a delivery warning.

After Save, focus returns to the previous control or the credential you edited. Test alerts now point you to the saved ntfy topic, and errors when restoring confirmations no longer show doubled punctuation.

If you switch sections during a save or a later save fails, Settings marks Credentials and shows which hosts had delivery problems before you close. Search also points you to Credentials.
