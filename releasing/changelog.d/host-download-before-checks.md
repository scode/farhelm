---
kind: fixed
---

When you set up or update a host, Farhelm now downloads its files before the final sign-in and the last checks on that
host. A slow download no longer uses up your SSH sign-in, and a newer Farhelm running there, or the Mac app installed
there, in the meantime is noticed instead of overwritten. After a long download you may be asked to sign in again.

An automatic update can still fail when its sign-in has expired. The next connection to that host allows another try.
