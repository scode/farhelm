# An agent's host removal survives a rename

`using/approve-agent-requests.md` says that changing any field shown in the dialog also refuses the agent's removal of a
host. Only an edit is refused that way. A removal is refused when the host was given another address while its card
waited, not when it was renamed or recolored (R-4H358, `CONTRACT/agent-cli-launch.md`).
