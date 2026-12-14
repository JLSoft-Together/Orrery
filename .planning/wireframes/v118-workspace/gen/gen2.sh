#!/usr/bin/env bash
set -u
here="$(cd "$(dirname "$0")" && pwd)"
out="$here/out"; mkdir -p "$out"
wout="$(cygpath -m "$out")"
refs=(-i "$(cygpath -m "$here/out/ws_b.png")" -i "$(cygpath -m "$here/../shots/workspace.png")" -i "$(cygpath -m "$here/../shots/settings.png")")
only="${1:-}"
while IFS='|' read -r name prompt; do
  [ -z "$name" ] && continue
  [ -n "$only" ] && [ "$name" != "$only" ] && continue
  [ -f "$out/$name.png" ] && continue
  echo "== $name $(date +%T)"
  printf '%s\n\nSave the final PNG to this exact path: %s/%s.png\n' "$prompt" "$wout" "$name" > "$here/p_$name.txt"
  timeout 600 codex exec --skip-git-repo-check -s workspace-write -c windows.sandbox="unelevated" -C "$(cygpath -m "$here")" "${refs[@]}" - < "$here/p_$name.txt" > "$here/log_$name.txt" 2>&1
  if [ -f "$out/$name.png" ]; then echo "   ok"; else echo "   FAIL $name"; fi
done < "$here/batch2.txt"
echo DONE
