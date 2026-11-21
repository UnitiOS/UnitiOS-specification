#!/bin/sh
# The faults planted for stage 5.3, each over the slice of hard cases: the
# store filled with the fault, then rungs 3 and 4 of the judge. The refusals
# are set against those predicted (tool/rung2.py refusals) outside the
# container, from faults/<n>/rejected.jsonl. With KEPT=N, only the first N
# actions, with the kept values set against the calculation from the facts
# at every question (CORE_CHECK_KEPT): slow on the policies with many claims.
#
# TAG names the run (its folder is faults/<n><TAG>).
#
# In the container, from test/:  [KEPT=N] [TAG=x] sh Q-15-measure/tool/faults.sh <slice> [faults...]
slice=$1
shift
to=${KEPT:-100000000}
unset CORE_CHECK_KEPT CORE_FAULT
[ -n "$KEPT" ] && export CORE_CHECK_KEPT=1
mkdir -p Q-15-measure/faults
for n in "$@"; do
  d=/data/fault-$n$TAG
  rm -rf $d
  if [ "$n" = none ]; then unset CORE_FAULT; else export CORE_FAULT=$n; fi
  /target/release/core feed Q-15-measure/cases 93-insurer $slice $d --to $to --every 1000000 > /dev/null 2> $d.feed.txt
  echo "fault $n: feed exit $?: $(grep -o 'done: line [0-9]*; [0-9]* accepted, [0-9]* rejected' $d.feed.txt); kept $(grep -o 'differences: .*' $d.feed.txt | cut -c1-160)"
  mkdir -p Q-15-measure/faults/$n$TAG && cp $d/rejected.jsonl $d.feed.txt Q-15-measure/faults/$n$TAG/ 2>/dev/null
  /target/release/core judge Q-15-measure/cases 93-insurer $d > /dev/null 2> $d.judge.txt
  echo "fault $n: judge exit $?: $(grep -E 'done|differ' $d.judge.txt | tr '\n' ' ' | cut -c1-400)"
done
