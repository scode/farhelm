---
kind: fixed
---

When an agent's approval card moves or changes size, its answer buttons now pause for a moment, as they already did when
the list of requests changed. Before, a click on its way to one answer could land on another if the card jumped just
then, for example because a line appeared above the terminal or the window was resized.

Context: the pause is the existing 0.7 seconds, during which the buttons are dimmed. Scrolling the card or the list of
requests doesn't start it. The Add host dialog opened from a card pauses together with the card.
