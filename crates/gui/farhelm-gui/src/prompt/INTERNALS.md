# Questions: internals

Rules for changing the prompt itself: how each presentation holds a question open while a fallible answer runs. The
presentation signal it shares with the focus coordinator and every acting control is in the prompt's CONTRACT (R-TS3VJ).

## Summary

- R-YC8V2: While an attempt is unsettled a centered question's veil and dismissal hook hold every dismissal.

## Rules

### R-YC8V2: A busy centered question holds

While the attempt is unsettled, a centered question's veil takes a press without dismissing it, the prompt's own
dismissal hook holds Escape and every other dismissal, and the empty-click rule keeps focus on the busy answer.

enforced_by: review
