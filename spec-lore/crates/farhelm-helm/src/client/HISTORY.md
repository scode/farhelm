# History: crates/farhelm-helm/src/client

Read before changing or removing a cited rule; nothing here is a current rule.

## Rejected alternatives

- undated (R-Q6J97, R-SKG2F): russh was rejected for the transport because its partial ssh config support would quietly
  break the promise that provisioning and transport ride the user's keys, agent and config; source: I0291.1

## Protocol and queue changes

- undated (R-NY8B8): the tunnel claim and accept messages and directional EOF came with a protocol bump; source: I0315.4
- undated (R-WNJAK): the window-derived queues (the supervisor's bulk queue, each upload's receiving queue, the helm's
  download receiver) went from 17 to 129 frames, still about 4 MiB of full-sized payload; the fixed queue depths and
  scheduling did not change; source: I0324.1
- undated (R-M1NZM): the helm's four-frame allowance came to bound bulk payload ahead of a keystroke to 128 KiB, where
  it had been about 1 MiB; source: I0324.2
- undated (R-G3NY6, R-1F7R3): the shared masters gained the `ServerAliveInterval=15` and `ServerAliveCountMax=3`
  overrides; masters opened before that keep their original options until they exit; source: I0292.1, I0292.2
