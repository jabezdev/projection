#!/bin/bash
cd /home/jabez/Projects/magi/projection-rust/research/indie
done=0
while IFS='|' read -r s n h; do
  f="$s.md"
  if [ -f "$f" ] && [ "$(grep -c '^## ' "$f")" -ge 4 ]; then done=$((done+1)); continue; fi
  echo "NEXT $s|$n|$h"; break
done < _queue.txt
echo "done=$done of $(wc -l < _queue.txt)"
