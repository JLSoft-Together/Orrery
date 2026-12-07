#!/usr/bin/env bash
set -u
if [ $# -lt 1 ]; then
  echo "usage: gen_images.sh <prompts.txt> [ref.png ...]   (dòng: tên|prompt, ảnh ra <thư mục prompts>/out/<tên>.png)"
  exit 2
fi
list="$(cd "$(dirname "$1")" && pwd)/$(basename "$1")"
shift
here="$(dirname "$list")"
out="$here/out"
mkdir -p "$out"
refs=()
for r in "$@"; do refs+=(-i "$(cd "$(dirname "$r")" && pwd)/$(basename "$r")"); done
ok=0; fail=0
while IFS='|' read -r name prompt; do
  name="$(echo "$name" | tr -d '\r' | xargs)"
  [ -z "$name" ] && continue
  case "$name" in \#*) continue ;; esac
  prompt="$(echo "$prompt" | tr -d '\r')"
  echo "== $name $(date +%T)"
  printf '%s\n\nSave the final PNG to this exact path: %s/%s.png\n' "$prompt" "$out" "$name" > "$here/p_$name.txt"
  codex exec --skip-git-repo-check -s workspace-write -c windows.sandbox="unelevated" -C "$here" "${refs[@]}" - < "$here/p_$name.txt" > "$here/log_$name.txt" 2>&1
  if [ -f "$out/$name.png" ]; then ok=$((ok+1)); echo "   ok $out/$name.png"; else fail=$((fail+1)); echo "   FAIL xem $here/log_$name.txt"; fi
done < "$list"
echo "DONE ok=$ok fail=$fail"
