# History: crates/terminal-host

Read before changing or removing a cited rule; nothing here is a current rule.

## Ending a host the supervisor cannot read

- 2027-01-01 (R-X6EM7) Unconditional Delete could already end a terminal host through its known process. In-place
  Replace needs the same exception for an agent's host (R-JTD92). Neither depends on a change to the host or its
  protocol.

## Protocol changes

- undated (R-F9ZKP, R-57NB0, R-66XZH, R-AY60M, R-MAH6H, R-X6EM7): protocol 68 of the helm-supervisor protocol added the
  grid stream; source: I0825.7
