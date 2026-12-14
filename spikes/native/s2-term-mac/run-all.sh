#!/bin/sh
cd "$(dirname "$0")"
B=.build/out/Products/Release/s2-app
out=results/all.txt
: > $out
run() {
  echo "### $*" >> $out
  timeout 150 $B "$@" </dev/null >> $out 2>&1
  echo "exit=$?" >> $out
}
for r in cg metal; do
  for f in hub direct hub-imm; do run typing --renderer $r --feed $f --seconds 20; done
  run typing --renderer $r --feed hub --panes 1 --seconds 15
done
for r in cg metal; do
  for f in hub direct; do run flood --renderer $r --feed $f --panes 1; done
  run scroll --renderer $r --panes 1 --seconds 10
  for f in hub direct; do run sixpane --renderer $r --feed $f --seconds 20; done
  run resize --renderer $r --feed hub --seconds 10
  run ram --renderer $r --feed hub
done
run hidden --renderer cg --feed hub --seconds 60
run hidden --renderer cg --feed hub --seconds 60 --rate 0
run hidden --renderer cg --feed direct --seconds 60
echo ALLDONE >> $out
