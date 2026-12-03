#!/bin/bash
S=$(cd "$(dirname "$0")" && pwd)
for model in sonnet haiku; do
 for dom in trading clinic insurance; do
  for form in map-and-cards stored; do
   ( cd /c/Users/fareza/Desktop/Uniti/agent-test/$dom-$form && timeout 1500 /c/users/fareza/.local/bin/claude -p --restricted --strict-mcp-config --tools "Read,Glob,Grep" --model $model --permission-prompts none --output-format stream-json --verbose "Read README.md in this folder and do the task it gives. Give your full answers as your final message." > $S/out/$dom-$form-$model.jsonl 2> $S/out/$dom-$form-$model.err ) &
  done
 done
done
wait
echo all done
