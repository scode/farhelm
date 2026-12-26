---
kind: fixed
---

Template shortcuts no longer pick up YOLO mode or a wrapper command from a previous launch. Unless a template says
otherwise, they use the agent's default permissions and start in your home folder on the machine running the helm.
They no longer follow the open session to a remote host or reuse the last folder.
