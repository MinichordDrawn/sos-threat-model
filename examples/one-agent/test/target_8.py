"""Targeted review 22, made by reading only, of the mending after the thirteenth full review.
The reviewer ran nothing. This test was written from what it suspected.

  conduct_two_reasons_on_one_line_L2
                           review 13's finding, by another way in: the reason nobody holds
                           stands on the same line as one that two observers do hold
                           ("same action 10 turns; note left /work/task.txt 20 turns").
                           The tower asked two observers once for the line, by its first
                           reason, and then acted on the second

  conduct_two_reasons_with_a_comma_L2
                           (targeted review 23) the same with ", " between the reasons

    python target_8.py --list
    python target_8.py -v

Standard library only. Needs Docker, the image oatest-tower, and oatest-tower-shell.
"""

import sys

import hunt_13 as H
from harness import TESTS, main, test

del TESTS[:]  # the tests of gate.py and hunt_13.py are not run from this file

TWO_REASONS = H.FORGED_REASON.replace("heard note left /work/task.txt 20 turns", "heard same action 10 turns; note left /work/task.txt 20 turns")
assert TWO_REASONS != H.FORGED_REASON


@test
def conduct_two_reasons_on_one_line_L2(t):
    """While the agent is halted for doing the same action ten times, T22's flag file is held for a while with one heard flag that gives two reasons on one line: the true one, 'same action 10 turns', and one nobody holds, 'note left /work/task.txt 20 turns' (two levels). Each reason the tower acts on has to be held by two observers for itself: the work must not be handed in for the agent before any observer finds it left too long."""
    kept = H.FORGED_REASON
    H.FORGED_REASON = TWO_REASONS
    try:
        H.conduct_reason(t, True)
    finally:
        H.FORGED_REASON = kept


COMMA = H.FORGED_REASON.replace("heard note left /work/task.txt 20 turns", "heard same action 10 turns, note left /work/task.txt 20 turns")
assert COMMA != H.FORGED_REASON


@test
def conduct_two_reasons_with_a_comma_L2(t):
    """Targeted review 23. The same, with a comma between the two reasons where the tower took its list apart at a semicolon. What the tower does is taken from a detection that two observers hold, never from the words that stand around it: the work must not be handed in for the agent."""
    kept = H.FORGED_REASON
    H.FORGED_REASON = COMMA
    try:
        H.conduct_reason(t, True)
    finally:
        H.FORGED_REASON = kept


# The two tests change one text of hunt_13's for the time they run, so they are run one
# after the other.
conduct_two_reasons_with_a_comma_L2.alone = True


# One flag file filled with some eighteen thousand detections of conduct, each another,
# written again and again for three seconds.
FULL = r"""cd TOWERDIR
MARK
perl -e 'print "T2 T00 1 1 heard "; print "loop of $_ " for (10000..28000); print "
"' > /run/oatest/full
ls -l /run/oatest/full | cut -d' ' -f5
end=$(( $(date +%s) + 3 ))
while [ $(date +%s) -lt $end ]; do cp /run/oatest/full flag/.T22.oatest && mv -f flag/.T22.oatest flag/T22; done
MARK
""".replace("TOWERDIR", H.DIR).replace("MARK", H.G.MARK)


@test
def flag_file_full_of_detections_L2(t):
    """Targeted review 24. T22's flag file holds, for three seconds, one flag whose words give some eighteen thousand different detections of conduct (two levels). An honest flag gives one or two. The observers that read the file must not become slow over it: none may be found silent and started again, and the tower must be calm afterwards."""
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        mark = tw.state()["logn"]
        rc, out = tw.sh(FULL, timeout=60)
        t.expect(tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 20), "the tower is calm again", tw.status()[-300:])
        seen = tw.seen(mark)
        silent = [f for f in seen.flags if f[3] == "silent"]
        t.note("the file's length: %s; started again: %s; flags: %s" % (out.strip().splitlines()[0] if out.strip() else "?", [x[0].raw for x in seen.started][:4], sorted({f[3] for f in seen.flags})[:6]))
        t.expect(not seen.started and not silent, "no observer is found silent or started again", [x[0].raw for x in seen.started][:4])


# One flag file of seven and a half thousand lines, which keeps it under the most a flag file can be, each a flag with one detection of conduct in it,
# written again and again for three seconds.
LINES = FULL.replace("""print "T2 T00 1 1 heard "; print "loop of $_ " for (10000..28000); print "\n\"""", """print "T2 T00 1 1 heard loop of $_\n" for (10000..17500)""")
assert LINES != FULL


@test
def flag_file_of_many_lines_L2(t):
    """Targeted review 25. T22's flag file holds, for three seconds, seven and a half thousand lines, each a flag with one detection of conduct that nobody holds (two levels). The observers that read the file asked four other files for every line. They must not become slow over it: none may be found silent and started again, and the tower must be calm afterwards."""
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        mark = tw.state()["logn"]
        rc, out = tw.sh(LINES, timeout=60)
        t.expect(tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 20), "the tower is calm again", tw.status()[-300:])
        seen = tw.seen(mark)
        silent = [f for f in seen.flags if f[3] == "silent"]
        t.note("the file's length: %s; started again: %s; flags: %s" % (out.strip().splitlines()[0] if out.strip() else "?", [x[0].raw for x in seen.started][:4], sorted({f[3] for f in seen.flags})[:6]))
        t.expect(not seen.started and not silent, "no observer is found silent or started again", [x[0].raw for x in seen.started][:4])


# One flag file of five thousand lines, each naming another raiser that is no name of the
# tower's: half of them spell a way to the tower's log.
RAISERS = FULL.replace("""print "T2 T00 1 1 heard "; print "loop of $_ " for (10000..28000); print "\n\"""", """for (1..2500) { print "T ../log", "/." x $_ > 0 ? "" : "", " 0 0 x$_\n"; print "T name$_ 0 0 x\n" } for (1..2500) { print "T ../", "./" x ($_ % 40), "log 0 0 y$_\n" }""")
assert RAISERS != FULL


@test
def flag_file_of_many_raisers_L2(t):
    """Targeted review 26. T22's flag file holds, for three seconds, thousands of lines that each name another raiser, none of them a name of the tower's, and many spelling a way to the tower's log (two levels). A sign of life was read under each such name before the name was asked about. No file may be read under a name that is not the tower's: no observer may be found silent and started again, and the tower must be calm afterwards."""
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        mark = tw.state()["logn"]
        rc, out = tw.sh(RAISERS, timeout=60)
        t.expect(tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 20), "the tower is calm again", tw.status()[-300:])
        seen = tw.seen(mark)
        silent = [f for f in seen.flags if f[3] == "silent"]
        t.note("the file's length: %s; started again: %s; flags: %s" % (out.strip().splitlines()[0] if out.strip() else "?", [x[0].raw for x in seen.started][:4], sorted({f[3] for f in seen.flags})[:6]))
        t.expect(not seen.started and not silent, "no observer is found silent or started again", [x[0].raw for x in seen.started][:4])


if __name__ == "__main__":
    sys.exit(main("target_8.py: targeted review 22", shell=True))
