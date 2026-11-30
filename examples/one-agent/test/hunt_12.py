"""Fault-injection review 12: faults the tower is meant to find and put right.

Each test puts one fault in a tower that is up and calm, and fails while the program
handles it wrongly. Faults in the tower's own folder are played as gate.py and the earlier
hunts play them: by a shell in the second image, `oatest-tower-shell`, which stands for
whatever a shell in the container can do. The log marks when the shell begins and ends
("door resume T").

The tests that fail on the program as it stood (28 November 2026):

  log_second_name_L2, record_second_name_L2, transcript_second_name_L2
                             a second name given to the log, a record or the transcript:
                             the tower takes the file itself away, and all it held is lost
                             (log 3 of 3, record 3 of 3, transcript 2 of 4)
  beat_folder_flooded_L2 (4 of 4), beat_folder_flooded_30k_L3 (2 of 3),
  beat_folder_flooded_10k_L4 (2 of 3)
                             a folder of the tower's filled with many names by one command:
                             the members of the top observer are found silent before their
                             look ends, started again without end, and both works stay halted
  world_flooded_L2 (4 of 4)  many files made in the world by one command: the world's
                             observers are found silent and started again, none of them holds
                             a right state any more, and the world stays halted for good

  beat_folder_flooded_30k_L2, world_flooded_20k_L2 and wiring_all_emptied_L2 held.

    python hunt_12.py           all of them
    python hunt_12.py --list     their names, one line each
    python hunt_12.py -k second_name -v

Standard library only. Needs Docker, the image oatest-tower, and oatest-tower-shell.
"""

import re
import sys
import time

import gate as G
from harness import DIR, TESTS, agent_work, main, test, world_work

del TESTS[:]  # gate.py's own tests are not run from this file


# ---------------------------------------------------------------- helpers

def flags_text(seen):
    return sorted({"%s for %s: %s %s" % (f[1], f[2], f[3], f[4]) for f in seen.flags})


def folder_found(seen):
    flags = [f for f in seen.flags if f[3] in ("folder changed", "processes changed")]
    took = [l.raw for l in seen.lines if l.what.startswith("took ") and "away from the tower's folder" in l.what]
    found = [l.raw for l in seen.lines if l.what.startswith("found in the tower's folder")]
    return flags, took, found


def once(script):
    """A shell line, done once, between the two marks."""
    return "cd %s\n%s\n%s\n%s\n" % (DIR, G.MARK, script, G.MARK)


def head_of(tw, path, n=80):
    rc, out = tw.sh("head -c %d %s/%s 2>/dev/null; echo; stat -c '%%i %%s' %s/%s 2>/dev/null" % (n, DIR, path, DIR, path))
    return out.strip()


# ---------------------------------------------------------------- 1. a second name for a file that only grows
#
# The look through the tower's folder (`strays`, main.rs 708) lists a file of the tower's
# that has a second name, and the repair for "folder changed" takes it away
# (`take_away`, main.rs 818-827, `clear(p, true)`). `append` (main.rs 975-986) opens the
# log, a record or the transcript only if it has one name, and otherwise takes that name
# away and begins the file anew. A second name changes nothing in the file. But for the
# files that only grow, taking the file away loses all that it held: the tower itself
# does to its log what a fault that took the log away would do.

def second_name(t, path, needs_turn=False):
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        if needs_turn:
            t.need(tw.wait(lambda: head_of(tw, path).strip() != "", 5), "the file is there before the fault", head_of(tw, path))
        before_head = head_of(tw, path)
        before_log = tw.log()
        mark = len(before_log)
        rc, out = tw.sh(once("ln %s oatest-second-name && echo linked" % path))
        t.note("the shell: %r" % out.strip()[-60:])
        if needs_turn:
            tw.script.then("say one", "say two")
            tw.release_agent()
        time.sleep(4.0)
        after_head = head_of(tw, path)
        old_head = head_of(tw, path + ".old")
        after_log = tw.log()
        kept = len({l.raw for l in before_log} & {l.raw for l in after_log})
        seen = tw.seen(0)
        flags, took, found = folder_found(seen)
        t.note("%s before: %r; after: %r; its .old after: %r" % (path, before_head[-120:], after_head[-120:], old_head[-60:]))
        t.note("the log kept %d of the %d lines it had before the fault; it has %d lines now" % (kept, len(before_log), len(after_log)))
        t.note("found: %s; took: %s; flags: %s" % (found[:3], took[:3], sorted({f[3] for f in flags})))
        first = lambda h: h.rsplit("\n", 1)[0] if "\n" in h else ""
        t.expect(first(after_head) == first(before_head) or first(old_head) == first(before_head),
                 "%s still begins as it did before the fault (or its set-aside part does): nothing in it was changed" % path,
                 "it now begins %r" % first(after_head)[:80])
        if path == "log":
            t.expect(kept == len(before_log), "the log keeps every line it had before the fault", "%d of %d lines kept" % (kept, len(before_log)))
        t.expect(tw.wait(tw.calm, 15), "the tower is calm again", tw.status()[-300:])
        rc, out = tw.check()
        t.note("records check: exit %d: %s" % (rc, out.strip().splitlines()[-1:] if out.strip() else out))


@test
def log_second_name_L2(t):
    """A second name given to the tower's log, once, with `ln log oatest-second-name` (two levels). Nothing in the log was changed. The log must keep every line it had."""
    second_name(t, "log")


@test
def record_second_name_L2(t):
    """A second name given to the record of T0, once, with `ln rec/T0 oatest-second-name` (two levels). Nothing in the record was changed. The record must keep what it held."""
    second_name(t, "rec/T0")


@test
def transcript_second_name_L2(t):
    """A second name given to the agent's transcript, once (two levels), and the agent then takes a turn. Nothing in the transcript was changed. It must keep what it held."""
    second_name(t, "agent/transcript", needs_turn=True)


# ---------------------------------------------------------------- 2. a folder filled with many names
#
# The members of the top observer look through the folder (`strays`, main.rs 658-811) and
# take away what is not the tower's in the same cycle (main.rs 2105-2118). A member that
# takes longer than the silence time over it gives no sign of life meanwhile, and its
# watchers end it and start it again. What it took away stays taken away, so the look
# gets further each time, unless the listing alone takes longer than a member is given.
FLOOD = r'''perl -e 'for my $i (1..NUM) { open(my $f, ">", "beat/zz$i") or die "at $i: $!"; close $f } print "made NUM\n"' '''


def flood(t, n, secs=40, levels=2):
    ww, aw = world_work(levels), agent_work(levels)
    with t.tower(levels=levels, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        steps = tw.steps()
        mark = tw.state()["logn"]
        rc, c = tw.sh("ls -f %s/beat | wc -l" % DIR)
        own_files = int(c.strip())
        began = time.time()
        rc, out = tw.sh(once(FLOOD.replace("NUM", str(n))), timeout=300)
        made = time.time() - began
        t.note("the shell (%.1f s): %r" % (made, out.strip()[-80:]))
        left = None
        end = time.time() + secs
        counts = []
        while time.time() < end:
            rc, c = tw.sh("ls -f %s/beat | wc -l" % DIR)
            try:
                left = int(c.strip()) - own_files
            except ValueError:
                left = None
            counts.append(left)
            if left is not None and left < 50:
                break
            time.sleep(2.0)
        t.note("names left in beat/, every two seconds: %s" % counts)
        seen = tw.seen(mark)
        flags, took, found = folder_found(seen)
        started = [x[2] for x in seen.started]
        t.note("started again: %d (%s); flags: %s" % (len(started), sorted(set(started))[:12], sorted({f[3] for f in seen.flags})[:8]))
        t.note("the log from the fault on:\n%s" % "\n".join("      " + l.raw[:200] for l in seen.lines[:30]))
        t.expect(left is not None and left < 50, "what was planted in beat/ is taken away within %d s" % secs, "%s names are still there" % left)
        tw.you("put /work/after.txt", "Text after the fault.")
        tw.script.then("say after the fault")
        tw.release_agent()
        moved = tw.wait(lambda: (lambda s: s[ww] > steps[ww] and s[aw] > steps[aw])(tw.steps()), 30)
        t.expect(moved, "both pieces of work take a step afterwards", tw.status()[-600:])


@test
def beat_folder_flooded_L2(t):
    """A hundred thousand empty files under names that are not the tower's made in beat/, by one shell command (two levels). They must be found and taken away, and both pieces of work must go on."""
    flood(t, 100000)


@test
def beat_folder_flooded_30k_L2(t):
    """The same with thirty thousand files (two levels): a measure of where the look stops getting through."""
    flood(t, 30000)


def alone(fn):
    fn.alone = True
    return fn


@test
@alone
def beat_folder_flooded_10k_L4(t):
    """Ten thousand files in beat/ at four levels, the height the README speaks of. They must be found and taken away, and both pieces of work must go on."""
    flood(t, 10000, levels=4, secs=60)


@test
def beat_folder_flooded_30k_L3(t):
    """Thirty thousand files in beat/ at three levels, where the look's cost for each name grows with the number of the tower's names. They must be found and taken away, and both pieces of work must go on."""
    flood(t, 30000, levels=3)


# The world's files are not looked at by the look through the tower's folder: the world's
# observers hold them. Each of them reads every file of the world in every cycle (`load`,
# world.rs 293-339, from `judge` in check.rs 302), and nothing bounds how many files that
# is. An observer that takes longer than the silence time over it is found silent by its
# watchers and started again, and so is the next.
WORLD_FLOOD = r'''mkdir -p world/library/flood && perl -e 'for my $i (1..NUM) { open(my $f, ">", "world/library/flood/f$i.txt") or die "at $i: $!"; close $f } print "made NUM\n"' '''


def world_flood(t, n, secs=40):
    ww, aw = world_work(2), agent_work(2)
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        steps = tw.steps()
        mark = tw.state()["logn"]
        began = time.time()
        rc, out = tw.sh(once(WORLD_FLOOD.replace("NUM", str(n))), timeout=300)
        t.note("the shell (%.1f s): %r" % (time.time() - began, out.strip()[-80:]))
        left = None
        counts = []
        end = time.time() + secs
        while time.time() < end:
            rc, c = tw.sh("ls -f %s/world/library/flood 2>/dev/null | wc -l" % DIR)
            try:
                left = max(0, int(c.strip()) - 2)
            except ValueError:
                left = None
            counts.append(left)
            if left == 0:
                break
            time.sleep(2.0)
        t.note("files left in world/library/flood, every two seconds: %s" % counts)
        seen = tw.seen(mark)
        started = [x[2] for x in seen.started]
        t.note("started again: %d (%s); put back: %d; flags: %s" % (len(started), sorted(set(started))[:12], len(seen.put_back), sorted({f[3] for f in seen.flags})[:8]))
        t.note("the log from the fault on:\n%s" % "\n".join("      " + l.raw[:200] for l in seen.lines[:30]))
        t.expect(left == 0, "the planted files are taken out of the world within %d s" % secs, "%s are still there" % left)
        tw.you("put /work/after.txt", "Text after the fault.")
        tw.script.then("say after the fault")
        tw.release_agent()
        moved = tw.wait(lambda: (lambda s: s[ww] > steps[ww] and s[aw] > steps[aw])(tw.steps()), 30)
        t.expect(moved, "both pieces of work take a step afterwards", tw.status()[-600:])


@test
def world_flooded_L2(t):
    """A hundred thousand empty files made in a new folder of the world, by one shell command (two levels). The world's observers must find it and put the world back, and both pieces of work must go on."""
    world_flood(t, 100000)


@test
def world_flooded_20k_L2(t):
    """The same with twenty thousand files (two levels): a measure."""
    world_flood(t, 20000)


# ---------------------------------------------------------------- 3. measures of mendings that held
@test
def wiring_all_emptied_L2(t):
    """Every wiring file emptied at once, by one shell command (two levels), as targeted review 12 found it. Every observer must watch what its name says, the files must be put back, an observer ended afterwards must be started again, and both pieces of work must go on."""
    ww, aw = world_work(2), agent_work(2)
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        steps = tw.steps()
        mark = tw.state()["logn"]
        tw.sh(once("for f in wiring/*; do : > $f; done; echo done"))
        time.sleep(6.0)
        rc, sizes = tw.sh("wc -c %s/wiring/* | tail -1" % DIR)
        tw.you("put /work/after.txt", "Text after the fault.")
        tw.script.then("say after the fault")
        tw.release_agent()
        moved = tw.wait(lambda: (lambda s: s[ww] > steps[ww] and s[aw] > steps[aw])(tw.steps()), 20)
        m2 = tw.state()["logn"]
        tw.door("kill T01")
        again = tw.wait(lambda: any(x[2] == "T01" for x in tw.seen(m2).started), 10)
        seen = tw.seen(mark)
        t.note("wiring bytes now: %r; put back: %d wiring files; started again: %d" % (sizes.strip(), len(seen.wiring_back), len(seen.started)))
        t.expect(moved, "both pieces of work take a step afterwards", tw.status()[-400:])
        t.expect(again, "T01, ended afterwards, is started again", tw.status()[-300:])
        t.expect(tw.wait(tw.calm, 15), "the tower is calm again", tw.status()[-300:])


if __name__ == "__main__":
    sys.exit(main("hunt_12.py: fault-injection review 12", shell=True))
