# One Agent: the checks

The particulars behind "The checks" in `README.md`: what each check was, how it was made,
and what it found. `proof.md` has the same for the Lean proof, and `test/README.md` for
the tests.

- **The records.** Every observer records what it vouched for and the flags it held, and
  every work process records its steps, with the state each was taken from, the wave
  numbers it read and the time. `tower door check` judges every step the records still hold, which
  is the last minutes of a run. It was run before every change to the running tower was
  put in place, and on the test runs in between.
- **Runs.** The program was run and played with throughout, at up to four levels, and
  faults seen that way were mended. The changes were tried on a second tower beside the
  running one: with scripted stand-ins for the language model, which write a fixed list
  of actions, and with the real one.
- **Readings.** Twenty-four independent readings of the program, one after each batch of
  changes, and one check of this page against the program. Each reader was given the
  program before and after, the plain texts, the claims to check, and none of the working
  behind them. Many built the program and ran it, or parts of it, in harnesses of their
  own. Every reading found something. What each found was mended or is listed here as an
  edge, and the next reader was asked whether it was.
- **Tests.** The tests in `test/` run the tower in containers of their own, with a scripted
  stand-in for the language model: 479 of them. Most put in one fault and say what must
  become of it. Some test how the tower is built or the limits of what it takes, and put
  in none or several. A second image that has a shell is used to write a
  wrong value into one of the tower's own files, or to do something to its folder.
- **Fault-injection reviews.** A reviewer that had seen none of the reasoning put faults
  into a running copy of the program, one at a time, and looked for one the tower does
  not find and put right. Nineteen such reviews were made, each by a new reviewer and each
  of the program as mended after the one before. Two were cut short before they had finished, one of them before it wrote a
  report. Between them they found well over a hundred things. The first five found
  faults in the design as it stood: a wrong number that was taken once and never let go, a
  count beside the world's state that no observer checked, a single write to the world's
  own record that was believed too readily, a flag taken for a scope its raiser does not
  watch, the world's answer standing outside what the observers vouch for. From the sixth
  on, nearly everything found was in the mending made after the review before, and
  nothing was found in the older parts, which each reviewer tried again. So each change
  got a review of its own before the next full review: forty-six of them, made by reading
  the change and nothing else. From the eighth review to the seventeenth nearly every
  finding needed a shell in the container, which the program's own image does not have:
  files written, linked or planted in the tower's folder, processes started under its
  names. After the seventeenth the edge was drawn there. What the container holds is
  Docker's to keep. The tower has some defence against it built in, and a ring of its
  own on storage would be the better one. The last two reviews put in only what the
  program can be given as it is: the console's commands, what comes in from outside, the
  language model's answers, the agent's conduct, and the owner's settings. The eighteenth
  found two things, which were mended. The nineteenth found no fault that the tower does
  not find and put right. It measured one thing, which `how-it-works.md` gives under what
  the tower costs: while email streams in from outside, the agent begins fewer turns.
  The reviews ended there. Three small changes came after the last of them. Each was
  reviewed by reading, and the tests pass on them, but no full review has run since.
  What was found is mended or listed under "Where the checks stop", and the reviews'
  tests are kept with the others.
- **A model check of the gate.** A model of the gate at two levels was explored by a
  checker written for it: every order of the processes' reads and writes within small
  bounds, with stops, flags, hold-ups, orders to settle, a state changed behind the
  observers' backs, and one process doing wrong. An earlier run found a real fault, a
  coordinator that renewed its word on a vouch from an earlier cycle, which was mended.
  The last run was made on the final source: fifty-eight searches, about four and a half
  hours of them, with the process that takes the agent's turns in the model as a second
  reader of the world's gate. Three and four levels were not checked: the search is too large for the
  machine this was made on. The searches that ran to their end have one member in the
  ring. With two members and a fault they were cut off, and say only that nothing broke
  as far as they got. What it found:
  - **Held.** No step from a state that an observer doing right never vouched for. No
    step on a state changed behind the observers' backs, with any one ordinary fault. No
    step that a stopped or flagged observer did not vouch for, with its coordinator
    doing wrong. The process that takes the agent's turns takes the world's state only when every observer
    doing right has vouched for it. A stopped observer's last vouch counts for four wave
    numbers at the most when a vouch may be none behind, and five when it may be one
    behind. That is the setting and four more, which argues for nine at the program's
    own setting of five.
  - **Does not hold.** That every observer vouches for the state at the very moment of
    the step, or has vouched for it since it last came to stand. One fault of any kind
    is enough: a coordinator writes its word late, from a look made before a step, the
    step is put back, and the work steps again from the state put back on that word. The
    state is the right one, and the word is within the age the gate allows. This is what
    the Lean proof bounds, in wave numbers. And one observer doing wrong that also
    writes the work's own files can have a step taken that the others would work out for
    themselves, which "Where the checks stop" lists.
  - **Said wrongly once.** An earlier run of this model check reported the stricter
    form as holding. Its search had been cut off short of the run that breaks it, which
    the Lean work then found. The last run searched past that length.
  - **Found by reading, and mended.** A new life of the world's work that took away the
    mark of a step begun and not taken wrote a line of its own into the work file, and
    every observer then found the state changed and put the same state back: a halt with
    nothing wrong. The mark now keeps the state's own line. The four searches that can
    reach it were made again, and nothing that held broke.
  - **A second checker.** A second party, given the specification and nothing else, wrote
    a checker of its own and ran five of the settings to their end: no fault, one flag,
    one change, a stopped member, and the second reader with no fault. It came to the
    same verdict on every property in each, and to the same largest values: a race of
    one wave number, a stale vouch of four, a reader's age of two. Its shortest runs are
    a few steps longer. It makes two reads in each of the head's cycles that the first
    checker's runs leave out and the source does make, and with those reads on the first
    checker gives the same lengths. Its count of states for the smallest setting is
    about five in a hundred above the first checker's with the same reads on, and that
    difference is not accounted for. It also found places where the specification could
    be read two ways. Those now say one thing.
- **A Lean proof about a model of the gate.** A model of the gate was written in Lean from
  the source, for any number of levels, and twenty-eight statements about it were proved.
  A second party, which had seen none of that work, rebuilt it, had Lean's judge accept it
  in its sandbox, read each statement against what had been asked before reading the
  author's account of it, and compared the Lean model with the model checker on some
  2,700 runs. A reader of the author's and that second party each read the model against
  the source, and the second party found one place where they differed: two lives of one
  work process could each open the gate. The program was mended there. When the source
  was final, a last pass read the model against it rule by rule. The model did not have
  to change, and no statement did. Eight were added, which makes thirty-six. A third
  party that had seen none of that work then rebuilt it, had the judge accept all
  thirty-six, and read the new statements and the reading of the source for itself. Two
  small mendings to the source came after that pass, one before the last check and one
  after it. The author of the pass read each and found that neither touches a statement. `proof.md` says what is
  proved and what is not.
- **Two models.** The program, its own tests, the readings, the model check and the Lean
  work were made with Claude Fable 5.2. The fault-injection reviews, and the tests that
  came from them, were made by Claude Opus 5.5. A mistake that both make consistently would pass them.
