---
kind: added
---

You can now remove a container host whose machine is gone. Farhelm used to refuse for as long as containers or recipe
images were recorded there, and deleting them needs the machine. Now, when Farhelm cannot reach the machine or confirm
that it is the same one, Remove goes on to ask **Forget this host**, which lists the containers and recipes it would
drop. If the machine only moved and Farhelm can verify its new address, the question points you to **Host settings**.

The containers' sessions leave Farhelm for good, and adding the host again does not bring them back. Nothing is deleted
on the machine. If it still runs, agents there can go on, with the credentials Farhelm gave them, so revoke those if
someone else may have the machine.
