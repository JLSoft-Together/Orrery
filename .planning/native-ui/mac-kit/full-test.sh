export CCM_SHELL_LOG=0
R=$1; L=$2; P=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$L"; cd "$R/apps/mac" || exit 1
find "$L" -name 'res*.txt' -delete; find "$L" -name '*Tests.log' -delete
awk '{m=1; for(i=2;i<=3;i++) if(t[i]<t[m]) m=i; t[m]+=$1; print m, $2}' "$P/times.txt" > "$L/plan.txt"
for n in 1 2 3; do bash "$P/run-bundles.sh" "$L" $n & done; wait
echo "bundles: $(cat "$L"/res*.txt | wc -l) / $(find -L .build/debug -maxdepth 1 -name '*Tests.xctest' | wc -l)"
cat "$L"/res*.txt | grep -v 'exit 0$'
for f in "$L"/*Tests.log; do grep -E 'Executed [0-9]+ tests' "$f" | tail -1; done | awk '{t+=$2; for(i=1;i<=NF;i++) if($i ~ /^failure/) f+=$(i-1)} END {print t" tests, "f" fail"}'
grep -hE 'error: -\[' "$L"/*Tests.log | cut -c1-240 | head -20
