#!/bin/bash
# Run through SSH stdin so status never stages or changes a tool the current run might use.
set -u
base=$1
# A locked checkout without a holder is having its build output reclaimed by the run the second case names.
if [ -f "$base/lock" ] && ! flock -n "$base/lock" true && [ -s "$base/lock.holder" ]; then
  cat "$base/lock.holder"
elif [ -f "$(dirname "$base")/run.lock" ] && ! flock -n "$(dirname "$base")/run.lock" true; then
  echo "worker busy with another checkout: $(cat "$(dirname "$base")/run.holder" 2>/dev/null || echo unknown)"
fi
[ -d "$base/out" ] || exit 0
while IFS= read -r path; do
  printf '\n%s\n' "$(basename "$(dirname "$path")")"
  tail -n 5 "$path"
done < <(find "$base/out" -mindepth 2 -maxdepth 2 -name summary.txt -printf '%T@ %p\n' \
  | sort -nr | head -n 5 | cut -d' ' -f2-)
