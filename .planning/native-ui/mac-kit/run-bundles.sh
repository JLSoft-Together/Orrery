L=$1; n=$2
awk -v n=$n '$1==n{print $2}' $L/plan.txt | while read -r k; do
  xcrun xctest .build/debug/$k.xctest > "$L/$k.log" 2>&1; echo "$k exit $?" >> "$L/res$n.txt"
done
