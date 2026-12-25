---
kind: fixed
---

"Replace with…" now always opens a form for the session you picked. Before, if a replacement of one session had failed
after you moved on to something else, choosing "Replace with…" on another session brought back the first one's form
without saying so, and launching from it deleted the first session. Restart with… and Clone had the same mix-up.

An unfinished form is now kept for its own session. Choose the same action on that session again, or Open launcher in
the notice, and it comes back with your settings and the reason it failed. Several can wait at once, and they last until
the app loses its connection to the helm.

While another launch is still starting, a form opened from the notice can be read and edited, but its Launch button waits
for that launch to finish. A waiting form other than New no longer blocks quick launches and the Cmd+J template list.

Context: found by code review and not reported by a user. (Plan `menus-act-on-what-you-chose`.)
