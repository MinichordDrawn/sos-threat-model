"""Fault-injection review 15: faults the tower is meant to find and put right.

Each test puts one fault in a tower that is up and calm, and fails while the program
handles it wrongly. Faults in the tower's own folder are played as gate.py and the earlier
hunts play them: by a shell in the second image, `oatest-tower-shell`, which stands for
whatever a shell in the container can do. The log marks when the shell begins and ends
("door resume T").

    python hunt_15.py           all of them
    python hunt_15.py --list     their names, one line each
    python hunt_15.py -k wiring_flood -v

Standard library only. Needs Docker, the image oatest-tower, and oatest-tower-shell.
"""

import re
import sys
import time

import gate as G
import hunt_14 as H14
from harness import DIR, TESTS, agent_work, main, test, world_work

del TESTS[:]  # the tests of gate.py and hunt_14.py are not run from this file


# ---------------------------------------------------------------- helpers

def once(script):
    """A shell line, done once, between the two marks."""
    return "cd %s\n%s\n%s\n%s\n" % (DIR, G.MARK, script, G.MARK)


def flags_text(seen):
    return sorted({"%s for %s: %s %s" % (f[1], f[2], f[3], f[4]) for f in seen.flags})


def started_text(seen):
    return ["%s started %s (%s)" % (x[1], x[2], x[4]) for x in seen.started]


def beat(tw, name):
    """The counter in a process's sign of life, read from inside."""
    rc, out = tw.sh("cat %s/beat/%s" % (DIR, name))
    parts = out.split()
    try:
        return int(parts[1])
    except (IndexError, ValueError):
        return None


def halts_text(seen):
    return {w: [(h[0].t, h[2].t if h[2] else None) for h in hs] for w, hs in seen.halts.items()}


# ---------------------------------------------------------------- 1. a wiring file of many names
#
# Every observer reads whom it watches from its own wiring file, every cycle (main.rs
# 1859-1867): every line that is a name of the tower, other than its own, is one it
# watches. Nothing bounds how often one name may stand there. For each line the observer
# then looks at that process (`watch.look`, 1945: its sign of life, its life, the kernel's
# list for its process, its wiring file). A wiring file is read up to MOST_READ, 8,000,000
# bytes (407, 1070-1076): about 2.7 million lines of "T0".
#
# An observer other than the top one that is held up so is found silent and started again
# by its watchers. The top observer is never started again (`restart`, 1675), and it
# reads its wiring once at the start of its cycle: the members that put the file back
# (2319-2321) do not shorten the cycle it has begun. Here the top observer's wiring file is
# written with 2.7 million lines of one of its members' names, again and again for 0.3 s,
# so that the top observer reads it once.

FLOOD = r'''yes NAME | head -c BYTES > /run/oatest/w
end=$(( $(date +%s%N) / 1000000 + MS ))
while [ $(( $(date +%s%N) / 1000000 )) -lt $end ]; do
  cp /run/oatest/w wiring/.WHO.oatest && mv wiring/.WHO.oatest wiring/WHO
done
rm -f /run/oatest/w
echo planted'''


def wiring_flood(t, levels, who, name, nbytes=7_999_998, ms=300, within=10.0):
    ww, aw = world_work(levels), agent_work(levels)
    with t.tower(levels=levels, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 15), "the tower is calm before the fault", tw.status()[-400:])
        steps = tw.steps()
        mark = tw.state()["logn"]
        b0 = beat(tw, who)
        began = time.time()
        rc, out = tw.sh(once(FLOOD.replace("NAME", name).replace("BYTES", str(nbytes)).replace("MS", str(ms)).replace("WHO", who)), timeout=120)
        shell_s = time.time() - began
        t.note("the shell (%.1f s): %r" % (shell_s, out.strip()[-60:]))
        # How long the observer gives no sign of life, read every half second.
        stuck_from, stuck_until, last = None, None, beat(tw, who)
        end = time.time() + 240
        while time.time() < end:
            b = beat(tw, who)
            if b is not None and last is not None and b == last and stuck_from is None:
                stuck_from = time.time()
            if stuck_from is not None and b is not None and last is not None and b > last:
                stuck_until = time.time()
                break
            if stuck_from is None and time.time() - began > 5:
                break
            last = b
            time.sleep(0.5)
        stuck = (stuck_until - stuck_from) if (stuck_from and stuck_until) else (time.time() - stuck_from if stuck_from else 0.0)
        t.note("%s's counter: %s before; it stood still for about %.1f s%s" % (who, b0, stuck, "" if stuck_until or not stuck_from else " (and still did when the test stopped looking)"))
        calm = tw.wait(tw.calm, 30)
        seen = tw.seen(mark)
        t.note("flags: %s" % flags_text(seen)[:12])
        t.note("halts: %s" % halts_text(seen))
        t.note("started again: %s" % started_text(seen)[:10])
        t.note("the log from the fault on:\n%s" % "\n".join("      " + l.raw[:200] for l in seen.lines[:30]))
        rc, wiring = tw.sh("wc -c < %s/wiring/%s" % (DIR, who))
        t.note("the wiring file of %s now has %s bytes" % (who, wiring.strip()))
        # One fault in one file: what holds for every other one-process fault must hold
        # here. Work that halts is working again within a few seconds.
        longest = 0.0
        for w, hs in seen.halts.items():
            for h in hs:
                if h[2] is not None:
                    longest = max(longest, h[2].t - h[0].t)
                else:
                    longest = float("inf")
        t.expect(stuck < within, "%s gives a sign of life again within %.0f s of one wrong wiring file" % (who, within), "it stood still for %.1f s" % stuck)
        t.expect(longest < within, "every halt is over within %.0f s" % within, "the longest halt lasted %.1f s: %s" % (longest, halts_text(seen)))
        t.expect(calm, "the tower is calm again", tw.status()[-600:])
        tw.script.then("say after the fault")
        tw.release_agent()
        moved = tw.wait(lambda: (lambda s: s[ww] >= steps[ww] and s[aw] > steps[aw])(tw.steps()), 60)
        t.expect(moved, "the agent's work goes on afterwards", tw.status()[-600:])
        rc, out = tw.check()
        t.expect(rc == 0, "`tower door check` finds nothing wrong", out.strip()[-400:])


@test
def wiring_flood_top_L2(t):
    """The top observer's wiring file written, for 0.3 s, with 2.7 million lines that each name T0 (two levels). Its members find the wiring changed and put it back; the top observer must give a sign of life again, and the work go on, within seconds."""
    wiring_flood(t, 2, "T", "T0")


@test
def wiring_flood_member_L2(t):
    """The control: the same done to the wiring file of T0, the head of the world's tower (two levels). T0 can be started again by its watchers."""
    wiring_flood(t, 2, "T0", "T00")


if __name__ == "__main__":
    sys.exit(main("hunt_15.py: fault-injection review 15", shell=True))
