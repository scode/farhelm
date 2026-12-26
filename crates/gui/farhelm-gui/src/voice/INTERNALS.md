# Voice prompts

## Summary

- R-06NS4: Bootstrap installs the recorder with the microphone closed. Only a local user action starts capture. Quit
  stops even pending opens without waiting for permission, native cleanup or uploads. Audio already saved is kept,
  except what was thrown away or delivered (R-37E83).

## Rules

### R-06NS4: Recorder lifetime

Installing the recorder leaves the microphone closed. Only a local user action can start capture. Device discovery is a
synchronous query on demand and needs no permanent device listener.

The desktop app can exit without dropping the recorder (R-NVVVC). Stop capture explicitly on the quit path, without
discarding what was recorded (R-2P4J5), including a request still waiting on permission. Neither the permission dialog
nor native cleanup may delay Quit (R-PHJV3). What Quit still removes from disk is in R-37E83.

enforced_by: test:crates/gui/farhelm-gui/src/bootstrap.rs::quit_stops_recording_before_host_cleanup,
test:tests.rs::quit_finishes_discard_in_order, test:tests.rs::quit_skips_writes_for_a_deleted_recording,
test:tests.rs::quit_finishes_even_when_deletion_fails, test:tests.rs::quit_without_a_folder_is_ready_immediately,
test:tests.rs::quit_waits_for_neither_writes_nor_uploads_without_a_removal, review
