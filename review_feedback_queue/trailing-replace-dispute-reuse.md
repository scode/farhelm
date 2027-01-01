# An open Replace question can be reused after a dispute resolves back to the same settings

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A user can still confirm an old Replace question after Farhelm reports conflicting settings and checks them again.

## Details

Review report warnings-2/l5 on 81c7b6274560fb9d4d8b6f1bf25348109df5e3bf

CONTRACT/sessions-lifecycle.md:625-626 and crates/gui/farhelm-gui/src/session_list/CONTRACT.md:187-192 require choosing
Replace again if the source becomes disputed while the question is open. In
crates/gui/farhelm-gui/src/session_list/replace_yolo.rs:281-287,341-355,363-388 the question stores only the launch and
observes question closure. Both checks (296,323) compare the current row. Follow the pushes confirmed A, disputed,
confirmed A before answering or across the permanent save. All checks pass again. The test in
lifecycle_tests.rs:2767-2802 answers during the dispute only. Invalidate the question on a disputed push or remember it
through the final check. If resolved identical settings should restore consent, clarify the two rules.

Synthesis: The earlier record establishes the missing latch. A concrete source sequence requires a delayed keyed retry.
A terminal created with YOLO launch A undergoes Restart with B. An agent retries its keyed managed checkout while B is
durable (agent_requests.rs:2465-2473, service/core.rs:12451-12532). A definitive failure restores A with the new number
(core.rs:15763-15781). After A is listed, choose plain Replace on a host that asks. Let the delayed B reply reach the
cache while the question waits. Both rows now have the same number so session_cache.rs:126-136 marks a dispute. A fresh
listing restores A. Answer Once. The original question sends A instead of requiring a new choice. This requires a delay
spanning restoration and opening the question, separate pushes, unchanged recovery copies and host, and the same stored
launch. No wrong launch established, since R-QT4W7 still checks A. Neither warnings-1/l4 nor restart-1/l4 addresses this
pre-dispatch interval. No runtime timing evidence.

Synthesis: Correction to the reaching sequence to account for the agent launch check. The original keyed create is a
Guarded terminal without a wrapper. The user first changes it to YOLO A via a confirmed Restart with. Retry the original
Guarded request during the next Restart with B. This passes yolo_guard.rs:113-135 on an asking host, unlike an original
YOLO request. The directory lock for checkout inspection (service/core.rs:10327) is released by Restart at :14689 before
relaunch. The failed attempt must restore A. The question covers A, never B.

Suggested bucket: other, the confirmed settings match again and there is no established extra loss

Confidence: likely, the checks are confirmed but delivery of both pushes during one question is unobserved

Possible cover: none

Proposed drop: none
