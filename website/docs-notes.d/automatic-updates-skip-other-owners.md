# Automatic host updates skip some hosts

A host on another protocol version is no longer updated by itself when this Farhelm knows that another Farhelm manages it,
or when this Farhelm has never connected to it with the entry's current settings (R-39HEM, R-V0PFN,
`CONTRACT/hosts-provisioning.md`).

- The page on managing hosts and the settings page say, without an exception, that Farhelm updates remote hosts in the
  background once they fall behind its version.
- The page on managing hosts also says that Update is refused until the user takes the host over. That holds only while
  both run the same protocol version. On another one, Update works without taking the host over (R-QPEP8), and the
  button's hover names the other Farhelm.
