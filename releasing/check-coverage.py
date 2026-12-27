"""Read the full forwarded console, since a skip in a large run can fall out of the retained log."""

import re
import sys

# Some platform exclusions are legitimate. These prerequisites are explicitly provided
# by the release runner, so their absence makes the workspace result incomplete.
REQUIRED = re.compile(
    r"SKIPPED (?:real (?:scoped Podman|Podman environment)|a_scoped_stop_leaves_jobs_in_a_session_started_stock_tmux"
    r"|an_ssh_row_|[^:]+: (?:no usable systemd|passwordless|this host has no usable systemd))"
)


def check(lines):
    for line in lines:
        if REQUIRED.search(line):
            raise ValueError(f"required Linux coverage skipped: {line[:300]}")


if __name__ == "__main__":
    with open(sys.argv[1], errors="replace") as console:
        check(console)
