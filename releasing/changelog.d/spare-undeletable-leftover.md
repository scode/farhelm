---
kind: fixed
---

An old ready checkout that Farhelm can't delete, for example because its folders are nested very deeply or are
write-protected, no longer stops Farhelm from preparing new ones for that repository or from deleting its other old
copies. Before, sessions there started with an ordinary, slower clone from then on, and nothing in the app said why.

It needs **Keep a checkout ready for faster launches** to be on. A copy that can't be deleted stays on disk and is
written to the supervisor's log, and Farhelm tries it again at each later cleanup. For such a repository more copies can
stay behind over time; they are in the hidden `.farhelm-spares` folder inside the checkout folder. (Plan
`checkout-spares-never-block`.)
