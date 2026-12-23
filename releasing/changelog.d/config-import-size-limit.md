---
kind: fixed
---

Importing a very large or damaged configuration file could leave the app unable to connect again, even after a restart.
Farhelm now refuses such a file, and refuses to export a configuration that is too large to import.

There are new size limits on some settings. A wrapper prefix can be at most 16 KiB and 256 words. An SSH host's
address, its Farhelm path and its state folder can each be at most 4096 bytes. Sessions that already use a longer
wrapper keep restarting. If your saved settings hold a longer value, shorten it before you export your configuration. A
saved launch template with a longer wrapper has to be shortened before you can use it.

The limit for the whole configuration is 32 MiB of what the app is sent, which ordinary configurations are nowhere near.
Imported launch templates are also held to the rules every release has saved them under. (Plan
`config-bundle-snapshot-cap-invariants`, which expected no release note. This entry is here because the wrapper and host
limits also apply to ordinary saves.)
