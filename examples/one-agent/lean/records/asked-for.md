# What was asked for

This is what the author of the proofs was asked to prove, in the asker's words, and then
three decisions the asker made when the author reported what could and could not be true.

## What the program does, in outline

Check every word of this against the code. It is here so you know where to look.

Observer processes stand in a tree. `T` is at the top. Each observer that has members is their coordinator, and it and its three members watch one another: a ring. `T`'s three members each head a tower. Every ring at the bottom of the first tower checks one piece of work, the world. Every ring at the bottom of the other two checks the other piece of work, the agent. The processes share small files and nothing else.

Once a cycle each observer at the bottom looks at its work and, if it finds the state right, publishes a vouch: the state's step, the number for the state, and its wave number. The wave number comes down from `T`, each observer copying its coordinator's. Each coordinator publishes a word: it names a state only in a cycle in which its own look found that state right, each of its members names that state, none of those numbers is more than `FEW` behind its own wave or ahead of it, and, where a member is itself a coordinator, that member's own members name the state too. An observer that holds a flag for its own scope, or for a scope above it, is stopped: it takes its vouch or word back and gives none.

A work process reads the head of each of its towers and that head's three members: four for the world, eight for the agent. It takes a step only when every one of them names the state it is in, with a number it has not used before from that observer and no more than `FEW` behind the newest, and after it has worked out again that its own state is the state named.

## The fault model

Three cases, in this order.

1. **No fault.** Every process does what the source says. The processes run at any pace: between two file operations of one process any other may do any number.
2. **One process doing wrong.** One observer's published files (its vouch, its word, its wave number, its flags, its sign of life) hold any values at any moments, for as long as the fault likes. Every other process does what the source says. The work processes themselves are not the faulty one: a work process doing wrong is outside the gate's claim.
3. **Two processes doing wrong**, only as the edge: see G6.

Outside the claim, by the author's decision: scopes of flags beyond what stops an observer; repair (putting a state back, starting a process again, the order to settle) except as far as you need it to say what a vouch means after a state was put back; a planned leave of an observer; the page, the backdoor, the model; the contents of the checks themselves (whether an observer's look is right to find a state right is `check.rs`'s matter: take "this observer's look found this state right in this cycle" as given, and say so).

## What I want

1. **A specification of the gate protocol**, `protocol-spec.md`, in plain prose and tables, complete enough that the Lean model can be written from it alone, for a tower of any number of levels and a ring of any width: what is shared (every kind of file, who writes it, who reads it), an observer's cycle step by step, a coordinator's word and exactly what it reads for it, the wave, what stops an observer, the work's gate step by step, and what the work checks of its own state. Beside each item, the function and line in `code\tower\src\` it is taken from. Then a list of every abstraction you make and what it leaves out, and a list of every place where `code\` differs from `model-check\model-spec.md`.

2. **The model in Lean**, as definitions that follow the specification item by item, each with a comment naming the item. General in the number of levels, the width of a ring and `FEW` unless a general number costs more than it is worth: then say what was fixed and why.

3. **The theorems.** For each, the statement must be readable beside the specification. State each at what is true: the model check found that the plain form ("every observer's vouch names the state at the moment of the step") is false by a bounded race, and that the true forms are the bounded ones. I want the bounds, as functions of `FEW` and the number of levels, and I want them tight or said not to be.
   - **G1. The gate, with no fault.** When a work process begins a step from a state, every observer at the bottom of every ring beneath the heads it reads found that state right in a look no more than a stated number of wave numbers before. For any number of levels.
   - **G2. The gate, with one observer doing wrong.** The same for every observer that is not the one doing wrong, wherever in the tower the wrong one is: at the bottom, a coordinator in the middle, a head the work reads, a member the work reads, or `T`. Say exactly what the wrong one can and cannot cause. If `T` doing wrong is different (its wave is everyone's clock), say how.
   - **G3. No word twice.** A work process never opens its gate twice on the same instance of a vouch or word from an observer that is not doing wrong.
   - **G4. A stopped observer.** After an observer that is not doing wrong is stopped by a flag, a step that needs its vouch or its word is taken at most a stated number of wave numbers later, and none after that until it is no longer stopped and has looked again.
   - **G5. A changed state.** If the work's state is changed behind the observers' backs to a state no look finds right, no step is taken from the changed state.
   - **G6. The edge is where it is said to be.** Two coordinators doing wrong, one the head and one its member, with one observer beneath that member stopped: a step is taken that the stopped observer's ring did not vouch for. A concrete run, as a proved counterexample, so that "one process doing wrong" is shown to be tight. And the same with only one of the two doing wrong is covered by G2.

   If a theorem is false as stated, that is the most important thing you can find. Give the counterexample as a step-by-step table, and say which lines of the source it runs through, so that it can be tried in the program. Never weaken a statement silently to make it provable: every hypothesis a theorem carries must be listed in the write-up with the reason it is there. The model check's results (`model-check\results.md`) record races and bounds it met: your theorems should agree with them or say why not.

## Three decisions made after the author's first report

The author reported, before proving anything, that three things in the wording above could
not be had, and the asker accepted these forms:

1. **Bounds are in wave numbers that processes hold and write, not in the top observer's
   count or in time.** The author said that with processes running at any pace no bound
   in time can hold, and gave a statement of that (`no_time_bound`).
2. **G4 is claimed only where the stopped observer and every observer above it up to the
   top do right.** The author gave a run in which it fails with the top observer doing
   wrong (`G4_needs_above`). With a wrong observer above, G2 is what is claimed.
3. **A stronger property that an earlier model check had reported as holding, "P-gate-last"
   (every observer the work reads either names the state now, or named it last), is not
   claimed.** The author gave a run of 91 steps that breaks it and none of G1 to G6.

The asker also told the author of one later change in the program: the agent's work now
reads the world's gate list too, before it takes the world's answer to its action, and
asked for a statement about such a second reader if one carried over cheaply.

## What the last pass was asked to do (later)

When the program's source was final, a last pass of the proof was asked for, of a new
author who had seen none of the earlier reasoning:

1. Read the model against the final source, rule by rule, and say for every rule whether
   the final source still does what the model says. Three things in particular: whether
   two lives of one observer, or of one work process, can still run at once, and what
   that does to G3 and G4; whether the statements about a second reader of a gate list
   cover `world_seen`, by which the agent's process now begins a turn, a reorientation
   and the telling of a halt, and one more statement for it if it helped; and whether the
   run of 91 steps is still a run of the model and of the source.
2. Fold in, as statements proved through the judge, six results that the earlier
   independent check had made on the side: tightness of the bound at depth 2 (three
   levels); tightness of the one-wrong bound at depth 3 (four levels); the
   `G3_beneath_twice` point in the program's own shape (rings of three); a cleaner form
   of `G4_needs_above`; G4 false with two lives and nobody doing wrong; and G4 false with
   a head doing wrong.
3. Correct one comment, on `G5_never`.
4. Leave the twenty-eight earlier statements as they were unless the reading under 1
   said otherwise, add no hypothesis without saying so, and have the sandboxed judge
   accept everything again.

After the pass, one small mending went into the source, in the look through the tower's
own folder (`strays` in `main.rs`): a claim of a life that its writer left under two
names, by being ended between linking it and removing the file beside it, is now kept as
the tower's own, where before it was taken away. The author was asked whether that bears
on any statement and said that it does not; `code\` here has that mending in it.
