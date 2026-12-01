# History: crates/farhelm-terminal-emulator

Read before changing or removing a cited rule; nothing here is a current rule.

## Snapshot format

- undated (R-JMPVP, R-ZYGKM): a snapshot spike proved the round trip at arbitrary clean boundaries before the version 1
  format was fixed; source: I0275.2

## Encoder speed

- undated (R-01600, R-0FBN9, R-0FVFV, R-0M7ZV, R-32BEC, R-41QPH, R-4C1PW, R-8G546, R-9GHMZ, R-9TH3V, R-A0SMK, R-CD4XT,
  R-D6WTX, R-ED8NV, R-FPTP7, R-KNG1T, R-KWAS6, R-NY0A3, R-P2FQD, R-P686G, R-VE2JB, R-XKKMQ, R-XXNWX, R-Y1YJ3, R-YYRR6,
  R-Z2KD2): the release `encode_speed` benchmark in `crates/farhelm-terminal-emulator/tests/` measures full scrollback
  at 200 columns, 60 screen rows and 12,000 history lines, with a 16 MiB snapshot limit. Before the encoder
  optimization, median encode times were 0.269 s for typical output, 1.568 s for true color and 9.333 s for image-like
  output with per-cell foreground and background colors; afterwards 0.126 s, 0.424 s and 2.235 s. These are medians of
  five encodes per fixture on one AMD EPYC Processor (with IBPB) KVM guest with 18 reported cores and 18 vCPUs;
  shared-machine load varied, and the final image-like range was 1.915 to 2.348 s. They are wall-time observations, not
  CPU costs or guaranteed input latencies; source: I0251.19

## The terminal theme

- undated (R-5XHEA): the previous desktop app had a check holding its copy of the terminal theme equal to the
  emulator's; it went away with that app, which is why no test holds the two copies equal; source: I0270.3
