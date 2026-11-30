"""Targeted reviews 33 and 34, made by reading only, of the mending after the seventeenth
full review. The reviewers ran nothing. This test was written from what they suspected.

  reorientation_in_flooded_inbox_L2
                           a reorientation asked for while the inbox holds a hundred thousand
                           planted files. The agent's process could not tell whether a
                           welcome already waited: it sent a second one, and after the
                           mending for that, none at all. The reorientation must wait until
                           the inbox can be read, and then send the welcome once

    python target_10.py --list
    python target_10.py -v

Standard library only. Needs Docker, the image oatest-tower, and oatest-tower-shell.
"""

import sys
import time

import gate as G
from harness import DIR, TESTS, main, test

del TESTS[:]  # gate.py's own tests are not run from this file


def flags_text(seen):
    return sorted({"%s for %s: %s" % (f[1], f[2], f[3]) for f in seen.flags})


# The files, and in the same moment the request for a reorientation, as the backdoor
# writes it. (Asked for at the backdoor's console, the request is passed on by the world's
# work, which is halted while the inbox is emptied: it would come too late to meet the
# inbox as it is now.)
FLOOD = r"""cd TOWERDIR
MARK
mkdir -p world/mail/inbox
perl -e 'for my $i (2..100001) { open(my $f, ">", "world/mail/inbox/$i.txt") or die "at $i: $!"; close $f } print "made\n"'
printf '1' > agent/.wipe.oatest && mv agent/.wipe.oatest agent/wipe && echo asked
MARK
""".replace("TOWERDIR", DIR).replace("MARK", G.MARK)


def welcomes(tw):
    """The emails in the inbox, and in the answered folder, that are a welcome after a reorientation."""
    rc, out = tw.sh("cd %s/world/mail && grep -l '^Id: welcome-' inbox/* answered/* 2>/dev/null | wc -l" % DIR)
    return int(out.strip() or "0")


@test
def reorientation_in_flooded_inbox_L2(t):
    """A hundred thousand empty files are made in /mail/inbox by one shell command, and a reorientation is asked for in the same moment, while they are still there (two levels). The agent's process cannot read such an inbox to its end, so it cannot tell whether a welcome already waits. The reorientation must wait, and say so; when the world's observers have emptied the inbox it must be done, and the welcome must come once."""
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        before = welcomes(tw)
        mark = tw.state()["logn"]
        tw.release_agent()
        rc, out = tw.sh(FLOOD, timeout=300)
        t.need("made" in out and "asked" in out, "the files are made in the inbox, and the reorientation asked for", out.strip()[-120:])
        done = tw.wait(lambda: any("reorientation complete" in l.what for l in tw.seen(mark).lines), 60)
        time.sleep(4.0)
        seen = tw.seen(mark)
        waited = [l.raw for l in seen.lines if "the reorientation waits" in l.what]
        completes = [l.raw for l in seen.lines if "reorientation complete" in l.what]
        rc, left = tw.sh("ls -f %s/world/mail/inbox 2>/dev/null | wc -l" % DIR)
        after = welcomes(tw)
        t.note("waited: %s; complete: %s; names in the inbox now: %s; welcomes before and after: %d, %d; flags: %s" % (
            waited[:2], completes[:2], left.strip(), before, after, flags_text(seen)[:4]))
        t.expect(done, "the reorientation is done once the inbox is emptied", tw.status()[-300:])
        # Whether the log says that it waited depends on where the agent's turn stood. A
        # turn that waits for the world's answer is not between two turns, and comes to
        # the request only once the world works again: by then the inbox can be read, and
        # nothing had to wait. So that line is noted, and not required.
        t.expect(len(completes) == 1, "the reorientation is done once", completes[:3])
        t.eq(after - before, 1, "how many welcome emails came")
        t.expect(tw.wait(tw.calm, 20), "the tower is calm", tw.status()[-300:])


if __name__ == "__main__":
    sys.exit(main("target_10.py: targeted reviews 33 and 34", shell=True))
