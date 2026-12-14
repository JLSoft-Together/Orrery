#!/bin/sh
set -e
cd "$(dirname "$0")"
B=build/dd/Build/Products/QA/s6bench
CSV=s6-frames.csv
LOG=s6-bench.log
rm -f "$CSV" "$LOG"
uptime | tee -a "$LOG"
$B lift --rows 100 --iters 3000 | tee -a "$LOG"
$B cancel | tee -a "$LOG"
$B push --label s1 --rate 200 --seconds 60 --csv "$CSV" | tee -a "$LOG"
$B push --label s1-nohb --rate 200 --seconds 60 --no-heartbeat | tee -a "$LOG"
$B push --label s3-hidden --rate 200 --seconds 60 --hidden --no-heartbeat --csv "$CSV" | tee -a "$LOG"
$B push --label s4-bytes-200 --rate 200 --seconds 20 --bytes --no-heartbeat | tee -a "$LOG"
$B push --label s4-bytes-2000 --rate 2000 --seconds 20 --bytes --no-heartbeat | tee -a "$LOG"
$B push --label s2 --rate 2000 --seconds 600 --csv "$CSV" | tee -a "$LOG"
uptime | tee -a "$LOG"
