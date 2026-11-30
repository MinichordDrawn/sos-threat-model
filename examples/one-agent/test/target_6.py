"""Targeted review 12, made by reading only, of the mending after the eleventh full review.
The reviewer ran nothing. These tests were written from what it suspected.

  wiring_files_emptied_L2  every wiring file emptied at once: every observer then watched
                           nobody, nothing was found, and the tower stopped for good, as
                           it had with the folder taken away
  wiring_files_wrong_L2    the same with every wiring file naming one observer only
  file_at_folder_place_L2  a file put where a folder of the tower's is: found once, and
                           the folder made again in the same repair, with no second flag
                           from the next look for a fault already put right

  link_at_folder_place_to_sibling_L2
                           (targeted review 14) a link to rec/ put where vouch/ is: nothing
                           is looked at, or taken away, through the link

    python target_6.py --list
    python target_6.py -k wiring -v

Standard library only. Needs Docker, the image oatest-tower, and oatest-tower-shell.
"""

import sys
import time

import gate as G
from harness import DIR, TESTS, agent_work, main, test, world_work

del TESTS[:]  # gate.py's own tests are not run from this file


def flags_text(seen):
    return sorted({"%s for %s: %s %s" % (f[1], f[2], f[3], f[4]) for f in seen.flags})


def once(script):
    """A shell line, done once, between the two marks."""
    return "cd %s\n%s\n%s\n%s\n" % (DIR, G.MARK, script, G.MARK)


def wiring_all(t, script, what):
    ww, aw = world_work(2), agent_work(2)
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        rc, before = tw.sh("cd %s/wiring && cat $(ls) | cksum" % DIR)
        steps = tw.steps()
        mark = tw.state()["logn"]
        tw.sh(once(script))
        t.expect(tw.wait(lambda: tw.seen(mark).flags, 10), "it is found", tw.status()[-300:])
        t.need(tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 30), "the tower is calm again", tw.status())
        rc, after = tw.sh("cd %s/wiring && cat $(ls) | cksum" % DIR)
        tw.you("put /work/after.txt", "Text after the fault.")
        tw.script.then("say after the fault")
        tw.release_agent()
        moved = tw.wait(lambda: (lambda s: s[ww] > steps[ww] and s[aw] > steps[aw])(tw.steps()), 15)
        seen = tw.seen(mark)
        t.note("%s. Flags: %s. Started again: %d. Wiring files before and after: %r, %r" % (what, flags_text(seen)[:6], len(seen.started), before.strip(), after.strip()))
        t.eq(after.strip(), before.strip(), "every wiring file, as it was before")
        t.expect(moved, "both pieces of work take a step afterwards", tw.status()[-600:])
        m2 = tw.state()["logn"]
        tw.door("kill T01")
        t.expect(tw.wait(lambda: any(x[2] == "T01" for x in tw.seen(m2).started), 10), "an observer ended afterwards is started again", tw.status()[-300:])


@test
def wiring_files_emptied_L2(t):
    """Every wiring file emptied at once (two levels). An observer whose file names nobody must still watch what its name says: the wiring must be found wrong and put back, both pieces of work must go on, and an observer ended afterwards must be started again."""
    wiring_all(t, "for f in wiring/*; do : > $f; done; echo done", "every wiring file emptied")


@test
def wiring_files_wrong_L2(t):
    """Every wiring file made to name the one observer T00 and nobody else, at once (two levels). The wiring must be found wrong and put back, both pieces of work must go on, and an observer ended afterwards must be started again."""
    wiring_all(t, "for f in wiring/*; do printf 'T00\\n' > $f; done; echo done", "every wiring file naming T00 only")


@test
def file_at_folder_place_L2(t):
    """The folder archive/ taken away and a file put in its place, once, while the world takes no step (two levels). Nothing writes into that folder then, so it is the look through the tower's folder that comes to it. It must be found once, the file taken away and the folder made again; the look after that must not raise a flag for the folder being gone, which was put right already. (Where a process writes into the folder first, as into outside/, that process takes the file away and makes the folder, with a line in the log and no flag.)"""
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        mark = tw.state()["logn"]
        tw.sh(once("rm -rf archive && : > archive; echo done"))
        t.expect(tw.wait(lambda: [f for f in tw.seen(mark).flags if f[3] == "folder changed"], 10), "it is found ('folder changed')", tw.status()[-300:])
        time.sleep(3.0)
        seen = tw.seen(mark)
        rc, ls = tw.sh("ls -ld %s/archive | cut -c1" % DIR)
        raised = [f for f in seen.flags if f[3] == "folder changed"]
        again = [l.raw for l in seen.lines if "was taken away, and is made again" in l.what]
        t.note("flags: %s; lines about a folder made again: %s; archive is now: %r" % (flags_text(seen)[:6], again[:3], ls.strip()))
        t.eq(ls.strip(), "d", "what stands at archive now")
        t.eq(len(raised), 1, "how many times 'folder changed' was raised")
        t.expect(not again, "no later look finds the folder gone", again[:3])
        t.expect(tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 15), "the tower is calm again", tw.status())


@test
def link_at_folder_place_to_sibling_L2(t):
    """Targeted review 14. The folder vouch/ taken away and a link to the tower's own rec/ folder put in its place, once (two levels). Nothing is looked at or taken away through the link: every record must still be there, vouch must be a folder again, and both pieces of work must go on."""
    ww, aw = world_work(2), agent_work(2)
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        rc, before = tw.sh("ls %s/rec | grep -vc '^\.'" % DIR)
        steps = tw.steps()
        mark = tw.state()["logn"]
        # The observers write into vouch/ every cycle and make the folder again when it is
        # gone, so a link made a moment after the folder is taken away can land INSIDE a
        # new folder. The shell goes on until the link stands where the folder was.
        tw.sh(once("i=0; until [ -L vouch ] || [ $i -gt 200 ]; do rm -rf vouch; ln -s %s/rec vouch 2>/dev/null; [ -L vouch ] || rm -f vouch/rec; i=$((i+1)); done; [ -L vouch ] && echo linked" % DIR))
        t.expect(tw.wait(lambda: tw.seen(mark).flags, 10), "it is found", tw.status()[-300:])
        t.need(tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 20), "the tower is calm again", tw.status())
        rc, after = tw.sh("ls %s/rec | grep -vc '^\.'" % DIR)
        rc, ls = tw.sh("ls -ld %s/vouch | cut -c1" % DIR)
        seen = tw.seen(mark)
        took = [l.raw for l in seen.lines if l.what.startswith("took ") and "away from the tower's folder" in l.what]
        t.note("flags: %s; taken away: %s; records before and after: %s, %s" % (flags_text(seen)[:6], took[:4], before.strip(), after.strip()))
        t.eq(ls.strip(), "d", "what stands at vouch now")
        t.eq(after.strip(), before.strip(), "how many records there are")
        t.expect(not [x for x in took if "vouch/" in x], "nothing is taken away from inside vouch", took[:4])
        tw.you("put /work/after.txt", "Text after the fault.")
        tw.script.then("say after the fault")
        tw.release_agent()
        t.expect(tw.wait(lambda: (lambda s: s[ww] > steps[ww] and s[aw] > steps[aw])(tw.steps()), 15), "both pieces of work take a step afterwards", tw.status()[-600:])


if __name__ == "__main__":
    sys.exit(main("target_6.py: targeted review 12", shell=True))
