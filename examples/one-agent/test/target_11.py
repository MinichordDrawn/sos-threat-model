"""What the owner saw in a live tower of four levels: a claim of a life left with two names.

A claim is written beside its place and then linked into it, and the file beside it is
removed. A process that is ended between the two leaves the claim under both names. That
happened when the machine stood still for a moment and many processes were started again
at once. The look through the tower's folder took the file beside the claim away, rightly
and with no flag, and called the claim itself "a file with a second name": "folder
changed", a flag for the top scope, and both pieces of work halted with nothing wrong.

  claim_left_with_its_own_second_name_L2
                           the two names as an ended process leaves them: no detection,
                           the file beside the claim is taken away, the tower stays calm
  claim_with_another_second_name_L2
                           control: a claim whose second name is not its own file beside
                           it is still a detection

The state is made with a shell, since a process cannot be ended at that exact moment
from outside. It stands for something the tower does to itself.

    python target_11.py --list
    python target_11.py -v

Standard library only. Needs Docker, the image oatest-tower, and oatest-tower-shell.
"""

import sys
import time

import gate as G
from harness import DIR, TESTS, main, test

del TESTS[:]  # gate.py's own tests are not run from this file


def flags_text(seen):
    return sorted({"%s for %s: %s" % (f[1], f[2], f[3]) for f in seen.flags})


# A claim of the life after the one that runs, linked from a file beside it, as `claim`
# leaves them when its process is ended between the link and the removal.
PLANT = r"""cd TOWERDIR/life
K=$(ls | grep '^NAME\.[0-9][0-9]*$' | sed 's/.*\.//' | sort -n | tail -1)
K=$((K+1))
printf '%s000' "$(date +%s)" > BESIDE
ln BESIDE NAME.$K
echo made $K
"""


def planted(t, beside):
    name = "T01"
    with t.tower(levels=2, shell=True) as tw:
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        mark = tw.state()["logn"]
        rc, out = tw.sh(PLANT.replace("TOWERDIR", DIR).replace("BESIDE", beside).replace("NAME", name))
        t.need("made" in out, "the claim and the file beside it are made", out.strip()[-200:])
        k = out.split("made")[-1].strip()
        # A file beside a place is left alone while it is young, five seconds.
        time.sleep(8.0)
        seen = tw.seen(mark)
        said = [l.raw for l in seen.lines if "took life/" in l.what or "folder changed" in l.what]
        rc, left = tw.sh("ls -la %s/life | grep '%s\\.%s' ; true" % (DIR, name, k))
        t.note("life %s of %s; lines: %s; flags: %s; what stands: %s" % (k, name, said[:6], flags_text(seen)[:4], left.strip()[-200:]))
        calm = tw.wait(tw.calm, 20)
        return seen, said, calm, tw.status()[-300:]


@test
def claim_left_with_its_own_second_name_L2(t):
    """A claim of a life that stands under two names, its own and the file its writer made beside it, as a process leaves them when it is ended between linking the claim and removing that file (two levels). The file beside it is taken away as a leftover. The claim is the tower's own: no "folder changed", no flag, and the tower stays calm."""
    seen, said, calm, status = planted(t, ".NAME.$K.99999")
    t.expect(any("left it beside a file's place" in s for s in said), "the file beside the claim is taken away as what an ended process left", said[:4])
    t.expect(not any("second name" in s for s in said), "the claim is not taken for a file with a second name", said[:4])
    t.expect(not any("folder changed" in f for f in flags_text(seen)), "no flag for a changed folder", flags_text(seen)[:4])
    t.expect(calm, "the tower is calm", status)


@test
def claim_with_another_second_name_L2(t):
    """Control: a claim whose second name is some other file beside it, not one named for the claim (two levels). That is still a detection: "folder changed"."""
    seen, said, calm, status = planted(t, ".other.$K.99999")
    t.expect(any("folder changed" in f for f in flags_text(seen)), "a flag for a changed folder", flags_text(seen)[:4])
    t.expect(calm, "the tower is calm again", status)


if __name__ == "__main__":
    sys.exit(main("target_11.py: a claim left with two names", shell=True))
