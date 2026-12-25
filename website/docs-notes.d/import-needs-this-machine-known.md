# An import can be refused because of this machine's own host

An import is refused until this machine's own host has connected to this Farhelm once, and while Farhelm knows that this
host reports another identity than the recorded one. The question then lists it as a reason and offers no **Replace
configuration**. When another Farhelm still manages this machine, the way out is Take over on this machine's entry in
Hosts.

Today the app's window opens only once this machine's own host has connected, so only a host whose identity changes
while the app is open leads to this. Most of it becomes reachable once the app opens while another Farhelm manages this
machine. Check whether that has shipped before describing it.

- Look at: R-CC2S1 in `CONTRACT/durability-and-upgrades.md` and R-818J3 in `CONTRACT/settings-and-preferences.md`.
- Probably affects the Settings page, which lists what refuses an import, and any page about moving to a new machine.
