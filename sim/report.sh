#!/bin/sh
# Prints the README's results tables as markdown, from fixed seeds, at the
# current Params::default. Runs are reproducible, so the same code gives the
# same tables. Usage (from sim/, after cargo build --release): sh report.sh
B=../target/release/andah-sim.exe
[ -x "$B" ] || B=../target/release/andah-sim
row() { echo "$1" | grep -oE "$2" | head -1; }
echo "| run | family match 1765 | Ayuma: land / languages | world 1765: land / languages | languages 1765 |"
echo "|---|---|---|---|---|"
for spec in "blind 1" "blind 2" "blind 3" "steered 1765" "steered 11"; do
  set -- $spec
  if [ "$1" = steered ]; then out=$($B run --steer --seed $2 --name rep 2>&1); else out=$($B run --seed $2 --name rep 2>&1); fi
  fam=$(echo "$out" | grep "family match 1765" | grep -oE "[0-9.]+%")
  ay=$(echo "$out" | grep "Ayuma 1565" | sed -E "s/.*: ([0-9.]+%) of DJ.*; ([0-9]+) of his ([0-9]+).*/\1 \/ \2 of \3/")
  wo=$(echo "$out" | grep "world 1765" | sed -E "s/.*: ([0-9.]+%) of DJ.*; ([0-9]+) of his ([0-9]+).*/\1 \/ \2 of \3/")
  n=$(echo "$out" | grep -E "^ +1765: [0-9]+ languages" | grep -oE "[0-9]+ languages" | head -1)
  echo "| $1 seed $2 | $fam | $ay | $wo | $n |"
done
echo
echo "Earth comparison, blind seed 1765 (andah-sim earth):"
echo
$B run --name rep >/dev/null 2>&1
$B earth rep 2>&1 | grep -E "^ *-?[0-9]+: |families spoken|median size|state border" | sed 's/^/    /'
