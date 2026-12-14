---
kind: fixed
---

Screen readers now read the hints at the top of the quick switcher and the template list as one sentence (how to search
templates and open New with a typed name, or the quick-launch and number-key shortcuts), instead of as loose key names
and words.

The hints' visible look is unchanged. Actual voicing in a screen reader was not checked; the fix gives the hint strip
the same kind of accessible label the key strip at the bottom of the dialog already had. The visible hint still says
Enter on no match "starts a session with that name", while Enter there opens New with that name; the label says the
latter.
