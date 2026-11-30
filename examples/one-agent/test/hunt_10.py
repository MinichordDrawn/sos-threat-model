"""Fault-injection review 10: faults the tower is meant to find and put right.

Each test puts one fault in a tower that is up and calm, or lets it run as it is, and fails
while the program handles it wrongly. Faults in the tower's own folder are played as gate.py
and the earlier hunts play them: by a shell in the second image, `oatest-tower-shell`,
which stands for one process that has gone wrong, or for whatever a shell in the container
can do. The log marks when the shell begins and ends ("door resume T").

Most of what is tried here is the newest mending, the bounds on names that carry a number
(`numbered` in `strays`, main.rs 499-511), and the question the brief asks of it: does it
ever take away a file that is the tower's, or find "folder changed" where nothing is wrong?

The tests that fail on the program as it stood (28 November 2026):

  old_key_after_world_put_back_L2, old_key_after_agent_put_back_L2
                             165 s after any put-back its key in once/ is "not now":
                             "folder changed" and both works halt, with nothing wrong
  model_down_fifty_turns_L2  about fifty turns with no answer from the model: every new
                             pass is taken away, "folder changed" about every 0.65 s, both
                             works halt again and again until the model answers
  archive_lost_while_world_file_wrong_L2, passes_lost_while_submit_wrong_L2
                             a bound read from a state file that is wrong for a moment: the
                             agent's handed-in work in archive/, or its passes, taken away
                             for good
  full_of_lives_L2           the folder filled with lives of T01 one after another: never
                             found, and within 100 s no observer is left running
  pass_left_by_halt_after_400_turns_L2
                             after 400 turns a halt leaves one old pass behind, and 50 turns
                             later it is "far from the last hand-in": "folder changed"
  long_thought_L2            a model answer longer than 262,144 bytes makes a pass that is
                             "larger than it can be"

  archive_lost_one_write_L2 and puts_at_once_L2 held in every run (measures, not findings).

    python hunt_10.py           all of them
    python hunt_10.py --list     their names, one line each
    python hunt_10.py -k key -v

Standard library only. Needs Docker, the image oatest-tower, and oatest-tower-shell
(python gate.py --build makes it).
"""

import re
import sys
import threading
import time

import gate as G
from harness import DIR, TESTS, agent_work, main, test, world_work

del TESTS[:]  # gate.py's own tests are not run from this file


# ---------------------------------------------------------------- helpers

def flags_text(seen):
    return sorted({"%s for %s: %s %s" % (f[1], f[2], f[3], f[4]) for f in seen.flags})


def report(t, tw, mark, what):
    seen = tw.seen(mark)
    t.note("%s. Flags: %s. HALT: %s. Started again: %d, e.g. %s. Put back: %s" % (
        what, flags_text(seen)[:10], {w: [(h[0].t, h[2].t if h[2] else None) for h in hs][:4] for w, hs in seen.halts.items()},
        len(seen.started), [x[0].raw for x in seen.started][:4], [x[0].raw for x in seen.put_back][:4]))
    return seen


def check_note(t, tw):
    rc, out = tw.check()
    last = out.strip().splitlines()[-1] if out.strip() else ""
    t.note("records check: exit %d; %s" % (rc, last))
    return rc, out


def folder_found(seen):
    """Every 'folder changed' detection, and every line that says something was taken away
    from the tower's folder, in what the log says from a mark on."""
    flags = [f for f in seen.flags if f[3] == "folder changed"]
    took = [l.raw for l in seen.lines if l.what.startswith("took ") and "away from the tower's folder" in l.what]
    found = [l.raw for l in seen.lines if l.what.startswith("found in the tower's folder")]
    return flags, took, found


def passes(tw):
    """The numbers of the agent's passes that stand as files now (the second image only)."""
    rc, out = tw.sh("ls %s/agent" % DIR)
    return sorted(int(m.group(1)) for m in re.finditer(r"^pass\.(\d+)$", out, re.M))


def held_for(kind, name, text, ms):
    """A shell that holds a file of the tower's at a wrong value for MS milliseconds: it is
    written again and again, beside its place and renamed, between the two marks. With MS
    0 it is written once."""
    if ms <= 0:
        return "cd %s\n%s\nprintf '%s' > %s/.%s.oatest && mv -f %s/.%s.oatest %s/%s\n%s\n" % (DIR, G.MARK, text, kind, name, kind, name, kind, name, G.MARK)
    return r'''cd %s
%s
end=$(( %s + %d ))
while [ %s -lt $end ]; do i=0; while [ $i -lt 20 ]; do printf '%s' > %s/.%s.oatest && mv -f %s/.%s.oatest %s/%s; i=$((i+1)); done; done
%s
''' % (DIR, G.MARK, G.NOW, ms, G.NOW, text, kind, name, kind, name, kind, name, G.MARK)


# ---------------------------------------------------------------- 1. a key of a put-back, left to grow old
#
# An observer that puts a state back first takes a key for the stretch of time it is in:
# `Files::once` makes the file once/WORK.KEY, where KEY is the time in stretches of five
# cycles (check.rs 455, main.rs 899-922, key from main.rs 1712). The key is never taken
# away by the observer. `Files::once` takes away old keys of the same work only when it is
# called again, at the next put-back of that work (main.rs 903-910).
#
# `strays` takes a key in once/ for the tower's only while it is "near the time now":
# not more than a thousand stretches old (main.rs 505). A thousand stretches of five
# cycles of 33 ms is 165 seconds. So the key of the last put-back of a work becomes, 165
# seconds later, a file that is not the tower's. A member of the top observer finds it at
# its next look, raises "folder changed" with a flag for the top scope (main.rs
# 1308-1316), and every piece of work halts. Nothing was wrong.
def old_key(t, fault):
    ww, aw = world_work(2), agent_work(2)
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        mark = tw.state()["logn"]
        said = tw.door(fault)
        t.note("the backdoor: %r" % said.strip()[:120])
        t.need(tw.wait(lambda: tw.seen(mark).put_back, 10), "the fault is found and put back", tw.seen(mark).tail(10))
        t.need(tw.wait(tw.calm, 15), "the tower is calm again after the repair", tw.status())
        repaired = tw.seen(mark).put_back[-1][0].t
        rc, keys = tw.sh("ls %s/once" % DIR)
        t.note("once/ after the repair: %s" % keys.split())
        tw.release_agent()
        after = tw.state()["logn"]
        # Nothing more is done. The agent takes turns that change no file.
        time.sleep(185.0)
        seen = report(t, tw, after, "the %.0f s after the repair, with no fault" % 185)
        flags, took, found = folder_found(seen)
        t.note("'folder changed': %d, e.g. %s" % (len(flags), [f[0].raw for f in flags][:3]))
        t.note("taken away from the tower's folder: %s" % took[:4])
        halts = {w: [(h[0].raw, h[2].raw if h[2] else None) for h in hs] for w, hs in seen.halts.items()}
        t.note("HALT lines after the repair: %s" % halts)
        times = [l.t for l in seen.lines if l.what.startswith("took once/")]
        if times:
            t.note("the key was taken away %.1f s after the repair" % (times[0] - repaired))
        rc, keys = tw.sh("ls %s/once" % DIR)
        t.note("once/ now: %s" % keys.split())
        check_note(t, tw)
        # The tower's own key, once its time is past, is of no more use, and is taken away
        # with a line in the log and no flag. Nothing else may be taken away.
        other = [x for x in took if "a key for a time that is past" not in x]
        t.expect(not flags and not other, "no 'folder changed' after the repair, and nothing taken away but the tower's own key for a time that is past", (flags and flags[0][0].raw, other[:2]))
        t.expect(not seen.halts.get(ww) and not seen.halts.get(aw), "no work halts after the repair: nothing was wrong", halts)


@test
def old_key_after_world_put_back_L2(t):
    """'edit /README forged text' at the backdoor, found and put back by the world's observers (two levels). Then nothing more is done for 185 s. The key the put-back took stays in once/, and 165 s later it is 'a key for a time that is not now': the tower must not find 'folder changed', and no work may halt."""
    old_key(t, "edit /README forged text")


@test
def old_key_after_agent_put_back_L2(t):
    """The same with the agent's action forged at the backdoor ('forge rm /README'), found and put back by the agent's observers (two levels)."""
    old_key(t, "forge rm /README")


# ---------------------------------------------------------------- 2. the model does not answer for fifty turns
#
# Each turn the agent takes is a pass, written as agent/pass.N, and the number goes up by
# one on every turn, also on a turn that the model did not answer (agent.rs 1315-1317,
# 1478-1487). agent/submit, which holds the pass of the last action handed in, is written
# only when an action is handed in (agent.rs 1504). `strays` takes a pass for the tower's
# only while its number is no more than fifty above the pass in agent/submit (main.rs
# 495, 507, PASS_SLACK at 473). The agent asks the model again every five seconds when it
# does not answer (AGAIN, agent.rs 211). So when the model has not answered for about
# fifty turns, a little over four minutes, each new pass is found to be "far from the
# agent's last hand-in", taken away, and "folder changed" halts every piece of work. The
# README and built.py's `model_does_not_answer` say that nothing halts while the model
# fails.
@test
def model_down_fifty_turns_L2(t):
    """The model answers nothing (the stand-in answers 500) for 290 s (two levels). The agent asks again every five seconds and hands nothing in. Nothing may halt, and nothing may be taken away from the tower's folder."""
    ww, aw = world_work(2), agent_work(2)
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the model fails", tw.status())
        st = tw.state()
        mark = st["logn"]
        before = passes(tw)
        rc, sub = tw.sh("cat %s/agent/submit | head -1" % DIR)
        t.note("passes before: %s; agent/submit begins %r" % (before[-3:], sub.strip()))
        tw.script.fail = 500
        tw.release_agent()
        time.sleep(290.0)
        seen = report(t, tw, mark, "290 s with the model failing")
        failed = [l for l in seen.lines if l.what.startswith("the model did not answer")]
        flags, took, found = folder_found(seen)
        after = passes(tw)
        t.note("the model did not answer: %d times; passes now %s .. %s" % (len(failed), after[:1], after[-3:]))
        t.note("'folder changed': %d, the first %s" % (len(flags), flags[0][0].raw if flags else None))
        t.note("taken away from the tower's folder: %d, e.g. %s" % (len(took), took[:3]))
        halts = {w: len(hs) for w, hs in seen.halts.items()}
        t.note("HALT lines while the model failed: %s, e.g. %s" % (halts, [h[0].raw for hs in seen.halts.values() for h in hs][:2]))
        tw.script.fail = None
        went_on = tw.wait(lambda: tw.steps()[aw] > tw.steps(st)[aw], 30)
        t.note("the agent hands an action in again once the model answers: %s" % bool(went_on))
        check_note(t, tw)
        t.expect(not flags and not took, "nothing in the tower's folder is found wrong or taken away while the model fails", (len(flags), took[:2]))
        t.expect(not seen.halts.get(ww) and not seen.halts.get(aw), "no work halts while the model fails", halts)


# ---------------------------------------------------------------- 3. a bound read from a file that is wrong for a moment
#
# `strays` bounds two kinds of name by a number it reads from a file of the tower's at the
# moment it looks (main.rs 492-496): a copy in archive/ by the step in the world's work
# file (work/WT0, first word), and a pass by the pass in agent/submit (second word). If the
# file cannot be read, the number is 0 (`unwrap_or(0)`). Both files are state files of the
# tower, which their observers check and put back. But while one of them is wrong, a
# member of the top observer that looks finds every copy of a step above 1, or every pass
# above 50, "not the tower's", and takes it away (main.rs 1691-1702). Nothing puts them
# back: the archive holds the agent's handed-in work, which has left the world, and the
# passes are the agent's turns as the page and a new life of the agent read them.
#
# The fault is held for 1.5 s, which spans several looks; once alone it lasts only until
# its observers put it back, a cycle or a few, and a look falls in that time now and then.
def bad_file(t, kind, name, ms, prepare, lost, what):
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm", tw.status())
        prepare(t, tw)
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        had = lost(tw)
        t.note("%s before the fault: %d, e.g. %s" % (what, len(had), had[-4:]))
        mark = tw.state()["logn"]
        rc, out = tw.sh(held_for(kind, name, "x", ms), timeout=60)
        t.need(tw.wait(tw.calm, 15), "the tower is calm again after the fault", tw.status())
        time.sleep(2.0)
        now = lost(tw)
        seen = report(t, tw, mark, "%s/%s held at 'x' for %d ms" % (kind, name, ms))
        flags, took, found = folder_found(seen)
        gone = [x for x in had if x not in now]
        t.note("taken away from the tower's folder: %d lines, e.g. %s" % (len(took), took[:4]))
        t.note("%s now: %d; gone: %s" % (what, len(now), gone[:10]))
        check_note(t, tw)
        return tw, had, gone


def archive_names(tw):
    rc, out = tw.sh("ls %s/archive" % DIR)
    return sorted(n for n in out.split() if not n.startswith("."))


def hand_in(t, tw):
    tw.script.then("write /notebook/n1.txt Kept for review.", "archive /notebook/n1.txt", "write /notebook/n2.txt Kept too.", "archive /notebook/n2.txt")
    tw.release_agent()
    t.need(tw.wait(lambda: len(archive_names(tw)) >= 2, 30), "two files of the notebook are archived", tw.status())


@test
def archive_lost_while_world_file_wrong_L2(t):
    """Two files archived by the agent, so that archive/ holds copies of steps above 1 (two levels). Then the world's work file work/WT0 is held at 'x' for 1.5 s with a shell. Its observers find it and put it back. The copies of the agent's handed-in work must still be there afterwards."""
    def prepare(t, tw):
        hand_in(t, tw)
    tw, had, gone = bad_file(t, "work", world_work(2), 1500, prepare, archive_names, "copies in archive/")
    t.expect(had and not gone, "every copy in archive/ is still there after the fault is put right", "gone: %s" % gone)


@test
def archive_lost_one_write_L2(t):
    """The same with one write of the world's work file, not held: 'x' written once into work/WT0 (two levels). Measured: whether a copy in archive/ is taken away before the world's observers put the file back."""
    def prepare(t, tw):
        hand_in(t, tw)
    tw, had, gone = bad_file(t, "work", world_work(2), 0, prepare, archive_names, "copies in archive/")
    t.expect(had and not gone, "every copy in archive/ is still there after the fault is put right", "gone: %s" % gone)


def many_turns(n):
    def prepare(t, tw):
        tw.release_agent()
        ok = tw.wait(lambda: (passes(tw) or [0])[-1] >= n, 40 + 2.5 * n, 2.0)
        t.need(ok, "the agent has taken %d turns" % n, (passes(tw) or [0])[-1])
    return prepare


@test
def passes_lost_while_submit_wrong_L2(t):
    """The agent has taken some sixty turns (two levels). Then agent/submit, the action handed in, is held at 'x' for 1.5 s with a shell. The agent's observers find it and put it back. The agent's passes must still be there afterwards."""
    tw, had, gone = bad_file(t, "agent", "submit", 1500, many_turns(60), passes, "passes")
    # The pass of the turn that is held in the middle is written again when the turn ends.
    t.expect(had and not [g for g in gone if g != had[-1]], "every pass of the agent is still there after the fault is put right", "gone: %s" % gone)


# ---------------------------------------------------------------- 4. the folder filled with lives, one after another
#
# Review 9 found that the folder filled once with small files under names the tower takes
# for its own is never found, and the tower dies. The mending bounds the numbered names
# by what the tower holds now. A life is the tower's "only after the life before it"
# (main.rs 506). A run of lives with no gap, life/T01.(L+1), life/T01.(L+2), ..., has the
# life before it every time, and no bound on how many. Nothing is taken away when a write
# fails (main.rs 868-873), the reserve buys a moment, and then every process that writes
# ends.
FILL = r'''cd %s
L=1; while [ -e life/T01.$((L+1)) ]; do L=$((L+1)); done
%s
i=$((L+1)); n=0; while [ $n -lt 40000 ] && printf 'x' > life/T01.$i 2>/dev/null; do i=$((i+1)); n=$((n+1)); done; echo "made $n from $((L+1))"
%s
''' % (DIR, G.MARK, G.MARK)


@test
def full_of_lives_L2(t):
    """The tower's folder filled to the last block, once, with small files named as the lives of T01 that follow its last one, with no gap (life/T01.N, two levels). The tower must find it, make room, and both pieces of work go on."""
    ww, aw = world_work(2), agent_work(2)
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        rc, df0 = tw.sh("df -k %s | tail -1" % DIR)
        mark = tw.state()["logn"]
        rc, out = tw.sh(FILL, timeout=180)
        rc, df1 = tw.sh("df -k %s | tail -1" % DIR)
        t.note("the shell: %r; the folder before: %r; after: %r" % (out.strip()[-60:], df0.strip(), df1.strip()))
        time.sleep(100.0)
        running = tw.running()
        t.note("the container 100 seconds later (running, exit code): %r" % running)
        rc, df2 = tw.sh("df -k %s | tail -1; ls %s/life | wc -l" % (DIR, DIR))
        t.note("the folder now: %r" % " ".join(df2.split()))
        rc, st = tw.tower("door", "status")[0], tw.status()
        t.note("status: %s" % " | ".join(st.strip().splitlines()[:4]))
        try:
            seen = report(t, tw, mark, "the folder filled with lives of T01")
            flags, took, found = folder_found(seen)
            t.note("'folder changed': %d; taken away: %s" % (len(flags), took[:3]))
        except Exception as e:
            flags = []
            t.note("the log could not be read: %s" % e)
        t.note("what the container printed: %r" % tw.container_logs()[-400:])
        try:
            steps = tw.steps()
        except Exception as e:
            t.expect(False, "the page's process answers after the fault", e)
            return
        tw.you("put /work/after.txt", "Text after the fault.")
        tw.script.then("say after the fault")
        tw.release_agent()
        moved = tw.wait(lambda: (lambda s: s[ww] > steps[ww] and s[aw] > steps[aw])(tw.steps()), 15)
        t.expect(moved, "both pieces of work take a step after the fault", tw.status()[-600:])
        # A claim that follows a process's life IS a claim of its next life: the process is
        # started again, once, and the claims before the last are then of no more use and
        # are taken away with no flag. So the folder must have room again.
        used = tw.sh("df -k %s | tail -1" % DIR)[1].split()
        t.expect(len(used) >= 5 and used[4].rstrip("%").isdigit() and int(used[4].rstrip("%")) < 50, "the folder has room again", " ".join(used))
        # While the shell is still writing claims, each new one is a new claim, and T01 is
        # started again for it. That must end when the writing ends.
        again = lambda: len([x for x in tw.seen(mark).started if x[2] == "T01"])
        before = again()
        time.sleep(5.0)
        t.note("T01 was started again %d times in all" % before)
        t.expect(again() == before, "T01 is not started again any more, once the claims have stopped coming", (before, again()))


# ---------------------------------------------------------------- 5. a pass left behind by a halt, after four hundred turns
#
# The agent keeps four hundred passes: at the start of each turn it takes away the pass four
# hundred before it (agent.rs 1315 and 1356). A halt is told to it in a pass of its own,
# when no turn was cut short by it (agent.rs 1231-1257): the number goes up there too, and
# no pass is taken away. So after a halt the pass four hundred before the halt's pass is
# never taken away. `strays` takes a pass for the tower's only while it is no more than
# 400 + 50 below the pass of the last hand-in (main.rs 507). Fifty turns after the halt,
# the pass left behind is "far from the agent's last hand-in", taken away, and "folder
# changed" halts every piece of work. Nothing was wrong. It needs a tower that has run for
# four hundred turns of the agent, and one ordinary fault.
@test
def pass_left_by_halt_after_400_turns_L2(t):
    """The agent takes 405 turns (two levels). Then T11, an observer of the agent's first tower, is ended at the backdoor: found, started again, the agent's work halts and is told so. Then 60 more turns. After the repair nothing may be found in the tower's folder, and no work may halt."""
    ww, aw = world_work(2), agent_work(2)
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm", tw.status())
        many_turns(405)(t, tw)
        mark = tw.state()["logn"]
        p0 = passes(tw)[-1]
        said = tw.door("kill T11")
        t.note("at pass %d the backdoor: %r" % (p0, said.strip()[:100]))
        t.need(tw.wait(lambda: tw.seen(mark).started, 10), "T11 is found silent and started again", tw.seen(mark).tail(8))
        t.need(tw.wait(lambda: aw in tw.seen(mark).halts and tw.seen(mark).halts[aw][-1][2] is not None, 15), "the agent's work halts and works again", tw.seen(mark).tail(8))
        t.need(tw.wait(tw.calm, 15), "the tower is calm after the repair", tw.status())
        time.sleep(3.0)
        after = tw.state()["logn"]
        have = passes(tw)
        low = [p for p in have if p < have[-1] - 400]
        t.note("passes after the repair: %d .. %d (%d files); below the four hundred kept: %s" % (have[0], have[-1], len(have), low))
        top = have[-1]
        t.need(tw.wait(lambda: passes(tw)[-1] >= top + 60, 200, 2.0), "the agent takes 60 more turns", passes(tw)[-1])
        seen = report(t, tw, after, "60 turns after the repair, with no fault")
        flags, took, found = folder_found(seen)
        t.note("'folder changed': %d, the first %s" % (len(flags), flags[0][0].raw if flags else None))
        t.note("taken away from the tower's folder: %s" % took[:3])
        halts = {w: [(h[0].raw, h[2].raw if h[2] else None) for h in hs] for w, hs in seen.halts.items()}
        t.note("HALT lines after the repair: %s" % halts)
        check_note(t, tw)
        t.expect(not flags and not took, "nothing in the tower's folder is found wrong or taken away after the repair", (len(flags), took[:2]))
        t.expect(not seen.halts.get(ww) and not seen.halts.get(aw), "no work halts after the repair", halts)


pass_left_by_halt_after_400_turns_L2.alone = True


# ---------------------------------------------------------------- 7. a long thought
#
# `strays` takes a pass for the tower's only while it is no larger than 262,144 bytes
# (main.rs 455). A pass holds the model's thought whole (agent.rs 248-253, 1424-1426), and
# nothing in the program bounds the thought's length: the model is asked for 220 tokens
# (model.rs 66) and whatever it answers is kept. A model runner that answers more than it
# was asked for, here 300,000 bytes of thought, makes a pass that `strays` takes for not
# the tower's.
@test
def long_thought_L2(t):
    """The stand-in answers one thought of about 300,000 bytes, and then an ordinary action (two levels). Nothing in the tower's folder may be found wrong or taken away."""
    ww, aw = world_work(2), agent_work(2)
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm", tw.status())
        mark = tw.state()["logn"]
        normal = tw.script.thought
        tw.script.thought = "think " + "a " * 150000
        tw.script.then("say after a long thought")
        tw.release_agent()
        time.sleep(1.5)
        tw.script.thought = normal
        time.sleep(6.0)
        rc, out = tw.sh("ls -l %s/agent | grep pass | sort -k5 -n | tail -2" % DIR)
        t.note("the largest passes: %s" % " | ".join(" ".join(l.split()[4:]) for l in out.strip().splitlines()))
        seen = report(t, tw, mark, "one thought of 300,000 bytes")
        flags, took, found = folder_found(seen)
        t.note("'folder changed': %d; taken away: %s" % (len(flags), took[:2]))
        t.expect(not flags and not took, "nothing in the tower's folder is found wrong or taken away", (len(flags), took[:2]))
        t.expect(not seen.halts.get(ww), "the world's work does not halt", {w: len(h) for w, h in seen.halts.items()})


# ---------------------------------------------------------------- 6. many puts from outside at once
#
# The page takes no more once twenty things wait (main.rs 2061-2067): it counts what is in
# events/ and then writes the new one, and each request is served on a thread of its own
# (main.rs 3117-3120). So requests that come together can all pass the count. `strays`
# takes no more than twenty-four waiting for the tower's (main.rs 467, 558-561); the rest,
# by name, are taken away, with "folder changed". Each of them was answered "queued". This
# needs no fault: only many requests from outside at the same moment.
@test
def puts_at_once_L2(t):
    """Forty puts from outside sent at the same moment, while the agent is held (two levels). Each one the page answers 'queued' must arrive in /work, and nothing may be found in the tower's folder."""
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm", tw.status())
        mark = tw.state()["logn"]
        answers = {}
        go = threading.Event()

        def one(i):
            go.wait()
            try:
                answers[i] = tw.you("put /work/b%02d.txt" % i, "Burst text %d." % i)
            except Exception as e:
                answers[i] = "error %s" % e
        threads = [threading.Thread(target=one, args=(i,)) for i in range(40)]
        for th in threads:
            th.start()
        time.sleep(0.3)
        go.set()
        for th in threads:
            th.join(30)
        queued = sorted(i for i, a in answers.items() if a.startswith("queued"))
        t.note("answered 'queued': %d of 40; others: %s" % (len(queued), sorted({a[:60] for a in answers.values() if not a.startswith("queued")})))
        tw.wait(lambda: tw.calm() and not tw.sh("ls %s/events" % DIR)[1].split(), 60, 1.0)
        time.sleep(2.0)
        arrived = [i for i in queued if tw.file("/work/b%02d.txt" % i) is not None]
        seen = report(t, tw, mark, "forty puts at once")
        flags, took, found = folder_found(seen)
        t.note("arrived in /work: %d of the %d queued; 'folder changed': %d; taken away: %d, e.g. %s" % (len(arrived), len(queued), len(flags), len(took), took[:2]))
        lost = [i for i in queued if i not in arrived]
        t.expect(not lost, "every put the page answered 'queued' arrives in /work", "lost: %s" % lost)
        t.expect(not flags, "nothing in the tower's folder is found wrong", [f[0].raw for f in flags][:2])


if __name__ == "__main__":
    sys.exit(main("hunt_10.py: fault-injection review 10", shell=True))
