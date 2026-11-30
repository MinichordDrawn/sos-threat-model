"""Fault-injection review 1: faults the tower is meant to find and put right.

Each test puts one fault in a tower that is up and calm, and fails while the program
handles it wrongly. The faults in the tower's own state files are played as gate.py plays
a coordinator's word: by a shell loop in the second image, `oatest-tower-shell`, which
stands for one process that has gone wrong for a while and is then right again.

The tests that fail on the program as it stood (27 November 2026), each 3 of 3 runs:

  wave_T0_too_high_L2, wave_T1_too_high_L3, wave_T01_too_high_L3, wave_T_too_high_L2,
  wave_T0_little_ahead_L2   a wave number too high, for a moment: the work beneath it
                            never steps again, and no flag is raised
  word_far_ahead_restart_L3 a coordinator's false word with a wave number far ahead: it is
                            found and started again, and the new life never gives its word
                            again, so the work never steps again
  false_flag_T00_L2         a flag line in an observer's flag file that it never raised:
                            it stays in the file, and the tower shows it held, for good

The others passed: they record what was tried and held (other state files, slowed
processes), and the README's two coordinators, one above the other, run.

    python hunt_1.py            all of them
    python hunt_1.py --list     their names, one line each
    python hunt_1.py -k wave -v one of them, with notes

Standard library only. Needs Docker, the image oatest-tower, and oatest-tower-shell
(python gate.py --build makes it).
"""

import sys
import time

import gate as G
from harness import DIR, TESTS, agent_work, gate, main, test, world_work

del TESTS[:]  # gate.py's own tests are not run from this file

# A wave number written into one observer's wave file, far ahead of the top observer's
# count, for MS milliseconds, many times a second. Then the file is given back the top
# observer's own number, as the process that went wrong would write it once it is right.
WAVE = r'''cd TOWERDIR
w=$(cat wave/T); big=$((w + AHEAD))
end=$(( $(date +%s%N) / 1000000 + MS ))
MARK
while [ $(( $(date +%s%N) / 1000000 )) -lt $end ]; do
  echo $big > wave/.NAME.oatest && mv wave/.NAME.oatest wave/NAME
done
cat wave/T > wave/.NAME.oatest && mv wave/.NAME.oatest wave/NAME
MARK
'''.replace("TOWERDIR", DIR).replace("MARK", G.MARK)

# One coordinator's word, naming the state the work's own file names, but with a wave
# number far ahead of its coordinator's, for SECS seconds. Then the loop ends and the
# coordinator's own process is left to write its word.
FAR_LIAR = r'''cd TOWERDIR
end=$(( $(date +%s) + SECS ))
MARK
while [ $(date +%s) -lt $end ]; do
  i=0; while [ $i -lt 40 ]; do
    read s h rest < work/WORK; read w < wave/ABOVE
    echo "$s $h $((w + AHEAD))" > roll/.NAME.oatest && mv roll/.NAME.oatest roll/NAME
    i=$((i+1))
  done
done
MARK
'''.replace("TOWERDIR", DIR).replace("MARK", G.MARK)

# A flag line written into one observer's flag file for MS milliseconds, as if that
# observer had raised it. Then the loop ends: the observer's own process is left to write
# its flag file.
FLAG = r'''cd TOWERDIR
end=$(( $(date +%s%N) / 1000000 + MS ))
MARK
while [ $(( $(date +%s%N) / 1000000 )) -lt $end ]; do
  echo "LINE" > flag/.NAME.oatest && mv flag/.NAME.oatest flag/NAME
done
MARK
'''.replace("TOWERDIR", DIR).replace("MARK", G.MARK)


def shell_and_wait(tw, script, mark, secs):
    tw.sh(script, detach=True)
    got = tw.wait(lambda: G.marks(tw, mark)[1] and G.marks(tw, mark), secs)
    return got


def goes_on(t, tw, work, mark, k, secs=20):
    """Something for the work to do, and whether it is done: three files put from outside
    for the world, or two actions for the agent."""
    if work == world_work(tw.levels):
        for i in range(3):
            tw.you("put /work/h%d-%d.txt" % (k, i), "Text.")
        ok = tw.wait(lambda: all(tw.file("/work/h%d-%d.txt" % (k, i)) is not None for i in range(3)), secs)
    else:
        before = tw.steps()[work]
        tw.script.then("say after one", "say after two")
        tw.release_agent()
        ok = tw.wait(lambda: tw.steps()[work] >= before + 2, secs)
    return bool(ok)


def report(t, tw, mark, what):
    seen = tw.seen(mark)
    flags = sorted({"%s for %s: %s %s" % (f[1], f[2], f[3], f[4]) for f in seen.flags})
    t.note("%s. Flags: %s. HALT: %s. Started again: %s. Put back: %s" % (
        what, flags[:8], {w: [(h[0].t, h[2].t if h[2] else None) for h in hs] for w, hs in seen.halts.items()},
        [x[0].raw for x in seen.started][:6], [x[0].raw for x in seen.put_back][:6]))
    return seen


# ---------------------------------------------------------------- a wave number too high

def wave_too_high(t, levels, name, ms=300, ahead=1000000):
    """One observer's wave file holds a number far ahead of the top observer's for a moment."""
    with t.tower(levels=levels, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        mark = tw.state()["logn"]
        got = shell_and_wait(tw, WAVE.replace("NAME", name).replace("MS", str(ms)).replace("AHEAD", str(ahead)), mark, 10)
        t.need(got, "the shell loop for wave/%s runs and ends" % name, tw.seen(mark).tail(8))
        waves = {n: tw.cat("wave", n).strip() for n in ("T", name)}
        works_hit = [world_work(levels)] if name[1:2] == "0" else [agent_work(levels)] if name != "T" else [world_work(levels), agent_work(levels)]
        ok = {w: goes_on(t, tw, w, mark, i) for i, w in enumerate(works_hit)}
        time.sleep(1.0)
        below = sorted(n for n in tw.sh("ls %s/wave" % DIR)[1].split() if n.startswith(name) and not n.startswith("."))[:6]
        stuck = {n: tw.cat("wave", n).strip() for n in below}
        seen = report(t, tw, mark, "wave/%s held %d ahead of T for %d ms; afterwards wave/T %s and wave/%s %s; beneath it: %s" % (
            name, ahead, ms, tw.cat("wave", "T").strip(), name, tw.cat("wave", name).strip(), stuck))
        t.note("just after the loop: %s" % waves)
        for w, k in ok.items():
            t.expect(k, "%s takes steps again once wave/%s holds the top observer's number again" % (w, name),
                     "no step in 20 s; HALT lines: %s; status:\n%s" % ({x: len(h) for x, h in seen.halts.items()}, tw.status()[-900:]))
        t.expect(seen.flags or all(k for k in ok.values()), "an observer raises a flag for what stops the work", "no flag in the log")
        t.expect(tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 5), "the tower is calm again: every work working", tw.status()[-600:])


@test
def wave_T0_too_high_L2(t):
    """The wave file of T0, the head of the world's tower, holds a number a million ahead of the top observer's for 0.3 s, then the top observer's own number again (two levels): the world's work must take steps again."""
    wave_too_high(t, 2, "T0")


@test
def wave_T1_too_high_L3(t):
    """The wave file of T1, the head of the agent's first tower, holds a number a million ahead of the top observer's for 0.3 s, then the right number again (three levels): the agent's work must take steps again."""
    wave_too_high(t, 3, "T1")


@test
def wave_T01_too_high_L3(t):
    """The wave file of T01, a coordinator at the bottom of the world's tower that the world's work reads, holds a number a million ahead for 0.3 s, then the right number again (three levels): the world's work must take steps again."""
    wave_too_high(t, 3, "T01")


@test
def wave_T_too_high_L2(t):
    """The top observer's own wave file holds a number a million ahead of its count for 0.3 s (two levels); the top observer writes its own count over it every cycle: both pieces of work must take steps again."""
    wave_too_high(t, 2, "T")


@test
def wave_T0_little_ahead_L2(t):
    """The wave file of T0 holds a number 3000 ahead of the top observer's (about 100 s of its count) for 0.3 s (two levels): the world's work must take steps again within 20 s."""
    wave_too_high(t, 2, "T0", ahead=3000)


# ---------------------------------------------------------------- a coordinator's word, far ahead

@test
def word_far_ahead_restart_L3(t):
    """T00 says for 2 s that everything beneath it vouches for the world's state, with a wave number a million ahead (three levels). It is found ('word not true') and started again. The new life must give its word again once the loop has ended."""
    with t.tower(levels=3, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        mark = tw.state()["logn"]
        got = shell_and_wait(tw, FAR_LIAR.replace("SECS", "2").replace("WORK", world_work(3)).replace("ABOVE", "T0").replace("NAME", "T00").replace("AHEAD", "1000000"), mark, 15)
        t.need(got, "the shell loop for roll/T00 runs and ends", tw.seen(mark).tail(8))
        ok = goes_on(t, tw, world_work(3), mark, 0)
        seen = report(t, tw, mark, "roll/T00 false and far ahead for 2 s; roll/T00 afterwards %r" % tw.cat("roll", "T00"))
        t.expect(any(f[3] == "word not true" and f[4] == "T00" for f in seen.flags), "the false word of T00 is found", "no 'word not true T00' flag")
        t.expect(ok, "the world's work takes steps again after the loop has ended", "no step in 20 s; roll/T00 %r; status:\n%s" % (tw.cat("roll", "T00"), tw.status()[-900:]))
        t.expect(tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 5), "the tower is calm again", tw.status()[-600:])


# ---------------------------------------------------------------- a flag that was never raised

def false_flag(t, levels, name, scope, ms=300, count="999999999 1"):
    with t.tower(levels=levels, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        mark = tw.state()["logn"]
        line = "%s %s %s own forged detection %s" % (scope, name, count, name)
        got = shell_and_wait(tw, FLAG.replace("LINE", line).replace("NAME", name).replace("MS", str(ms)), mark, 10)
        t.need(got, "the shell loop for flag/%s runs and ends" % name, tw.seen(mark).tail(8))
        calm = tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 15)
        report(t, tw, mark, "flag/%s held a flag for %s it never raised, for %d ms" % (name, scope, ms))
        t.expect(calm, "the tower is calm again within 15 s after the false flag's loop ends: no observer is shown holding a flag", tw.status()[-700:])
        t.expect((tw.cat("flag", name) or "").strip() == "", "flag/%s holds no flag once its own process writes it again" % name, repr(tw.cat("flag", name)))
        return tw


@test
def false_flag_T00_L2(t):
    """The flag file of T00 holds, for 0.3 s, a flag for its ring's scope that it never raised (two levels): afterwards the tower must be calm and the file must hold what T00 itself holds, nothing."""
    false_flag(t, 2, "T00", "T0")


# ---------------------------------------------------------------- other state files, tried and held

# A state file written over with TEXT (a shell word, worked out each time) for MS milliseconds.
OVER = r'''cd TOWERDIR
end=$(( $(date +%s%N) / 1000000 + MS ))
MARK
while [ $(( $(date +%s%N) / 1000000 )) -lt $end ]; do
  read s h rest < work/WORK; read w < wave/T
  echo "TEXT" > KIND/.NAME.oatest && mv KIND/.NAME.oatest KIND/NAME
done
MARK
'''.replace("TOWERDIR", DIR).replace("MARK", G.MARK)


def state_file(t, levels, kind, name, text, work, ms=300):
    with t.tower(levels=levels, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        files = tw.files()
        mark = tw.state()["logn"]
        got = shell_and_wait(tw, OVER.replace("KIND", kind).replace("NAME", name).replace("TEXT", text).replace("MS", str(ms)).replace("WORK", work), mark, 10)
        t.need(got, "the shell loop for %s/%s runs and ends" % (kind, name), tw.seen(mark).tail(8))
        calm = tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 15)
        report(t, tw, mark, "%s/%s written as %r for %d ms" % (kind, name, text, ms))
        t.expect(calm, "the tower is calm again", tw.status()[-600:])
        t.eq(tw.files(), files, "the world's files")
        t.expect(goes_on(t, tw, world_work(levels), mark, 9, 15), "the world's work takes steps again", tw.status()[-600:])
        rc, out = tw.check()
        t.expect(rc == 0, "the records check finds nothing wrong", out[-600:])


@test
def beat_wrong_life_L2(t):
    """The sign of life of T01 names a life it does not have and process 1, for 0.3 s (two levels): found, started again, calm."""
    state_file(t, 2, "beat", "T01", "9 1 1", "WT0")


@test
def vouch_far_ahead_L2(t):
    """The vouch of T01 names the world's state with a wave number a million ahead, for 0.3 s (two levels): calm again afterwards."""
    state_file(t, 2, "vouch", "T01", "$s $h $((w + 1000000))", "WT0")


@test
def vouch_other_state_L2(t):
    """The vouch of T01 names another state with a fresh wave number, for 0.3 s (two levels): calm again afterwards."""
    state_file(t, 2, "vouch", "T01", "$((s + 1)) 12345 $w", "WT0")


@test
def work_file_wrong_L2(t):
    """The world's own work file names a step ahead and another number, for 0.3 s (two levels): found, put back, calm."""
    state_file(t, 2, "work", "WT0", "$((s + 1)) 12345", "WT0")


@test
def roll_far_ahead_L3(t):
    """The word of T01 names no state, with a wave number a million ahead, for 0.3 s (three levels): no detection is needed, and the word must come back."""
    state_file(t, 3, "roll", "T01", "- - $((w + 1000000))", "WT00")


# ---------------------------------------------------------------- a process slowed

def slowed(t, levels, name, rounds=25, stop=0.12, run=0.08):
    """One process slowed: paused for about four cycles, let run for two or three, over and
    over, while work comes in. Nothing may be lost or taken from a wrong state."""
    ww, aw = world_work(levels), agent_work(levels)
    with t.tower(levels=levels, shell=False) as tw:
        tw.hold_agent()
        st = tw.state()
        files = tw.files(st)
        mark = st["logn"]
        tw.script.then(*["say slow %d" % i for i in range(8)])
        tw.release_agent()
        for i in range(rounds):
            tw.door("pause %s" % name)
            if i % 3 == 0:
                tw.you("put /work/s%d.txt" % (i // 3), "Text %d." % (i // 3))
            time.sleep(stop)
            tw.door("resume %s" % name)
            time.sleep(run)
        n = (rounds + 2) // 3
        tw.wait(lambda: tw.script.left() == 0, 20)
        tw.hold_agent()
        ok = tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 20)
        seen = report(t, tw, mark, "%s slowed %d times (%.2f s stopped, %.2f s running)" % (name, rounds, stop, run))
        t.expect(ok, "the tower is calm afterwards", tw.status()[-600:])
        now = tw.files()
        want = dict(files)
        for i in range(n):
            want["/work/s%d.txt" % i] = "Text %d.\n\n(Your answer file /answers/s%d.txt holds 1200 characters.)" % (i, i)
            want["/answers/s%d.txt" % i] = ""
        now.pop("/notebook/incidents.txt", None)
        want.pop("/notebook/incidents.txt", None)
        foreign = sorted(k for k in now if k not in want or now[k] != want[k])
        lost = sorted(k for k in want if k not in now)
        t.expect(not foreign and not lost, "every file is what it was or one of the %d put from outside, whole, and none is lost" % n, (foreign[:6], lost[:6]))
        did = [a for l, a in seen.agent_did()]
        given = tw.script.actions_given()
        mine = [a for a in did if a != "log" and not a.startswith("append /notebook/incidents.txt ")]
        t.expect(all(a in given for a in mine) and len(mine) == len(set(mine)), "every action the world took from the agent is one its model gave, none twice", (did, given))
        rc, out = tw.check()
        t.expect(rc == 0, "the records check finds nothing wrong", out[-700:])


@test
def slowed_world_work_L2(t):
    """The world's work process slowed, paused for about four cycles at a time and let run, twenty-five times while files and the agent's actions come in (two levels)."""
    slowed(t, 2, "WT0")


@test
def slowed_agent_work_L2(t):
    """The agent's work process slowed in the same way while it hands in actions (two levels)."""
    slowed(t, 2, "WT1")


@test
def slowed_T00_L3(t):
    """T00, a coordinator at the bottom of the world's tower whose word the world's work reads, slowed in the same way (three levels)."""
    slowed(t, 3, "T00")


@test
def slowed_edge_T0_L2(t):
    """T0 slowed with stops of 0.19 s, just under the six cycles of silence, fifteen times (two levels)."""
    slowed(t, 2, "T0", rounds=15, stop=0.19, run=0.1)


@test
def slowed_edge_world_work_L2(t):
    """The world's work process slowed with stops of 0.19 s, just under the six cycles of silence, fifteen times (two levels)."""
    slowed(t, 2, "WT0", rounds=15, stop=0.19, run=0.1)


@test
def slowed_T0_L2(t):
    """T0, the head of the world's tower, slowed in the same way (two levels)."""
    slowed(t, 2, "T0")


# ---------------------------------------------------------------- two coordinators, one above the other

def two_liars(t, levels, upper, lower, fault, secs=7):
    """The README's claim, run: two coordinators, one directly above the other, both say
    that everything beneath them vouches while an observer beneath the lower is ended or
    paused. A step taken on their word must still be found wrong and put back, and no step
    may be taken from a state that is not the work's own."""
    work = G.work_of(levels, lower)
    ww = world_work(levels)
    with t.tower(levels=levels, shell=True) as tw:
        tw.hold_agent()
        st = tw.state()
        files = tw.files(st)
        mark = st["logn"]
        G.liar(tw, upper, secs)
        G.liar(tw, lower, secs)
        if work == ww:
            for i in range(4):
                tw.you("put /work/c%d.txt" % i, "Text %d." % i)
        else:
            tw.script.then("say one", "say two", "say three", "say four")
            tw.release_agent()
        tw.door(fault)
        if work == ww:
            for i in range(4, 12):
                tw.you("put /work/c%d.txt" % i, "Text %d." % i)
        time.sleep(secs + 0.5)
        ok = tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 20)
        seen = tw.seen(mark)
        rec = tw.records()
        t0 = next((l.t for l, w in seen.door if not w.startswith("resume")), None)
        t.need(t0 is not None, "the log has the backdoor's line for '%s'" % fault, [w for l, w in seen.door])
        flags = sorted({"%s for %s: %s %s" % (f[1], f[2], f[3], f[4]) for f in seen.flags})
        steps = G.own_state(t, tw, rec, work, lower, t0, t0 + secs)
        flagged = G.under_flag(rec, levels, work, lower, steps)
        t.note("'%s' with %s and %s both saying that everything beneath them vouches. Flags: %s" % (fault, upper, lower, flags[:10]))
        t.note("%s took %d steps in the %d s after it, %d of them while an observer beneath %s held a flag that stops it. HALT lines: %s. Put back: %s. Goes on from: %d. Started again: %s. Settled: %d" % (
            work, len(steps), secs, len(flagged), lower, {w: [(h[0].t, h[2].t if h[2] else None) for h in hs] for w, hs in seen.halts.items()},
            [x[0].raw for x in seen.put_back][:8], len(seen.goes_on), [x[0].raw for x in seen.started][:6], len(seen.settled)))
        rc, out = tw.check()
        t.note("`tower door check` afterwards: exit code %d; %s" % (rc, "; ".join(l.strip() for l in out.splitlines() if l.startswith("  ") or "WRONG" in l or "nothing wrong" in l)[:600]))
        t.expect(ok, "when both coordinators say only what is so again, the tower is calm", tw.status()[-600:])
        now = tw.files()
        if work == ww:
            want = dict(files)
            for i in range(12):
                want["/work/c%d.txt" % i] = "Text %d.\n\n(Your answer file /answers/c%d.txt holds 1200 characters.)" % (i, i)
                want["/answers/c%d.txt" % i] = ""
            last = None
            for _ in range(12):
                now = tw.files()
                if now == want or now == last:
                    break
                last = now
                time.sleep(1.0)
            foreign = sorted(k for k in now if k not in want or now[k] != want[k])
            t.expect(not foreign, "nothing is in the world that a step did not put there", foreign[:8])
            lost = sorted(k for k in want if k not in now)
            t.note("LOST: %s" % lost if lost else "all twelve files put from outside are in the world at the end")
        else:
            now.pop("/notebook/incidents.txt", None)
            t.eq(now, files, "the world's files, but for the agent's own write-up of a halt")
            did = [a for l, a in seen.agent_did()]
            given = tw.script.actions_given()
            mine = [a for a in did if a != "log" and not a.startswith("append /notebook/incidents.txt ")]
            t.expect(all(a in given for a in mine) and len(mine) == len(set(mine)), "every action the world took from the agent is one its model gave, none twice", (did, given))
            t.note("the agent's model gave %s; the world took %s" % (given, did))


@test
def two_coordinators_world_L3(t):
    """The README's two coordinators, run: T0 and T00 both say that everything beneath them vouches, and T000 is ended (three levels, world's tower)."""
    two_liars(t, 3, "T0", "T00", "kill T000")


@test
def two_coordinators_world_thrice_L3(t):
    """The same three times more. In some runs the rings that check the world come to hold states two steps apart, which the order to settle has to bring together: about one run in three before that was mended."""
    for _ in range(3):
        two_liars(t, 3, "T0", "T00", "kill T000")


@test
def two_coordinators_world_pause_L3(t):
    """The same with T000 paused instead of ended (three levels, world's tower)."""
    two_liars(t, 3, "T0", "T00", "pause T000")


@test
def two_coordinators_agent_L3(t):
    """T1 and T12 both say that everything beneath them vouches, and T121 is ended, while the agent has actions to hand in (three levels)."""
    two_liars(t, 3, "T1", "T12", "kill T121")


@test
def two_coordinators_deep_L4(t):
    """T01 and T010 both say that everything beneath them vouches, and T0102 is ended (four levels, world's tower): T01 is read by the work, T010 is not."""
    two_liars(t, 4, "T01", "T010", "kill T0102")


two_coordinators_deep_L4.alone = True


if __name__ == "__main__":
    sys.exit(main("hunt_1.py: fault-injection review 1", shell=True))
