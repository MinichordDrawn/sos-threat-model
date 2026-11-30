#!/bin/bash
# The checks of the last pass, each on a fresh copy of lean\ with no build output.
set -u
SRC=one-agent-gate-final/lean
ROOT=$HOME/one-agent-gate-final-1129/run-$1
OUT=$ROOT/out
rm -rf "$ROOT"; mkdir -p "$OUT"
fresh() { rm -rf "$ROOT/$1"; mkdir -p "$ROOT/$1"; cp -r "$SRC" "$ROOT/$1/lean"; rm -rf "$ROOT/$1/lean/.lake"; }
export COMPARATOR_BWRAP=$HOME/bwrap-local/usr/bin/bwrap
{
echo "Toolchain: $(cat $SRC/lean-toolchain); lake: $(cd $SRC && lake --version)"
echo "Machine: $(uname -sr)"
echo "Root of the copies: $ROOT"
} > "$OUT/env.txt"

fresh build
cd "$ROOT/build/lean"
lake build > "$OUT/build.txt" 2>&1; echo "exit $?" >> "$OUT/build.txt"
lake build OneAgentGate.Challenge > "$OUT/challenge.txt" 2>&1; echo "exit $?" >> "$OUT/challenge.txt"
{ echo "warnings in lake build of the default target: $(grep -c 'warning' "$OUT/build.txt")";
  echo "'declaration uses sorry' warnings in the build of OneAgentGate.Challenge: $(grep -c 'declaration uses .sorry.' "$OUT/challenge.txt")";
  echo "theorems in Challenge.lean: $(grep -c '^theorem' OneAgentGate/Challenge.lean)"; } > "$OUT/counts.txt"
{ for f in $(find . -name '*.lean' -not -path './.lake/*' | sort); do
    printf '%s' "$f"; for w in sorry axiom native_decide unsafe implemented_by extern opaque set_option; do printf ' %s=%s' "$w" "$(grep -cw "$w" "$f")"; done; echo; done; } > "$OUT/words.txt"
grep -n 'set_option' $(find . -name '*.lean' -not -path './.lake/*' | sort) > "$OUT/set_option.txt"
python3 -I -B tools/make_solution.py --check > "$OUT/make_solution_check.txt" 2>&1; echo "exit $?" >> "$OUT/make_solution_check.txt"
lake env lean Axioms.lean > "$OUT/axioms.txt" 2>&1; echo "exit $?" >> "$OUT/axioms.txt"
{ echo "lines: $(grep -c 'depends on axioms' "$OUT/axioms.txt")";
  echo "lines with an axiom other than propext, Classical.choice, Quot.sound:";
  grep 'depends on axioms' "$OUT/axioms.txt" | sed 's/.*\[\(.*\)\]/\1/' | tr ',' '\n' | sed 's/ //g' | grep -v -x -e propext -e Classical.choice -e Quot.sound | sort | uniq -c; echo "(end)"; } > "$OUT/axioms-summary.txt"
{ echo "== lake env leanchecker OneAgentGate.Solution"; lake env leanchecker OneAgentGate.Solution 2>&1; echo "exit $?";
  echo "== lake env leanchecker --paranoid OneAgentGate.Solution"; lake env leanchecker --paranoid OneAgentGate.Solution 2>&1; echo "exit $?";
  echo "== lake env leanchecker-paranoid OneAgentGate.Solution"; lake env leanchecker-paranoid OneAgentGate.Solution 2>&1; echo "exit $?"; } > "$OUT/leanchecker.txt"

fresh plain
cd "$ROOT/plain/lean"
lake comparator > "$OUT/comparator-plain.txt" 2>&1; echo "exit $?" >> "$OUT/comparator-plain.txt"

fresh paranoid
cd "$ROOT/paranoid/lean"
lake comparator --paranoid > "$OUT/comparator-paranoid.txt" 2>&1; echo "exit $?" >> "$OUT/comparator-paranoid.txt"

fresh json
cd "$ROOT/json/lean"
lake comparator --json > "$OUT/comparator-json.txt" 2>"$OUT/comparator-json.stderr.txt"; echo "exit $?" >> "$OUT/comparator-json.stderr.txt"
echo done
