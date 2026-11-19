#!/bin/sh
# Criterion 4 of the check Q-15-core: every fault planted on purpose in the
# core (CORE_FAULT=n, see `fault` in core/src/value.rs) must make the
# comparison with the reference fail. Runs in Docker, from test/; writes
# Q-15-core/faults/<n>/, which `tool/compare.py faults/<n>` judges.
#   Stage 4.1, the evaluator:
#    1  a cycle is not found                               (cycle)
#    2  a computed result that does not terminate is kept (needs rounding)
#    3  the first contribution of a set is lost            (contributions)
#    4  iterate takes one step more than its limit         (limit of steps)
#    5  fold with descending: yes is not reversed          (extensions)
#    6  a correction does not discard its target           (reading facts)
#    7  a shift by months clamps at the 28th               (time)
#    8  facts recorded after R are read                    (two times)
#    9  the tie-breaker leaves out the recorded time       (order)
#   10  a zero without a unit does not take the other unit (units)
#   11  a function with a precision gives the multiple above (extensions)
#   12  of several failures, the first is reported, not the topmost
B=/target/release/core
for n in 1 2 3 4 5 6 7 8 9 10 11 12; do
  mkdir -p Q-15-core/faults/$n
  CORE_FAULT=$n $B compute Q-15-core/cases Q-15-core/faults/$n/core.jsonl > /dev/null 2>&1
done
