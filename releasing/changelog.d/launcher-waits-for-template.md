---
kind: fixed
---

A template picked in the session launcher before its model list has loaded is no longer lost if you press Launch or Save
as template right away. The launcher now asks you to wait until the template has been applied. Before, the session
started without the template's settings and nothing said so. If you change something in the launcher during that wait,
your change is kept and the launcher tells you that the template was not applied. Before, the template was applied over
your change, which could, for example, turn YOLO mode back on after you had chosen Guarded.

The wait is usually too short to notice. It ends when the list has loaded, or has failed to.

If you press Launch just as the template is applied, before you could see its settings, nothing is started, and you can
press again. Before, the session started with settings that were not on screen yet.
