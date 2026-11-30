"""Fault-injection review 9: faults the tower is meant to find and put right.

Each test puts one fault in a tower that is up and calm, and fails while the program
handles it wrongly. Faults in the tower's own folder are played as gate.py and the
earlier hunts play them: by a shell in the second image, `oatest-tower-shell`, which stands
for one process that has gone wrong, or for whatever a shell in the container can do. The
log marks when the shell begins and ends ("door resume T").

The tests that fail on the program as it stood (28 November 2026):

  planted_roll_of_member_L2, _agent_L2, _L3, planted_vouch_of_upper_coordinator_L3, _L4
                             a vouch or word file put once under the name of an observer
                             that writes no such file, with a wave number far ahead: its
                             coordinator finds it "wave ahead" and starts it again, over and
                             over; nothing takes the file away, and the work of that tower
                             stays halted for good
  full_of_tower_names_L2     the folder filled once with small files under names the tower
                             takes for its own (once/T0.DIGITS): never found, nothing is taken
                             away, and within 100 s no observer is left running
  log_removed_L2, log_linked_L2, record_removed_L2
                             the log or a record taken away, or the log given a second name:
                             never found; what it held is gone from it

  full_of_other_names_L2 is the control for full_of_tower_names_L2, and passes.

    python hunt_9.py           all of them
    python hunt_9.py --list     their names, one line each
    python hunt_9.py -k planted -v

Standard library only. Needs Docker, the image oatest-tower, and oatest-tower-shell
(python gate.py --build makes it).
"""

import sys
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


def once(script):
    """A shell line, done once, between the two marks."""
    return "cd %s\n%s\n%s\n%s\n" % (DIR, G.MARK, script, G.MARK)


# ---------------------------------------------------------------- 1. a number file planted where its owner writes none
#
# A coordinator finds a member wrong whose numbers stay ahead of its own: its wave, its
# vouch or its word (main.rs, "wave ahead", 1213-1224). It reads all three files for every
# member, whether or not that member writes the file. A member of a ring at the bottom
# vouches and gives no word (`rolls` is false: main.rs 1064), and a coordinator above the
# rings at the bottom gives a word and no vouch (`check` is None). The repair is to start
# the member again (main.rs 1541). A new life takes back a vouch or a word whose number is
# ahead of its own only if it is one it gives (main.rs 1418-1435: `check.is_some()`,
# `rolls`). So a file of that kind, put under the name of a member that writes none, stands
# for good: the member is found "wave ahead" and started again, over and over, and the
# flag for its coordinator's scope never lapses. `strays` (main.rs 448) does not take it
# away: its name is a name of the tower's (`most_of`, 420) and it is small.
def planted(t, levels, kind, name, work, other):
    with t.tower(levels=levels, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        rc, before = tw.sh("ls %s/%s" % (DIR, kind))
        t.note("%s/ before the fault: %s" % (kind, before.split()))
        t.need(name not in before.split(), "no %s/%s stands before the fault: its owner writes none" % (kind, name), before)
        mark = tw.state()["logn"]
        rc, out = tw.sh(once("echo '- - 999999999' > %s/.%s.oatest && mv %s/.%s.oatest %s/%s" % (kind, name, kind, name, kind, name)))
        time.sleep(6.0)
        steps = tw.steps()
        tw.you("put /work/after.txt", "Text after the fault.")
        tw.script.then("say after the fault")
        tw.release_agent()
        arrived = tw.wait(lambda: tw.steps()[work] > steps[work], 8)
        rc, still = tw.sh("cat %s/%s/%s 2>&1" % (DIR, kind, name))
        st = tw.status()
        seen = report(t, tw, mark, "%s/%s planted once, '- - 999999999'" % (kind, name))
        again = [x for x in seen.started if x[2] == name]
        t.note("%s started again %d times, why: %s" % (name, len(again), sorted({x[4] for x in again})))
        t.note("%s/%s 6 s later: %r" % (kind, name, still.strip()))
        t.note("status: %s" % " | ".join(st.strip().splitlines()[:6]))
        stray = [l.raw for l in seen.lines if "took" in l.what and "away from the tower's folder" in l.what]
        t.note("taken away from the tower's folder: %s" % stray[:3])
        halts = seen.halts.get(work, [])
        t.note("%s HALT lines: %d, the last still open: %s" % (work, len(halts), bool(halts and halts[-1][2] is None)))
        t.note("%s halted meanwhile: %s" % (other, bool(seen.halts.get(other))))
        t.expect(arrived, "%s takes a step within eight seconds after the fault (a file put from outside, and an action of the agent's)" % work, st[-500:])
        t.expect(tw.wait(tw.calm, 10), "the tower is calm again", st[-500:])
        t.expect("999999999" not in still, "the planted file is found and taken away, or written over", still.strip())


@test
def planted_roll_of_member_L2(t):
    """A word file put once under the name of T01, a member of a ring at the bottom of the world's tower, which gives no word, with a wave number far ahead (two levels). T0 reads it for 'wave ahead'. The tower must find it, put it right, and the world's work go on."""
    planted(t, 2, "roll", "T01", world_work(2), agent_work(2))


@test
def planted_roll_of_member_agent_L2(t):
    """The same in the agent's second tower: roll/T21 (two levels). The agent's work must go on afterwards."""
    planted(t, 2, "roll", "T21", agent_work(2), world_work(2))


@test
def planted_vouch_of_upper_coordinator_L3(t):
    """A vouch file put once under the name of T0, the head of the world's tower at three levels, which checks no work and gives no vouch, with a wave number far ahead. T reads it for 'wave ahead'. The tower must find it, put it right, and the world's work go on."""
    planted(t, 3, "vouch", "T0", world_work(3), agent_work(3))


@test
def planted_roll_of_member_L3(t):
    """The same one level further down: roll/T001, a member of a ring at the bottom of the world's tower, which T00 reads (three levels)."""
    planted(t, 3, "roll", "T001", world_work(3), agent_work(3))


@test
def planted_vouch_of_upper_coordinator_L4(t):
    """The same at four levels: vouch/T00, a coordinator in the middle of the world's tower that checks no work, which T0 reads."""
    planted(t, 4, "vouch", "T00", world_work(4), agent_work(4))


planted_vouch_of_upper_coordinator_L4.alone = True


# ---------------------------------------------------------------- 2. the folder filled with files that have the tower's names
#
# A process that cannot write gives up the top observer's reserve of a megabyte, takes away
# what `strays` finds is not the tower's, and tries once more (main.rs, `Files::write`,
# 736-755). Then it ends (exit code 3), unless it is the top observer. `strays` takes a
# file for the tower's own when its name is one that `most_of` (main.rs 409-437) gives a
# size for, and it is no larger. Some of those names stand for no file the tower ever
# writes, and for others the number at the end of the name may be any: `once/NAME.DIGITS`,
# `life/NAME.DIGITS`, `agent/pass.DIGITS`. Nothing looks at how full the folder is, and
# nothing takes such a file away. So a folder filled with them is never found ("folder
# changed" is never raised), the reserve buys a moment, and then every process that writes
# ends, and none can be started again: a start claims a life, which is a file.
#
# The control is the same fill under names the tower does not have: those are taken away by
# the first process that cannot write, and the tower goes on.
FILL = r'''i=0; while [ $i -lt 40000 ] && printf 'x' > PATTERN 2>/dev/null; do i=$((i+1)); done; echo "made $i"'''


def filled(t, pattern, must_hold):
    ww, aw = world_work(2), agent_work(2)
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        rc, df0 = tw.sh("df -k %s | tail -1" % DIR)
        mark = tw.state()["logn"]
        rc, out = tw.sh(once(FILL.replace("PATTERN", pattern)), timeout=120)
        rc, df1 = tw.sh("df -k %s | tail -1" % DIR)
        t.note("the shell: %r; the folder before: %r; after: %r" % (out.strip()[-60:], df0.strip(), df1.strip()))
        # The reserve gives the tower room for its log and its records for a minute or so.
        time.sleep(100.0)
        running = tw.running()
        t.note("the container 100 seconds later (running, exit code): %r" % running)
        t.need(running.startswith("true"), "the container still runs", running)
        st = tw.status()
        rc, df2 = tw.sh("df -k %s | tail -1; ls %s | tr '\\n' ' '; ls %s/once | wc -l" % (DIR, DIR, DIR))
        t.note("the folder now: %r" % df2.strip())
        t.note("status: %s" % " | ".join(st.strip().splitlines()[:4]))
        seen = report(t, tw, mark, "the folder filled with files named %s" % pattern)
        folder = [f for f in seen.flags if f[3] == "folder changed"]
        gave = [l.raw for l in seen.lines if "the reserve of space was given up" in l.what]
        t.note("'folder changed' detections: %d; writes that gave up the reserve: %d, e.g. %s" % (len(folder), len(gave), gave[:2]))
        t.note("what the container printed: %r" % tw.container_logs()[-600:])
        try:
            steps = tw.steps()
        except Exception as e:
            t.expect(False, "the page's process answers after the fault (it is started again by T when it is gone)", e)
            t.expect(folder or not must_hold, "what filled the folder is found ('folder changed')", "no observer found it")
            return
        tw.you("put /work/after.txt", "Text after the fault.")
        tw.script.then("say after the fault")
        tw.release_agent()
        moved = tw.wait(lambda: (lambda s: s[ww] > steps[ww] and s[aw] > steps[aw])(tw.steps()), 15)
        t.expect(moved, "both pieces of work take a step after the fault", tw.status()[-600:])
        t.expect(tw.wait(tw.calm, 10), "the tower is calm again", tw.status()[-600:])
        if must_hold:
            t.expect(folder, "what filled the folder is found ('folder changed')", "no observer found it")


@test
def full_of_tower_names_L2(t):
    """The tower's folder filled to the last block, once, with small files named as the tower names the keys of its turns to put a state back (once/T0.DIGITS), which no process of the tower writes (two levels). The tower must find it, make room, and both pieces of work go on."""
    filled(t, "once/T0.$((1000000000+i))", True)


@test
def full_of_other_names_L2(t):
    """The control: the same fill under names the tower does not have (/run/tower/fill.N). The first process that cannot write takes them away, and the tower goes on."""
    filled(t, "fill.$i", False)


# ---------------------------------------------------------------- 3. the log or a record taken away
#
# The log, the records and the transcript grow in place (main.rs, `append`, 567-601). A
# missing one is made again by the next line, as a new file, empty. `strays` (main.rs 448)
# lists what is there and is not the tower's; it has no list of what must be there. So a
# log or a record taken away is never found, and what it held is gone: the log the agent
# reads with `log`, and the records `tower door check` judges. Put once under another name
# of the tower's as a second name (a hard link), the log is taken away by its own next line
# (`append` takes away a name that has a second one), and what it held stays under the
# other name, where nothing reads it and nothing finds it.
def log_gone(t, script, kind):
    ww = world_work(2)
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        before = tw.log()
        mark = len(before)
        rc, out = tw.sh("cd %s && %s && echo done" % (DIR, script))
        t.note("the shell: %r" % out.strip())
        tw.you("put /work/after.txt", "Text after the fault.")
        t.need(tw.wait(lambda: tw.file("/work/after.txt") is not None, 10), "a file put afterwards arrives", tw.status())
        time.sleep(3.0)
        after = tw.log()
        kept = [l.raw for l in before if l.raw in {a.raw for a in after}]
        flags = sorted({"%s %s %s" % (f[2], f[3], f[4]) for f in tw.seen(0).flags})
        found = [f for f in flags if "folder changed" in f]
        t.note("the log: %d lines before the fault, %d now, of which %d from before; first line now: %r" % (len(before), len(after), len(kept), after[0].raw if after else None))
        t.note("flags in the log as it stands: %s" % flags[:6])
        rc, ls = tw.sh("cd %s && ls -l log* rec/ | head -30" % DIR)
        t.note("the folder: %s" % " | ".join(ls.strip().splitlines()[:8]))
        rc_check, check = tw.check()
        t.note("records check: exit %d; %s" % (rc_check, check.strip().splitlines()[-1:] if check.strip() else ""))
        if kind == "log":
            t.expect(found or len(kept) == len(before), "the log taken away is found ('folder changed'), or it keeps what it held", "%d of %d lines kept, and no detection" % (len(kept), len(before)))
        else:
            t.expect(found, "the record taken away is found ('folder changed')", "no detection; records check exit %d" % rc_check)


@test
def log_removed_L2(t):
    """The tower's log taken away, once, with a shell in the container (two levels). It must be found, or keep what it held."""
    log_gone(t, "rm log", "log")


@test
def log_linked_L2(t):
    """The tower's log given a second name, once, under a name of the tower's that nothing writes (rec/page.old) (two levels). It must be found, or keep what it held."""
    log_gone(t, "ln -f log rec/page.old", "log")


@test
def record_removed_L2(t):
    """The record of the world's work process taken away, once (two levels). It must be found."""
    log_gone(t, "rm -f rec/WT0 rec/WT0.old", "rec")


if __name__ == "__main__":
    sys.exit(main("hunt_9.py: fault-injection review 9", shell=True))
