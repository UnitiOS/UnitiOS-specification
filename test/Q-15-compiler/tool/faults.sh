#!/bin/sh
# Criterion 4 of the check Q-15-compiler: every fault planted on purpose in
# the compiler (UNITI_FAULT=1..12, see `fault` in compiler/src/json.rs) must
# make the comparison with the Python tools fail. Runs in Docker, from test/;
# writes Q-15-compiler/faults/<n>/, which `tool/compare.py faults/<n>` judges.
#   1  the canonical form leaves the keys unsorted         (fingerprints)
#   2  a key written twice is accepted                     (verdicts)
#   3  an unknown part of a card is not reported           (verdicts, problems)
#   4  a name in two used modules is not refused           (linking)
#   5  a concept is left out of its own ancestors          (linking)
#   6  a choice added by another module is left out       (choices of a list)
#   7  the first contribution of a set is lost             (contributions)
#   8  the properties of a kind's fixed facts not resolved (system cards)
#   9  a kind of action, mapping, or workflow a card names
#      is looked up in the set, not in the card's module   (system cards)
#  10  the letters of a card's name are not checked        (verdicts)
#  11  a rule not complete is read into the model          (against the standard)
#  12  the call form of an operation is not checked        (verdicts, against the standard)
B=/target/release/compiler
for n in 1 2 3 4 5 6 7 8 9 10 11 12; do
  mkdir -p Q-15-compiler/faults/$n
  UNITI_FAULT=$n $B dump Q-15-module-format/out Q-15-compiler/faults/$n > /dev/null 2>&1
  UNITI_FAULT=$n $B dump Q-15-compiler/links/cases Q-15-compiler/faults/$n/links > /dev/null 2>&1
  UNITI_FAULT=$n $B dump Q-15-compiler/system/cases Q-15-compiler/faults/$n/system > /dev/null 2>&1
  UNITI_FAULT=$n $B check Q-15-compiler/corpus/list.txt Q-15-compiler/faults/$n/wellformed.json
done
