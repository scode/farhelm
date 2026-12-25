---
kind: fixed
---

When you drop or paste files into a session, the messages about them now stay and say what happened:

- A drop or paste from which nothing is uploaded no longer clears earlier messages. One of them could be the only place
  that showed where an earlier file was saved.
- A file whose name or folder isn't valid UTF-8 is now refused by name. It used to be uploaded under an altered name
  without a word. The other files dropped with it are still uploaded.
- When the helm's reply to an upload has no usable file path, the message no longer says that the upload succeeded and
  also that this can't be confirmed.
