# Replacing the Tensorlake API key

- Farhelm keeps one Tensorlake key. Saving a new one first asks Tensorlake which recorded sandboxes and snapshots the
  key can see, and asks the user if any stay unconfirmed. This holds in Settings → Tensorlake, in Settings → Credentials
  and when closing Settings saves the key (R-QAZZH, R-MBG7X).
- A sandbox or recipe that no saved key can confirm as deleted stays listed. Only **Delete sandbox** in Hosts and a
  recipe's Delete offer to forget it, also with no key saved (R-ZSN74, R-G6YCY). Deleting the session or a bulk Delete
  only points there (R-XTYXT).
- Easy to miss: forgetting deletes nothing at Tensorlake. The sandbox and its snapshots may go on costing money, and the
  user has to look for them in the Tensorlake account. A sandbox that still exists also keeps the credentials Farhelm
  delivered to it (R-42X20).
- Easy to miss: a sandbox created before this version, and deleted outside Farhelm before any saved key reached it, now
  needs that second question too. Farhelm does not know which key it belonged to (R-A9HEB).
- After a failed setup, **Delete sandbox** removes just the entry if Farhelm has neither a sandbox ID nor a pending
  creation request. It needs no key and makes no Tensorlake call. Check Tensorlake for leftovers in case a crash or
  an older version lost the record (R-SQ526).
- The pages on Tensorlake sandboxes, managing hosts, settings and security mention none of this.
