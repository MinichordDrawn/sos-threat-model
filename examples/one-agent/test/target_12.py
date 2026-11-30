"""What the final model check found by reading: a mark taken away with a halt for nothing.

The world's work writes a mark into its work file before it begins a step. If its process
is ended after the mark and before any of the step's files, its next life finds the mark
with the files as they were, and takes the mark away. It then wrote a line of its own
into the work file where the state's own line had stood, "a step that was begun and not
taken". The observers hold that line with the state: every one of them found the state
changed, raised a flag and put the same state back. A halt, with nothing wrong.

  mark_taken_away_leaves_the_state_as_it_was_L2
                           the mark of a step begun and not taken, with the files as
                           before: the next life takes it away, and no observer finds
                           the world changed

The mark is written with a shell, in the same moment the work's process is ended, since
a process cannot be ended at that exact place from outside. It stands for something the
tower does to itself.

    python target_12.py --list
    python target_12.py -v

Standard library only. Needs Docker, the image oatest-tower, and oatest-tower-shell.
"""

import sys
import time

import gate as G
from harness import DIR, TESTS, main, test, world_work

del TESTS[:]  # gate.py's own tests are not run from this file


def flags_text(seen):
    return sorted({"%s for %s: %s" % (f[1], f[2], f[3]) for f in seen.flags})


# The work file as the world's work leaves it when it has marked a step and done no more:
# the state it steps from with the mark, the count, the state and count the step leads to,
# the step, what it takes from outside, and the line the state had before. Then the
# work's process is ended, in the same command.
PLANT = r"""cd TOWERDIR/work
s=$(sed -n 1p WNAME)
what=$(sed -n 2p WNAME)
applied=$(sed -n 3p WNAME)
printf '%s stepping\n- in the middle of a step\n%s\n%s %s\noutside put /work/never.txt never\n\n%s' "$s" "${applied:-0}" "12345" "${applied:-0}" "$what" > .WNAME.99999
mv .WNAME.99999 WNAME && kill -9 PID
echo planted "$s" / "$what"
"""


@test
def mark_taken_away_leaves_the_state_as_it_was_L2(t):
    """The world's work file holds the mark of a step that was begun, the files are as they were before it, and the work's process is ended (two levels). Its next life takes the mark away. The work file must then be what it was before the mark, the line of the state with it, so that no observer finds the world changed: no flag for the world's tower and no halt but for the work's own restart."""
    with t.tower(levels=2, shell=True) as tw:
        w = world_work(2)
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        rc, before = tw.sh("cat %s/work/%s" % (DIR, w))
        pid = tw.pid_of(w)
        t.need(pid, "the world's work process has a process id", pid)
        mark = tw.state()["logn"]
        rc, out = tw.sh(PLANT.replace("TOWERDIR", DIR).replace("WNAME", w).replace("PID", str(pid)))
        t.need("planted" in out, "the mark is written and the work's process ended", out.strip()[-200:])
        took = tw.wait(lambda: any("took the mark away" in l.what for l in tw.seen(mark).lines), 20)
        time.sleep(3.0)
        seen = tw.seen(mark)
        rc, after = tw.sh("cat %s/work/%s" % (DIR, w))
        lines = [l.raw[:200] for l in seen.lines][:14]
        t.note("the work file before: %r; after: %r" % (before.strip()[:160], after.strip()[:160]))
        t.note("flags: %s; the log: %s" % (flags_text(seen)[:6], " // ".join(lines)))
        t.expect(took, "the next life takes the mark away", lines[:6])
        changed = [f for f in flags_text(seen) if "silent" not in f]
        t.expect(not changed, "no observer finds anything changed", changed[:4])
        t.expect(not any("put" in l.what and "back" in l.what for l in seen.lines), "no state is put back", lines)
        t.eq(after.strip().splitlines()[:2], before.strip().splitlines()[:2], "the work file's first two lines, after and before")
        t.expect(tw.wait(tw.calm, 20), "the tower is calm", tw.status()[-300:])


if __name__ == "__main__":
    sys.exit(main("target_12.py: a mark taken away", shell=True))
