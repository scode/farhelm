---
kind: fixed
---

Farhelm prepares ready checkouts again after you change the checkout folder and remove the old one, unplug its drive, or
delete the hidden folder that holds the ready checkouts. Before, it could stop preparing them on that host for the
affected repositories, so sessions there started with an ordinary, slower clone, and nothing in the app said why.

It needs **Keep a checkout ready for faster launches** to be on. The same failure also stopped the regular tidying of
the repository's cached clone. A cleanup that fails is written to the supervisor's log. (Plan
`checkout-spares-never-block`.)
