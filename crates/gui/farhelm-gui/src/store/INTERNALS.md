# GUI store and UI session: internals

Rules for changing the UI-session owner, the store and the operation store themselves. Apart from how the store applies
pushed changes (R-SWKP0), every rule this module has is one its consumers rely on, so they live in its CONTRACT. The
rules about values other areas keep across a reset or ahead of the store (the terminal's grid, the remembered shell tab,
carried upload notices, the sidebar width hold) live with the areas that hold them.

## Summary

- R-SWKP0: The GUI applies every collection's changes with one generic piece of code, not code per kind.

## Rules

### R-SWKP0: One generic apply

enforced_by: review
