# The fallback test can pass with the wrong command in Hosts

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

The fallback test can pass with the wrong command in Hosts

## Details

### Source from `host-status/l2`

Change under review: f6995163e3ae864d40f9cdf8c1bad102a835fed6

Location: `crates/farhelm-helm/src/manager.rs:9458`

manager.rs:9216-9217 prints --stdin-idle-limit-secs in the first SSH process's stderr. Lines 5911-5918 append the public
diagnosis including that stderr even if the command comes from the successful fallback. Omitting the restoration at 6633
therefore still satisfies the substring assertion at 9458. Verify by following the detail inputs. Assert the option and
120 in the command portion separately, or use a distinct stderr marker.

Suggested bucket: other, diagnostic or test accuracy only. Confidence: confirmed by source, no execution.

Possible cover: none

Proposed drop: none
