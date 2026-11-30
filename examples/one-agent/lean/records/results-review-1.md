# Review 1 of `results.md` against the artefacts

Reading only. Nothing was built, run or changed. Two comparisons of text were made by a
read-only script: the appendix against `Challenge.lean`, and the statements of `Solution.lean`
against `Challenge.lean`.

Read: `results.md`; `Challenge.lean`, `Claims.lean`, `Model.lean`, `Solution.lean`,
`axioms.txt`, `comparator.json`, `tools\make_solution.py`; `protocol-spec.md`;
`compare-output.txt`, `pgate_last_replay.txt`, `code-later-diff.md`; the lines of `code\` and
`code-later\` that sections 3, 6.2, 8 and 10 cite; `reviews\spec-review-1.md` (summary, parts A
and B), `statement-review-5.md` (parts 1, 2 and the part on `world_vouches`), and the first
lines of statement reviews 1 to 4, to see what each had read.

Not read: `brief.md`, `handback-part-1.md`, `model-check\`, `Proofs\`, `lean\Axioms.lean`,
`compare.py`, `compare_lean.lean`, `pgate_last_replay.py`.

## A. Statements the artefacts do not bear out

1. **Section 8.3.** "The author's account against the source: six places, in section 12 of
   `protocol-spec.md`." Section 12 has seven numbered items (`protocol-spec.md:576-600`);
   `spec-review-1.md:34` heads them "The seven items".

2. **First lines.** "on five fresh readings of it (`reviews\`)". The folder holds six reports.
   One reads the specification against `code\` (`spec-review-1.md:3`). Statement reviews 1 to 4
   read the specification and the Lean files and no source (`statement-review-1.md:3`,
   `-2.md:5`, `-3.md:3`, `-4.md:3`). Statement review 5 read three functions of `code-later\`
   and some twenty lines of `agent.rs` (`statement-review-5.md:5-11`). So the reading of the
   program has one fresh reading of it. The other five are readings of the statements.

3. **Section 8.4.** "the gate can open one cycle earlier than if `mine` were the state the
   cycle read. The comparison has a run of it (`hand/new-life-wrote` ...)". In that run it goes
   the other way. Lean, which follows the source, keeps `mine` = (0,0), what the new life
   wrote; the checker has (1,1), the state the cycle read (`compare-output.txt:122-123`). At
   step 24 the checker opens and Lean does not (`136-140`). The one random walk with the same
   cause that reaches a gate difference is the same way round (`R2/wrong-head-writes/5`,
   `592-593`, `625-629`). The run does show that what the new life wrote becomes `mine`
   whatever the file held. No run among the artefacts shows an earlier opening; that half is
   argued.

4. **Section 10.** "The observer's cycle (4.2 to 4.9) and `work_loop` (5.1 to 5.9) are
   unchanged text at moved line numbers." `code-later-diff.md:39-40`: the cycle is unchanged
   "but for M9" (later `main.rs:909-911`, inside the cycle). `code-later-diff.md:99-102`: the
   range 4.3 cites holds C1 to C5, and "4.9 and 6.2 are touched by M6, M7 and M8" (4.9 cites
   `restart`, `protocol-spec.md:233-235`). The rows of the table have these changes; the
   sentence under it is wider than the diff. That `work_loop` is unchanged is right
   (`code-later-diff.md:40`).

5. **Section 2**, the title "Every hypothesis" and the column "In".
   - Not in the table: `hnone` of `G5_never` (`Challenge.lean:310`); `hx` of `read_recorded`
     (`98`); `hm` of `clock_order` (`148`); the three of `G2_past` that place `A` (`hA`, `hAh`,
     `hAY`, `75`; the row says only "one wrong `A` above `Y`"); and the hypotheses that fix the
     moment: `hl` (G1, G2, G3, G4, `clock_order`, `found_after_looked`, `G5_own`), `hs`, and
     `hp` with `hl` in `G4_again_*` and `looked_sees`.
   - Wrong in "In": `checks P Y` is not in `G2_chain_word` or `G4_word`, which have `rolls`
     (`63`, `234`; the table lists `rolls` for them further down); neither `Under` nor `checks`
     is in `G5_own` or `G5_reads`. "all but the one-step statements" for `Reach`: `clock_up` is
     about one step and has it (`131-133`).

6. **Section 7.** "The six runs are proved by the kernel carrying them out (`decide +kernel`)".
   `no_time_bound` is stated for every `D` (`Challenge.lean:165`) and its proof term is
   `ntb_run D` (`make_solution.py:33`). One evaluation cannot be the whole of that proof. I
   could not read `Proofs\`, so I cannot say what is there. "163 actions" could not be checked
   either.

7. **Section 8.1.** "The checker's own search with the wave counted to 3 was cut off at runs of
   64 steps". Not in `pgate_last_replay.txt` (its only "64" is step 64, line 175), though
   `protocol-spec.md:607-609` gives that file as the source. It may be in `model-check\`, which
   I may not read. The same holds for "which the model check's write-up reports as holding with
   both mendings" (first lines, and 8.1).

## B. Loose wording

1. **Two lives: "found false" against "argued".** First lines, item 3, puts G4 and the clock
   with two lives under "Found false, or true only in a narrower form". Section 9 says "Not
   shown false by a run; argued". What the artefacts show is that the five statements carry
   `P.overlap = false` (`Challenge.lean:131`, `137`, `144`, `222`, `231`). The same for the
   "why" of that hypothesis in section 2 ("it can write a lower number over a higher one ...").
   Section 8.2, "for `code\` as frozen they hold only of runs in which no life is started again
   before its first sign of life": this is a result about the model read as one about the
   program, and "only" is not shown. "Proved only for the setting without `overlap`" is what
   there is.

2. **Runs in one fixed tower.** Each of the six runs is in one tower with `FEW` = 5
   (`Claims.lean:70-85`). The rows of section 1 for `top_wrong_disorder`, `no_time_bound`,
   `G1_tight_two` and `G4_needs_above` say "two levels" and leave out rings of three and
   `FEW` = 5. Sentences that go further than one tower:
   - first lines item 1 and section 9, "At any pace there is none";
   - first lines item 4, "at three levels or more" (one run, three levels, rings of one);
   - section 1, "Proved met exactly for d = 1 at two levels";
   - section 2 and section 4, "with a wrong observer above, numbers fall ... and the bound
     fails", "If it is above `Y`" (shown for `T` at two levels only, as section 9 says);
   - section 4, "With `T` wrong every observer's numbers can fall, every work lets go of what
     it remembers, and nothing orders looks by number" (one run, for `T0`).

   Also: all four towers have `overlap := false` (`Claims.lean:71-85`, `Challenge.lean:11-12`),
   and section 8.2 puts `code\` in the setting with `overlap`. That the runs are runs with
   `overlap` too is said in `protocol-spec.md:370-371` and is not a statement.

3. **Section 1, "Tight or not".** "For d ≥ 2 a run that meets it needs rings of two or more or
   two heads (...)". Argued. No statement and no run.

4. **Section 4.** "Each vouch or word is still one write from one look". That a vouch is of the
   look of the same cycle is not stated (`Challenge.lean:256-258`, `291-292`; section 9 says
   so). A coordinator that does not check has no look (the last part of `G4_again_word` is
   conditional, `Challenge.lean:276`).

5. **Section 3.** "A call of `world_vouches` that returns true meets the hypothesis". This is a
   sentence about the later program, by reading. The comparison itself is right
   (`code-later\...\main.rs:454`). `statement-review-5.md:147-152` names three things it rests
   on that its reader could not check, and `75-76` that the reader is not in the model.

6. **Sections 8.4 and 10, model for program.** 8.4, in bold: "It cannot let a step be taken
   that G1 to G5 forbid." Shown: G1 to G5 are proved of the model for every `wrote`
   (`Model.lean:589`, `609-611`). Section 10, "so G1, G2, G3 and G5 stand": the same. Section
   10, "it is one write": this rests on knowledge of Linux (`code-later-diff.md:175-178`,
   `331`); the closing sentence of section 10 names `spawn` only.

7. **Section 9.** "P-gate-last: ... broken by the run of 8.1 in the checker's model and in the
   Lean model". The checker's monitor judged it (`pgate_last_replay.txt:256-259`). Nothing
   judged it on the Lean side: the comparison shows only that the run is a run of the Lean
   model (`compare-output.txt:12-16`).

8. **Section 8.1, the table.** The rows speak of "its members", "the other members likewise",
   "the other two members". The run that was replayed has a ring of one, `T0` and `T00`
   (`pgate_last_replay.txt:4`, `12`). The 13 rows are the telling for the program
   (`protocol-spec.md:614-628`). The settings line says "S2" and not that S2 is a ring of one.

9. **Section 6.2.**
   - "No other difference was found". The output lists three more kinds, which the harness
     expects and does not count: `init5` 78, `letgo` 2,327, `mine-inside` 8,194 steps
     (`compare-output.txt:419-422`). `letgo` is nowhere in the write-up. The 91-step run "with
     no difference" has `mine-inside` 3 on each pass (`14`, `16`).
   - "and no difference between the Lean model and `code\`". The output cannot show that
     (`compare-output.txt:2`: neither side is the program). It is the reading.
   - "the file is not read back". True of `mine` (`main.rs:1388-1393`). The work file is read
     once more at `1396`, for the record of a step.
   - "the 10 by-hand runs made to show it". One of the five was made to reach a step of the
     checker the random walks did not (`compare-output.txt:144`, `849`).
   - Row 3, "reads no member when stopped or late". The output adds "or its own vouch does not
     count" (`427-428`).
   - Not in the output: that the checker's shapes A1 and A2 cannot be expressed; which of Lean's events
     were compared; that `T` was never stopped. Borne out by it: levels 2 only, no counter, no
     `overlap`, one wrong observer in every setting printed, the 71.

10. **Section 8.2.** "A life started again before that is not ended". Right by `main.rs:713-716`
    and `800`. Left out: `restart` returns if the life was claimed less than the grace time ago
    (`main.rs:704`, `707-709`), so the life has to be slower than that to its first sign of life
    (`spec-review-1.md:21`).

11. **Section 10, row 2.** "a watcher reads no life for `T` (`754-758`)". Those lines skip
    `life` for `T`. One read of a life file for `T` is left, `starting` at later `main.rs:763`
    (`code-later-diff.md:236`).

12. **Section 7.** "no warning in the proofs". `Solution.lean` turns two linters off
    (`Solution.lean:24-25`, `make_solution.py:98-99`).

## C. In `code-later-diff.md`, touching the specification, and not in the table of section 10

- M2: a sixth use of `FEW` (later `main.rs:454`), against section 12 item 3, which counts five
  (`code-later-diff.md:49`).
- M6: 6.1, the row on silence. M7: 4.9 (`53-54`). The row names 6.2 only.
- M8: section 10 item 9a and section 11 item 14a (`55`).
- W2: 3.6. The number of a state after a step of the agent's is another number than in the
  frozen copy (`84`). The row names 4.3 only.
- C5 and C6: section 11 item 9. C6 also 3.5, which cites the line (`76-77`).
- Part 2 (d): a live old process that the scan misses runs the rest of its cycle beside the
  new life, as in the frozen copy (`196-197`). Section 10 says the scan "passes over" it and
  not what follows. Also a `kill` that is refused, its result dropped (`191`).

The diff's hunk A1 of `agent.rs` (an unused `use` removed) is not in the table either; it
changes no behaviour.

## D. Section 7: which outputs I could see

Seen:
- `lean\axioms.txt`: 28 lines, one for each statement, each within `propext`,
  `Classical.choice`, `Quot.sound` (lines 12 and 17 lack `Quot.sound`). No `sorryAx` in any,
  which covers `Proofs\` as far as the 28 rest on it.
- `lean\comparator.json`: the same 28 names, the same three axioms.
- `compare-output.txt` and `pgate_last_replay.txt` (sections 6 and 8, not 7).

Not among the artefacts:
- any output of `lake build`, on Windows or in WSL ("33 jobs", "no warning");
- any output of `make_solution.py --check`;
- any output or log of `leanchecker` or `leanchecker-paranoid`;
- `lean\Axioms.lean` and `Proofs\`, which I may not read.

One row is hedged where the artefacts settle it. "The statements of `Solution.lean` are those
of `Challenge.lean`: by construction". Compared as text, all 28 are the same up to `:= by`,
and `Solution.lean`, `Model.lean` and `Claims.lean` hold no `sorry`, `admit`, `axiom` or
`native_decide`. `Challenge.lean` has 28 `sorry`, one for each statement.

## E. Checked and found right

- **First lines.** 28 statements; the names as listed (`G6_edge` named twice, counted once);
  every one has a proof term in `Solution.lean`; the axioms.
- **Section 1.** Each row against its statement: hypotheses, the bound as a formula, "there is
  a run" against "for every run", the tower (with B2). All 28 are in the table.
- **Appendix.** 28 blocks, the same text and order as `Challenge.lean`.
- **The bounds.** `lagRight` for d = 0 to 3 is 1, 1, 2, 2. `lagOne` is 1, 1, 2, 3.
  `lagPast(3,1)` = 3; `lagPast` of (1,0), (2,0), (2,1), (3,0), (3,2) equals `lagRight`. So the
  table, "both depths are odd" and "one case in the program's sizes" (levels 1 to 4,
  `protocol-spec.md:34`) are right.
- **Section 2.** `hbad` is not used: the proof term is
  `past_found P h hl hY hc hA hAh hAY hrest` (`Solution.lean:79`). No statement carries a lower
  limit on `levels`, `width` or `FEW`. The other rows name the right statements, apart from A5.
- **Section 6.2.** 2,212 runs; 2,200 = 40 x 5 x 11; the 91-step run twice and five by-hand
  runs twice; 418,647 / 285,396 / 686,231 / 1,600 / 1,135 / 29,917 / 6,164; 49 differing, 39
  random; 69,773 and 10,301 with 19; 19,867 (43,922 less 24,055); both directions in the
  by-hand runs; the two controls; the variant of the 91-step run ending at step 88.
- **Section 8.1.** 91 steps, each a successor; the settings; at step 91 P-gate-last broken for
  `T0` and P-gate-ever held. The 13 rows follow the replay's steps 8 to 91 in order. Every
  cited line of `main.rs`, `world.rs` and `check.rs` does what its row says, and so do `1172`,
  `961`, `1104`, `check.rs:253` and `440` in the list under the table. `spec-review-1.md:12`
  says what is quoted of it.
- **Sections 8.2, 8.3, 8.4.** `main.rs:713-716`, `800`, `1194`, `710`; `agent.rs:1499`;
  `world.rs:986`; `main.rs:1391-1393`.
- **Section 10.** Every cited line of `code-later\` (`main.rs:440-459`, `550-564`, `754-758`,
  `785-789`, `794`, `799`, `802-818`, `819`, `853`, `858`, `859`; `agent.rs:1531-1542`;
  `world.rs:164-177`, `1273`; `check.rs:319-321`, `334-340`, `344`, `349-350`, `362-363`,
  `424`). Each row describes its change as the diff does. The account of the later `restart`
  (closed, a read only, not settled, outside the source, new) is what the lines and part 2 of
  the diff say, with B6 and B11.
- **Section 3.** `x.2 + FEW >= wave` and one state for all four (`main.rs:454`); the join is
  said to be in words, as `statement-review-5.md:13-15` and `82-84` have it.

Section 6.1 was not asked for. I looked only at the rows whose lines fell in what I read for
the other sections, and found them right. Not looked at: `main.rs:195-326`, `446-454`,
`582-590`, `1510-1517`.
