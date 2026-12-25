# Voice prompts

## Summary

- R-06NS4: Bootstrap installs the recorder with the microphone closed. Only a local user action starts capture. Quit
  stops even pending opens without waiting. Audio already saved is kept.

## Rules

### R-06NS4: Recorder lifetime

Installing the recorder leaves the microphone closed. Only a local user action can start capture. Device discovery is a
synchronous query on demand and needs no permanent device listener.

The desktop app can exit without dropping the recorder (R-NVVVC). Stop capture explicitly on the quit path, without
discarding what was recorded (R-2P4J5), including a request still waiting on permission. Neither the permission dialog
nor native cleanup may delay Quit (R-PHJV3).

enforced_by: test:crates/gui/farhelm-gui/src/bootstrap.rs::quit_stops_recording_before_host_cleanup, review
