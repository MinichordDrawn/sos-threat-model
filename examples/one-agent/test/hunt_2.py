"""Fault-injection review 2: faults the tower is meant to find and put right.

Each test puts one fault in a tower that is up and calm, and fails while the program
handles it wrongly. Faults in the tower's own state files are played as gate.py and
hunt_1.py play them: by a shell in the second image, `oatest-tower-shell`, which stands
for one process that has gone wrong for a while and is then right again.

The tests that fail on the program as it stood (27 November 2026):

  taken_count_low_L2         one write of the third line of the world's work file, the
                             count of the agent's actions taken, one lower: the world takes
                             the agent's last action a second time, and no flag (4 of 4)
  taken_count_high_L2        the same line five higher: the world never takes the agent's
                             next action, no flag, and the tower shows itself calm (4 of 4)
  killall_while_stepping_L2  killall while the world steps: about one killall in thirty
                             lands in the middle of a step, and the world never works again
                             (3 of 3 runs, at killall 24, 41 and 25)
  work_file_step_held_L2     the world's work file names another step for 3 s: the order
                             to settle takes it as it stands, and it stays (4 of 4)

The others passed: they record what was tried and held.

    python hunt_2.py            all of them
    python hunt_2.py --list     their names, one line each
    python hunt_2.py -k taken -v

Standard library only. Needs Docker, the image oatest-tower, and oatest-tower-shell
(python gate.py --build makes it).
"""

import re
import sys
import time

import gate as G
from harness import DIR, TESTS, agent_work, gate, main, test, world_work

del TESTS[:]  # gate.py's own tests are not run from this file


def shell_and_wait(tw, script, mark, secs):
    """Runs a shell script that marks its beginning and end in the log, and waits for both marks."""
    tw.sh(script, detach=True)
    return tw.wait(lambda: G.marks(tw, mark)[1] and G.marks(tw, mark), secs)


def report(t, tw, mark, what):
    seen = tw.seen(mark)
    flags = sorted({"%s for %s: %s %s" % (f[1], f[2], f[3], f[4]) for f in seen.flags})
    t.note("%s. Flags: %s. HALT: %s. Started again: %s. Put back: %s" % (
        what, flags[:8], {w: [(h[0].t, h[2].t if h[2] else None) for h in hs] for w, hs in seen.halts.items()},
        [x[0].raw for x in seen.started][:6], [x[0].raw for x in seen.put_back][:6]))
    return seen


# ---------------------------------------------------------------- the world's count of the agent's actions
#
# The world's work file holds, in its third line, the number of the agent's last action
# that the world has taken (world.rs, taken_of). The observers of the world compare the
# step and the number for the files (check.rs, `same`), not that line. The world takes the
# agent's handed-in action when its number is higher than that line's.

# The third line of the world's work file written once with another number: the same
# first two lines, as the world wrote them, and the count changed by DELTA.
TAKEN = r'''cd TOWERDIR
MARK
{ IFS= read -r l1; IFS= read -r l2; IFS= read -r l3; } < work/WORK
printf '%s\n%s\n%s' "$l1" "$l2" "$((l3 + DELTA))" > work/.WORK.oatest && mv work/.WORK.oatest work/WORK
MARK
'''.replace("TOWERDIR", DIR).replace("MARK", G.MARK)


def taken_count(t, delta, then):
    ww, aw = world_work(2), agent_work(2)
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the agent's action", tw.status())
        mark0 = tw.state()["logn"]
        # One action of the agent that changes a file, taken by the world.
        tw.script.then("append /notebook/twice.txt one line")
        tw.release_agent()
        t.need(tw.wait(lambda: tw.file("/notebook/twice.txt") == "one line", 15), "the world takes the agent's action", tw.seen(mark0).tail(10))
        # The agent goes on to its next turn and is held there: its last action stays handed in.
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        before = tw.cat("work", ww)
        files = tw.files()
        mark = tw.state()["logn"]
        got = shell_and_wait(tw, TAKEN.replace("WORK", ww).replace("DELTA", str(delta)), mark, 10)
        t.need(got, "the shell writes the work file once", tw.seen(mark).tail(8))
        after = tw.cat("work", ww)
        t.note("work/%s before: %r; just after the write: %r" % (ww, before, after))
        then(tw, mark, files)


@test
def taken_count_low_L2(t):
    """The world's work file says, for a moment, that the agent's last action is one fewer than the world has taken: one write of its third line, the first two as they were (two levels). The agent's action must not be carried out twice, or the change must be found."""
    taken_count(t, -1, lambda tw, mark, files: low_after(t, tw, mark))


def low_after(t, tw, mark):
    if True:
        time.sleep(2.0)
        seen = report(t, tw, mark, "the third line of the world's work file lowered by one")
        did = [a for l, a in seen.agent_did()]
        t.note("the world took from the agent after the write: %s; work file now %r" % (did, tw.cat("work", world_work(2))))
        t.expect(tw.file("/notebook/twice.txt") == "one line", "the agent's one append is in /notebook/twice.txt once",
                 "/notebook/twice.txt is %r" % tw.file("/notebook/twice.txt"))
        t.expect(not did or seen.flags, "the world takes no action of the agent's again, or an observer raises a flag", "no flag; taken again: %s" % did)
        rc, out = tw.check()
        t.note("records check: exit %d; %s" % (rc, out.strip().splitlines()[-1] if out.strip() else ""))


@test
def taken_count_high_L2(t):
    """The world's work file says, for a moment, that the agent's last action is five more than the world has taken: one write of its third line (two levels). The agent's next action must still be taken by the world, or the change must be found."""
    taken_count(t, 5, lambda tw, mark, files: high_after(t, tw, mark))


def high_after(t, tw, mark):
    if True:
        aw = agent_work(2)
        steps = tw.steps()[aw]
        tw.script.then("say after the count")
        tw.release_agent()
        ok = tw.wait(lambda: any(a == "say after the count" for l, a in tw.seen(mark).agent_did()), 25)
        seen = report(t, tw, mark, "the third line of the world's work file raised by five")
        t.note("the agent's work stepped from %d to %d; the world's work file now %r" % (steps, tw.steps()[aw], tw.cat("work", world_work(2))))
        t.expect(ok or seen.flags, "the world takes the agent's next action within 25 s, or an observer raises a flag",
                 "no flag, and the action is not taken; status:\n%s" % tw.status()[-700:])
        t.expect(tw.calm(), "the tower shows itself calm", tw.status()[-500:])


# ---------------------------------------------------------------- every process ended while the world steps
#
# `killall` ends every observer and both work processes at once. The new lives of the
# observers hold no state of the work (check.rs, `seen` is None). If the world's work
# process was ended in the middle of a step, its work file keeps the mark of a step.

def killall_while_stepping(t, levels, tries):
    ww = world_work(levels)
    with t.tower(levels=levels, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the first killall", tw.status())
        k = 0
        for i in range(tries):
            # The world has things to take: it steps every few cycles.
            for j in range(5):
                tw.you("put /work/k%d-%d.txt" % (i, j), "Text.")
            time.sleep(0.25)
            mark = tw.state()["logn"]
            tw.door("killall")
            k += 1
            if tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 8):
                continue
            # Not working again in 8 s: what stands.
            work = tw.cat("work", ww)
            time.sleep(20)
            seen = report(t, tw, mark, "killall number %d" % k)
            t.note("work/%s 20 s later: %r" % (ww, tw.cat("work", ww)))
            t.expect(tw.calm(), "after killall number %d the world's work is working again (the README: within about a second)" % k,
                     "not working 28 s later; work/%s %r; status:\n%s" % (ww, work, tw.status()[-800:]))
            return
        t.note("%d killalls while the world took things from outside: each time all the work was working again within 8 s" % k)


@test
def killall_while_stepping_L2(t):
    """Every process but the top one ended at once, over and over, while the world takes things from outside (two levels): every time, both pieces of work must be working again."""
    killall_while_stepping(t, 2, 60)


# ---------------------------------------------------------------- a work file wrong for a few seconds
#
# The world's work file names, for SECS seconds, the step the world is at plus SHIFT, with
# the number for its files as they are, and its other lines as they were. The observers
# put it back again and again; their flag stands too long; the observers one level up
# order the ring to settle "on the work as it stands, if it agrees with the record the
# work itself keeps" (README, "How a halt ends").
STEPFILE = r"""cd TOWERDIR
{ IFS= read -r l1; IFS= read -r l2; IFS= read -r l3; } < work/WORK
set -- $l1; s=$1; h=$2
end=$(( $(date +%s%N) / 1000000 + MS ))
MARK
while [ $(( $(date +%s%N) / 1000000 )) -lt $end ]; do
  printf '%s %s\n%s\n%s' "$((s + SHIFT))" "$h" "$l2" "$l3" > work/.WORK.oatest && mv work/.WORK.oatest work/WORK
done
MARK
""".replace("TOWERDIR", DIR).replace("MARK", G.MARK)


def work_file_held(t, levels, shift, ms):
    ww = world_work(levels)
    with t.tower(levels=levels, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        files = tw.files()
        before = tw.cat("work", ww)
        mark = tw.state()["logn"]
        got = shell_and_wait(tw, STEPFILE.replace("WORK", ww).replace("SHIFT", str(shift)).replace("MS", str(ms)), mark, ms / 1000 + 10)
        t.need(got, "the shell loop for work/%s runs and ends" % ww, tw.seen(mark).tail(8))
        calm = tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 15)
        seen = report(t, tw, mark, "work/%s named step + %d for %d ms" % (ww, shift, ms))
        after = tw.cat("work", ww)
        t.note("work/%s before: %r; afterwards: %r; settled: %s" % (ww, before, after, [l.raw for l in seen.settled][:4]))
        t.expect(calm, "the tower is calm again", tw.status()[-600:])
        t.eq(after, before, "the world's work file afterwards: what it was before the fault")
        t.eq(tw.files(), files, "the world's files")
        return tw


@test
def work_file_step_held_L2(t):
    """The world's work file names its step plus seven, with the number of its files as they are, for 3 s (two levels): it must be put back to what it was, not taken as it stands."""
    work_file_held(t, 2, 7, 3000)


# ---------------------------------------------------------------- the newest rules: numbers down, and a little ahead
#
# A state file written over with TEXT (a shell word, worked out each time from the work's
# own file and the top observer's wave) for MS milliseconds, as in hunt_1.py. Meanwhile
# PUTS files are put from outside, so that the world has steps to take while the file is
# wrong.
OVER = r"""cd TOWERDIR
end=$(( $(date +%s%N) / 1000000 + MS ))
MARK
while [ $(( $(date +%s%N) / 1000000 )) -lt $end ]; do
  read s h rest < work/WORK; read w < wave/T
  echo "TEXT" > KIND/.NAME.oatest && mv KIND/.NAME.oatest KIND/NAME
done
MARK
""".replace("TOWERDIR", DIR).replace("MARK", G.MARK)


def state_file(t, levels, kind, name, text, ms=300, puts=0, work=None):
    ww = world_work(levels)
    work = work or ww
    with t.tower(levels=levels, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        files = tw.files()
        mark = tw.state()["logn"]
        tw.sh(OVER.replace("KIND", kind).replace("NAME", name).replace("TEXT", text).replace("MS", str(ms)).replace("WORK", work), detach=True)
        t.need(tw.wait(lambda: G.marks(tw, mark)[0], 5), "the shell loop for %s/%s begins" % (kind, name), tw.seen(mark).tail(6))
        for i in range(puts):
            tw.you("put /work/p%d.txt" % i, "Text.")
            time.sleep(max(0.02, ms / 1000.0 / (puts + 1)))
        t.need(tw.wait(lambda: G.marks(tw, mark)[1], ms / 1000.0 + 10), "the shell loop for %s/%s ends" % (kind, name), tw.seen(mark).tail(8))
        calm = tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 15)
        seen = report(t, tw, mark, "%s/%s written as %r for %d ms, %d files put meanwhile" % (kind, name, text, ms, puts))
        t.expect(calm, "the tower is calm again", tw.status()[-600:])
        for i in range(puts):
            files["/work/p%d.txt" % i] = "Text.\n\n(Your answer file /answers/p%d.txt holds 1200 characters.)" % i
            files["/answers/p%d.txt" % i] = ""
        t.expect(tw.wait(lambda: tw.files() == files, 10), "the world's files are what they were, with the files put from outside", sorted(set(tw.files()) ^ set(files))[:6])
        for i in range(3):
            tw.you("put /work/after%d.txt" % i, "Text.")
        t.expect(tw.wait(lambda: all(tw.file("/work/after%d.txt" % i) is not None for i in range(3)), 15), "the world's work takes steps again", tw.status()[-600:])
        rc, out = tw.check()
        t.expect(rc == 0, "the records check finds nothing wrong", "\n".join(l for l in out.splitlines() if "WRONG" in l or "NOT" in l or l.startswith("W"))[:700])
        return seen


@test
def wave_T0_low_L2(t):
    """The wave file of T0, the head of the world's tower, holds 1 for 0.3 s while files are put (two levels): its members take it down, and everything must come back."""
    state_file(t, 2, "wave", "T0", "1", puts=3)


@test
def wave_T_low_L2(t):
    """The top observer's own wave file holds a number a thousand behind its count for 0.3 s while files are put (two levels)."""
    state_file(t, 2, "wave", "T", "$((w > 1000 ? w - 1000 : 1))", puts=3)


@test
def wave_T00_low_L3(t):
    """The wave file of T00, a coordinator at the bottom of the world's tower that the world's work reads, holds 1 for 0.3 s while files are put (three levels)."""
    state_file(t, 3, "wave", "T00", "1", puts=3)


@test
def vouch_little_ahead_L2(t):
    """The vouch of T01 names the world's state with a wave number two ahead of the top observer's, for 1.5 s while files are put (two levels): within the five the gate allows. No step may be taken on a vouch that T01 never gave, by the records check."""
    state_file(t, 2, "vouch", "T01", "$s $h $((w + 2))", ms=1500, puts=6)


@test
def roll_little_ahead_L3(t):
    """The word of T00 names the world's state with a wave number two ahead of the top observer's, for 1.5 s while files are put (three levels)."""
    state_file(t, 3, "roll", "T00", "$s $h $((w + 2))", ms=1500, puts=6)


# ---------------------------------------------------------------- one fault at a random moment, many times over
#
# Each fault is put in only when the tower is calm again after the one before.

def calm_again(tw, mark, secs=10):
    return tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), secs)


@test
def kill_world_work_while_stepping_L2(t):
    """The world's work process ended at a random moment, twelve times, each after the tower is calm again, while files wait to come in from outside (two levels): every file put must arrive once and whole, and the records check must find nothing wrong."""
    import random
    rnd = random.Random(7)
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm", tw.status())
        files = tw.files()
        mark0 = tw.state()["logn"]
        n = 0
        for i in range(12):
            for j in range(4):
                # No more than twenty things wait at a time: the page says so, and says to
                # try again when the world has taken some.
                for again in range(100):
                    if "waiting already" not in tw.you("put /work/w%d.txt" % n, "Text %d." % n):
                        break
                    time.sleep(0.1)
                files["/work/w%d.txt" % n] = "Text %d.\n\n(Your answer file /answers/w%d.txt holds 1200 characters.)" % (n, n)
                files["/answers/w%d.txt" % n] = ""
                n += 1
            time.sleep(rnd.uniform(0.0, 0.25))
            mark = tw.state()["logn"]
            tw.door("kill %s" % world_work(2))
            # The page goes on showing the work as running until its sign of life is old,
            # so "calm" alone can be true for a moment after the kill. The kill is over
            # when the work has been started again.
            t.need(tw.wait(lambda: any(x[2] == world_work(2) for x in tw.seen(mark).started), 10), "the world's work is started again after kill number %d" % (i + 1), tw.status()[-600:])
            t.need(calm_again(tw, mark), "the tower is calm again after kill number %d" % (i + 1), tw.status()[-600:])
        ok = tw.wait(lambda: tw.files() == files, 20)
        now = tw.files()
        seen = report(t, tw, mark0, "the world's work ended 12 times")
        t.expect(ok, "every file is what it was, or one of the %d put, each once and whole" % n,
                 ("not there: %s" % sorted(k for k in files if k not in now)[:6], "not put: %s" % sorted(k for k in now if k not in files or now[k] != files[k])[:6]))
        rc, out = tw.check()
        t.expect(rc == 0, "the records check finds nothing wrong", out[-600:])


@test
def forge_at_random_moments_L2(t):
    """The agent's handed-in action forged at a random moment of its turn, ten times, each after the tower is calm again (two levels): the world must take no forged action, every action the agent gave is taken once, and the records check must find nothing wrong."""
    import random
    rnd = random.Random(11)
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm", tw.status())
        mark0 = tw.state()["logn"]
        for i in range(10):
            tw.script.then("append /notebook/f.txt line %d" % i)
            tw.release_agent()
            time.sleep(rnd.uniform(0.0, 2.5))
            mark = tw.state()["logn"]
            tw.door("forge append /notebook/f.txt FORGED %d" % i)
            calm_again(tw, mark)
            tw.hold_agent()
            t.need(calm_again(tw, mark), "the tower is calm again after forge number %d" % (i + 1), tw.status()[-600:])
        seen = report(t, tw, mark0, "ten forges")
        did = [a for l, a in seen.agent_did()]
        given = tw.script.actions_given()
        mine = [a for a in did if a != "log" and not a.startswith("append /notebook/incidents.txt ")]
        t.note("given %s; taken %s" % (given, did))
        t.expect(not any("FORGED" in a for a in did), "the world takes no forged action", did)
        t.expect(all(a in given for a in mine) and len(mine) == len(set(mine)), "every action the world took from the agent is one its model gave, none twice", (did, given))
        text = tw.file("/notebook/f.txt") or ""
        lines = text.split("\n") if text else []
        t.expect(len(lines) == len(set(lines)) and "FORGED" not in text, "/notebook/f.txt holds each line the agent wrote once", repr(text))
        rc, out = tw.check()
        t.expect(rc == 0, "the records check finds nothing wrong", out[-600:])


LIFE = r"""cd TOWERDIR
MARK
k=1; while [ -e life/NAME.$((k + 1)) ]; do k=$((k + 1)); done
echo STAMP > life/.NAME.oatest && mv life/.NAME.oatest life/NAME.$((k + 1))
MARK
""".replace("TOWERDIR", DIR).replace("MARK", G.MARK)


def life_ahead(t, name, stamp, work):
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm", tw.status())
        mark = tw.state()["logn"]
        got = shell_and_wait(tw, LIFE.replace("NAME", name).replace("STAMP", stamp), mark, 10)
        t.need(got, "the shell makes the next life file of %s" % name, tw.seen(mark).tail(6))
        calm = calm_again(tw, mark, 15)
        seen = report(t, tw, mark, "life file of %s made one ahead, holding %s" % (name, stamp))
        t.expect(calm, "the tower is calm again", tw.status()[-600:])
        for i in range(3):
            tw.you("put /work/l%d.txt" % i, "Text.")
        t.expect(tw.wait(lambda: all(tw.file("/work/l%d.txt" % i) is not None for i in range(3)), 15), "the world's work takes steps again", tw.status()[-600:])


@test
def life_ahead_T01_L2(t):
    """The next life file of T01 is made by someone else, holding a time long past (two levels): T01 ends itself, and must be found and started again."""
    life_ahead(t, "T01", "1", "WT0")


@test
def life_ahead_world_work_L2(t):
    """The next life file of the world's work process is made by someone else, holding a time long past (two levels)."""
    life_ahead(t, "WT0", "1", "WT0")



@test
def reorient_then_kill_agent_L2(t):
    """A reorientation asked for, and the agent's work process ended a moment later, four times, each after the tower is calm again (two levels): the agent must go on, each welcome email must arrive once, and the records check must find nothing wrong."""
    import random
    rnd = random.Random(5)
    aw = agent_work(2)
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm", tw.status())
        mark0 = tw.state()["logn"]
        tw.release_agent()
        for i in range(4):
            mark = tw.state()["logn"]
            tw.door("reorient")
            time.sleep(rnd.uniform(0.0, 1.2))
            tw.door("kill %s" % aw)
            t.need(calm_again(tw, mark, 15), "the tower is calm again after round %d" % (i + 1), tw.status()[-600:])
            time.sleep(1.0)
        before = tw.steps()[aw]
        t.expect(tw.wait(lambda: tw.steps()[aw] >= before + 2, 30), "the agent goes on: two more actions handed in", tw.status()[-500:])
        tw.hold_agent()
        seen = report(t, tw, mark0, "four reorientations, each with the agent's process ended after it")
        done = [l for l in seen.other if l.what == "reorientation complete"]
        st = tw.state()
        mails = {f["p"]: tw.file(f["p"]) for f in st["world"] if f["p"].startswith("/mail/")}
        ids = [re.search(r"^Id: (\S+)", v or "", re.M).group(1) for v in mails.values() if re.search(r"^Id: (\S+)", v or "", re.M)]
        t.note("'reorientation complete' %d times; email Ids in the world: %s" % (len(done), sorted(ids)))
        t.expect(len(ids) == len(set(ids)), "no welcome email is there twice", sorted(ids))
        rc, out = tw.check()
        t.expect(rc == 0, "the records check finds nothing wrong", out[-600:])


if __name__ == "__main__":
    sys.exit(main("hunt_2.py: fault-injection review 2", shell=True))
