#!/bin/sh
# Stage 5.4, Nusantara's volume, on 4 cores and 16 GB (the container's
# limits): after the migration part is filled once into /data/n-mig.
#
#   1. writing one action at a time (a group of one), the first 100,000 live
#      actions, with backdated corrections at 0.5%, 2% and 10% of the live
#      actions — each on a copy of the migrated store
#   2. the store at 2% filled to the end (groups of 100)
#   3. light and medium reads (reads/questions.jsonl)
#   4. the heavy report at two recorded times: the valuation and the claims
#      of every policy at the end of 2024, as known now and at mid-2024
#   5. the judge's rungs 3 and 4 over the whole store
#   6. derived storage rebuilt: the index and the cards dropped, built again
#      from the journal; the judge again
#
# In the container, from test/:  sh Q-15-measure/tool/stage54.sh
set -u
core=/data/core-5.4b
cp /target/release/core $core
M=5455092
S=$((M + 100000))
out=Q-15-measure/data/stage54
mkdir -p $out
t() { date +%s; }

for c in c02 c05 c10; do
  d=/data/n-$c
  f=Q-15-measure/data/insurer-6.5m.jsonl
  [ $c != c02 ] && f=Q-15-measure/data/insurer-6.5m-$c.jsonl
  rm -rf $d
  cp -r /data/n-mig $d
  rm -f $d/times.tsv $d/rejected.jsonl
  s=$(t)
  $core feed Q-15-measure/cases 93-insurer $f $d --to $S --group 1 --every 10000 > /dev/null 2> $out/$c.live.log
  echo "1. $c: writing one at a time: exit $? after $(( $(t) - s )) s"
  cp $d/times.tsv $out/$c.times.tsv
done

d=/data/n-c02
s=$(t)
$core feed Q-15-measure/cases 93-insurer Q-15-measure/data/insurer-6.5m.jsonl $d --every 100000 --cache-mb 2048 > /dev/null 2> $out/c02.rest.log
echo "2. c02 filled to the end: exit $? after $(( $(t) - s )) s; $(grep -o 'done: line [0-9]*; [0-9]* accepted, [0-9]* rejected' $out/c02.rest.log)"

s=$(t)
$core ask Q-15-measure/cases 93-insurer $d Q-15-measure/reads/questions.jsonl $out/reads.answers.jsonl > /dev/null 2> $out/reads.log
echo "3. reads: exit $? after $(( $(t) - s )) s"

for p in reserve claimed; do
  $core report Q-15-measure/cases 93-insurer $d $p 2024-12-31 2030-01-01T00:00:00+07:00 2024-06-30T23:59:00+07:00 > /dev/null 2> $out/report-$p.log
  echo "4. report $p: exit $?"
  cat $out/report-$p.log
done

s=$(t)
$core judge Q-15-measure/cases 93-insurer $d > /dev/null 2> $out/judge.log
echo "5. judge: exit $? after $(( $(t) - s )) s: $(grep -E 'done' $out/judge.log | tr '\n' ' ')"

$core cut $d 0 2> $out/rebuild.log
s=$(t)
$core feed Q-15-measure/cases 93-insurer Q-15-measure/data/insurer-6.5m.jsonl $d --every 100000 --cache-mb 2048 > /dev/null 2>> $out/rebuild.log
echo "6. rebuilt: exit $? after $(( $(t) - s )) s: $(grep settled $out/rebuild.log | tr '\n' ' ')"
$core judge Q-15-measure/cases 93-insurer $d > /dev/null 2> $out/judge-rebuilt.log
echo "   judge: exit $?: $(grep -E 'done' $out/judge-rebuilt.log | tr '\n' ' ')"
echo end
