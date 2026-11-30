"""Targeted review 30, made by reading only, of the mending after the sixteenth full review.
The reviewer ran nothing. This test was written from what it suspected.

  long_halt_line_in_log_L2 one line added to the log: a halt of the world's work, with
                           three hundred thousand bytes after it. The agent's pass took the
                           line in whole, was then larger than a pass can be, and the tower
                           took its own pass away and halted everything, again and again

    python target_9.py --list
    python target_9.py -v

Standard library only. Needs Docker, the image oatest-tower, and oatest-tower-shell.
"""

import sys
import time

import gate as G
from harness import DIR, TESTS, main, test

del TESTS[:]  # gate.py's own tests are not run from this file


def flags_text(seen):
    return sorted({"%s for %s: %s %s" % (f[1], f[2], f[3], f[4][:60]) for f in seen.flags})


# A line added at the end of the log, as the world's work writes one when it halts, with
# three hundred thousand bytes where the reasons stand.
LONG = r"""cd TOWERDIR
MARK
t=$(tail -1 log | cut -d' ' -f1)
perl -e 'print "$ARGV[0] WT0 HALT: T01 is silent; ", "x" x 300000, "\n"' "$t" >> log
echo "added at $t"
MARK
""".replace("TOWERDIR", DIR).replace("MARK", G.MARK)


@test
def long_halt_line_in_log_L2(t):
    """One line added at the end of the tower's log, once: a halt of the world's work, with three hundred thousand bytes after it (two levels). The agent is told of halts from the log, and what it is told goes into its pass. The pass must stay a pass: the tower must not take its own pass away, nothing may be found in its folder, and the agent must go on taking its turns."""
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        mark = tw.state()["logn"]
        calls_before = len(tw.script.calls)
        rc, out = tw.sh(LONG, timeout=60)
        t.need("added at" in out, "the line is added to the log", out.strip()[-120:])
        time.sleep(1.5)
        tw.script.then("say one", "say two", "say three")
        tw.release_agent()
        took_turns = tw.wait(lambda: len([c for c in tw.script.calls[calls_before:] if c["kind"] == "action"]) >= 3, 30)
        time.sleep(2.0)
        seen = tw.seen(mark)
        folder = [f for f in seen.flags if f[3] == "folder changed"]
        taken = [l.raw[:160] for l in seen.lines if "pass." in l.what and "away from the tower's folder" in l.what]
        rc, sizes = tw.sh("ls -l %s/agent | grep 'pass\\.' | tr -s ' ' | cut -d' ' -f5 | sort -n | tail -1" % DIR)
        t.note("flags: %s; passes taken away: %s; the largest pass now, in bytes: %s" % (flags_text(seen)[:5], taken[:3], sizes.strip()))
        t.expect(not taken and not folder, "no pass of the agent's is taken away, and nothing is found in the tower's folder", (taken[:2], flags_text(seen)[:3]))
        t.expect(sizes.strip().isdigit() and int(sizes.strip()) < 262144, "every pass is smaller than a pass can be", sizes.strip())
        t.expect(took_turns, "the agent takes its three turns", tw.status()[-300:])
        # The planted line is itself a halt in the log that nothing ends, so the log's own
        # count of open halts is not asked here: the tower's state is.
        t.expect(tw.wait(tw.calm, 15), "the tower is calm", tw.status()[-300:])


if __name__ == "__main__":
    sys.exit(main("target_9.py: targeted review 30", shell=True))
