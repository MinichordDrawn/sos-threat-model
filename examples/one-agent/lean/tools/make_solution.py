"""Writes OneAgentGate/Solution.lean from OneAgentGate/Challenge.lean.

Every statement is copied as it stands in Challenge.lean, and its `sorry` is replaced by
the proof given here, which only puts together the lemmas of OneAgentGate/Proofs/.
So the statements of the two files cannot drift apart: run this again after any change
to Challenge.lean.

    python -I -B tools/make_solution.py           write the file
    python -I -B tools/make_solution.py --check   write nothing; fail if it would change
"""
import io
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
SRC = os.path.join(HERE, "..", "OneAgentGate", "Challenge.lean")
OUT = os.path.join(HERE, "..", "OneAgentGate", "Solution.lean")

PROOFS = {
    "G1": "exact chain_found P h hl hY hc (fun A _ _ => hno A)",
    "G2_chain": "exact chain_found P h hl hY hc hr",
    "G2_chain_word": "exact chain_word P h hl hY hc hr",
    "G2_past": "exact past_found P h hl hY hc hA hAh hAY hrest",
    "G2_one": "exact one_found P hone h hl hY hc hg",
    "read_recorded": "exact read_recorded_reach P h hg hx",
    "record_grows": "exact record_grows_step P hs",
    "reader_bound": "exact reader_bound_reach P h hread hY hc hr",
    "clock_up": "exact clock_up_reach P hov hX h hs",
    "clock_under": "exact clock_under_reach P hov hX h",
    "clock_order": "exact clock_order_reach P hov hX h hl hm",
    "top_wrong_disorder": "exact top_run",
    "no_time_bound": "exact ntb_run D",
    "G1_tight_two": "exact tight_run",
    "G3": "exact once_reach P h hl hg",
    "G3_instance": "exact instance_step P hs hg",
    "G3_beneath_twice": "exact thin_run",
    "G4_vouch": """obtain ⟨m, hm1, hm2⟩ := chain_found P h hl hY hc (fun A hA _ => hr A hA)
  simp only [List.mem_append, List.mem_cons] at hm1
  rcases hm1 with hm1 | hm1 | hm1
  · exact absurd hm1 (hmid x m)
  · cases hm1
  · have hl2 : s.log = (pre ++ Event.begin W c x N :: mid) ++ Event.halt Y w :: rest := by
      rw [hl]; simp
    have hle := halt_vouch_reach P hov hr h hl2 hm1
    exact Nat.le_trans hm2 (Nat.add_le_add_right hle _)""",
    "G4_word": """obtain ⟨m, hm1, hm2⟩ := chain_word P h hl hY hc (fun A hA _ => hr A hA)
  simp only [List.mem_append, List.mem_cons] at hm1
  rcases hm1 with hm1 | hm1 | hm1
  · exact absurd hm1 (hmid x m)
  · cases hm1
  · have hl2 : s.log = (pre ++ Event.begin W c x N :: mid) ++ Event.halt Y w :: rest := by
      rw [hl]; simp
    have hle := halt_word_reach P hov hr h hl2 hm1
    exact Nat.le_trans hm2 (Nat.add_le_add_right hle _)""",
    "G4_needs_above": "exact g4_run",
    "G4_again_vouch": "exact again_vouch P hs hp hl",
    "G4_again_word": "exact again_word P hs hp hl",
    "looked_sees": "exact looked_step P hs hp hl",
    "found_after_looked": """have hq := (invLook_reach P h).log pre _ rest hl
  simpa [QLook] using hq""",
    "G5_never": """intro c N hmem
  obtain ⟨pre, rest, hl⟩ := List.append_of_mem hmem
  rcases hr with hr | ⟨hone, hg⟩
  · obtain ⟨m, hm, _⟩ := chain_found P h hl hY hc hr
    exact hnone m (by rw [hl]; simp [hm])
  · obtain ⟨m, hm, _⟩ := one_found P hone h hl hY hc hg
    exact hnone m (by rw [hl]; simp [hm])""",
    "G5_own": """have hq := (invOwn_reach P h).log pre _ rest hl
  simpa [QOwn] using hq""",
    "G5_reads": "exact reads_step P hs",
    "G6_edge": "exact edge_run",
    "reader_reads": "exact reader_reads_reach P h hread",
    "G1_tight_three": "exact tight_three_run",
    "G2_one_tight_four": "exact tight_four_run",
    "G3_beneath_twice_three": "exact three_twice_run",
    "G4_needs_above_once": "exact g4_once_run",
    "G4_needs_head_right": "exact head_wrong_run",
    "G4_needs_one_life": "exact two_lives_run",
    "one_late_write": "exact late_run",
}

HEADER = """/-
Proofs of the statements in `Challenge.lean`. Nothing outside this project is imported.

This file is written by `tools/make_solution.py` from `Challenge.lean`: every statement
is copied as it stands there, and its proof puts together the lemmas of `Proofs/`.

  Proofs/Basic.lean    a step of an observer or of a work, written out as what it changes
  Proofs/Tools.lean    every action; lists; the record; `Good`, what a word stands for
  Proofs/Local.lean    what one step keeps true of what one process holds
  Proofs/InvA.lean     the invariant behind G1, G2 and G5
  Proofs/Descent.lean  from a good word down to the looks it rests on; the bounds
  Proofs/OneStep.lean  the statements about one step
  Proofs/Own.lean      a look comes after a look step; the work's second reads
  Proofs/Once.lean     G3
  Proofs/Clock.lean    the wave as a clock, and what was recorded before a stopping
  Proofs/Runs.lean     the runs that are shown to exist
  Proofs/RunsMore.lean the runs added in the last pass: the verifier's six, and one more
  Proofs/Reader.lean   the extra: a second reader of a gate list
-/
import OneAgentGate.Proofs.Reader
import OneAgentGate.Proofs.Once
import OneAgentGate.Proofs.Clock
import OneAgentGate.Proofs.Runs
import OneAgentGate.Proofs.RunsMore

set_option linter.unusedVariables false
set_option linter.unusedSimpArgs false

"""


def build():
    text = io.open(SRC, encoding="utf-8").read()
    start = text.index("namespace OneAgent")
    body = text[start:]
    names = re.findall(r"^theorem (\S+)", body, flags=re.M)
    missing = [n for n in names if n not in PROOFS]
    extra = [n for n in PROOFS if n not in names]
    if missing or extra:
        raise SystemExit("no proof for %s; proof with no statement: %s" % (missing, extra))
    parts = re.split(r"(^theorem \S+)", body, flags=re.M)
    out = [parts[0]]
    for i in range(1, len(parts), 2):
        name = parts[i].split()[1]
        chunk = parts[i + 1]
        if chunk.count(":= by\n  sorry\n") != 1:
            raise SystemExit("statement %s does not end in one `sorry`" % name)
        chunk = chunk.replace(":= by\n  sorry\n", ":= by\n  " + PROOFS[name] + "\n")
        out.append(parts[i] + chunk)
    return HEADER + "".join(out)


def main():
    new = build()
    if "--check" in sys.argv:
        old = io.open(OUT, encoding="utf-8").read() if os.path.exists(OUT) else ""
        if old != new:
            raise SystemExit("Solution.lean is not what this script writes")
        print("Solution.lean is what this script writes")
        return
    io.open(OUT, "w", encoding="utf-8", newline="\n").write(new)
    print("wrote", OUT)


if __name__ == "__main__":
    main()
