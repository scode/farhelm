# An import can be refused because of this machine's own host

An import is refused until this machine's own host has connected to this Farhelm once, and while Farhelm knows that this
host has a changed or duplicate identity. The question lists the reason and offers no **Replace configuration**.
When another Farhelm still manages this machine, the way out is Take over on this machine's entry in Hosts. For a
changed or duplicate identity, a failed **Retry** leaves the refusal in place until the host connects again, you adopt
its new identity or Farhelm restarts.

The app also opens while another Farhelm manages this machine, which is when this is met most easily. A host whose
identity changes while the app is open leads to it too.

- Look at: R-CC2S1 in `CONTRACT/durability-and-upgrades.md` and R-818J3 in `CONTRACT/settings-and-preferences.md`.
- Probably affects the Settings page, which lists what refuses an import, and any page about moving to a new machine.
