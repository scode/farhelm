---
kind: fixed
---

On Linux, clicking a button on an agent's approval card no longer moves the keyboard. If a question such as "Delete
sandbox" was open behind the card, answering the card could move the keyboard from Cancel to Delete, so that pressing
Enter next deleted the sandbox and every session in it.

Context: for the card's buttons this affects only the Linux desktop app, where a click focuses the button it lands on.
Clicking a card's command, message or a long folder name moved the keyboard on the Mac too, with the same risk; it now
leaves the keyboard alone on both. Tab still reaches them for scrolling.
