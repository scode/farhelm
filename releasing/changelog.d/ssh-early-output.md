---
kind: fixed
---
If SSH exits with status 255 after the host prints a greeting but before Farhelm's command starts, the connection
error now mentions the early output and suggests what to check. This also applies when connecting to a container
through SSH. The greeting itself stays in the private connection details in Hosts and Copy.
