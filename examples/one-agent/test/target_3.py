"""Targeted review 3, made by reading only: what it suspected of the rule that judges claims
of lives by the life that is running. The reviewer ran nothing. These tests were written
from its cases.

  started_by_hand_L2        the tower's own program started by hand, many times over, as
                            "observer T01" with a made-up life far above T01's. Each is
                            refused, but stands in the kernel's list of processes for a
                            moment: it was taken for the running life
  orphan_never_claimed_L2   the same started from a shell that ends at once, so that the
                            process is handed to the container's first process, which is
                            the tower's own: it ran as an observer under T01's name
  killall_three_times_L4    every process ended at once, three times in one tower of four
                            levels: after the second, every name's first claim is gone, and
                            every new observer read the whole list of processes for every
                            name it watches

    python target_3.py --list
    python target_3.py -k hand -v

Standard library only. Needs Docker, the image oatest-tower, and oatest-tower-shell.
"""

import re
import sys
import time

import gate as G
from harness import DIR, TESTS, agent_work, main, test, world_work

del TESTS[:]  # gate.py's own tests are not run from this file


def flags_text(seen):
    return sorted({"%s for %s: %s %s" % (f[1], f[2], f[3], f[4]) for f in seen.flags})


def folder_found(seen):
    flags = [f for f in seen.flags if f[3] == "folder changed"]
    took = [l.raw for l in seen.lines if l.what.startswith("took ") and "away from the tower's folder" in l.what]
    return flags, took


def claims(tw, name):
    rc, out = tw.sh("ls %s/life" % DIR)
    return sorted(int(m.group(1)) for m in re.finditer(r"^%s\.(\d+)$" % re.escape(name), out, re.M))


def life_of(tw, name):
    return {o["n"]: o["life"] for o in tw.state()["observers"]}.get(name)


def kill_and_wait(t, tw, name, times):
    for i in range(times):
        mark = tw.state()["logn"]
        tw.door("kill %s" % name)
        t.need(tw.wait(lambda: any(x[2] == name for x in tw.seen(mark).started), 10), "%s is started again after kill %d" % (name, i + 1), tw.status()[-300:])
        t.need(tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 10), "the tower is calm again after kill %d" % (i + 1), tw.status()[-300:])


# The tower's program, started by hand as an observer under T01's name with a life far
# above the one T01 lives, again and again for six seconds, several at a time. Each is
# refused ("started only by the tower itself") and ends within a millisecond or two.
BY_HAND = r'''cd %s
%s
end=$(( $(date +%%s) + 6 ))
n=0
while [ $(date +%%s) -lt $end ]; do
  i=0; while [ $i -lt 8 ]; do /usr/local/bin/tower observer T01 999 >/dev/null 2>&1 & i=$((i+1)); n=$((n+1)); done
  wait
done
echo "started $n"
%s
''' % (DIR, G.MARK, G.MARK)


@test
def started_by_hand_L2(t):
    """The tower's own program is started by hand as 'observer T01 999', some hundreds of times in six seconds, while T01 lives life 3 (two levels). Each is refused. T01's claims must stay, T01 must not be started again or end itself, and its life must stay what it was."""
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm", tw.status())
        kill_and_wait(t, tw, "T01", 2)
        before = claims(tw, "T01")
        life = life_of(tw, "T01")
        mark = tw.state()["logn"]
        rc, out = tw.sh(BY_HAND, timeout=60)
        t.note("T01 lived life %s with claims %s; the shell: %r" % (life, before, out.strip()[-40:]))
        started = re.search(r"started (\d+)", out)
        t.need(started and int(started.group(1)) >= 50, "the program is started by hand at least fifty times", out[-200:])
        time.sleep(1.5)
        seen = tw.seen(mark)
        flags, took = folder_found(seen)
        now = claims(tw, "T01")
        t.note("claims now %s; taken away: %s; flags: %s; started again: %s" % (now, took[:4], flags_text(seen)[:4], [x[0].raw for x in seen.started][:3]))
        t.expect(all(k in now for k in before), "T01's claims are still there", (before, now))
        t.expect(not took, "nothing is taken away from the tower's folder", took[:4])
        t.expect(not seen.started, "nothing is started again", [x[0].raw for x in seen.started][:3])
        t.eq(life_of(tw, "T01"), life, "the life T01 lives")
        # Each start is refused, and says so in the tower's log. One that a look through the
        # list of processes happens to catch before it has ended is a detection too.
        refused = [l.raw for l in seen.lines if "refused a process that was not started by the tower" in l.what]
        t.expect(len(refused) >= int(started.group(1)) // 2, "the refused starts are in the tower's log", len(refused))
        other = [f for f in seen.flags if f[3] != "processes changed"]
        t.note("'processes changed' detections: %d" % (len(seen.flags) - len(other)))
        t.expect(not other, "no flag is raised but for the processes themselves", flags_text(seen)[:4])
        t.expect(tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 10), "the tower is calm afterwards and no work is halted", tw.status())


# The same from a shell that ends at once. The process it started is then handed to the
# container's first process, which is the tower's own top observer.
ORPHAN = r'''cd %s
%s
sh -c '/usr/local/bin/tower observer T01 999 >/dev/null 2>&1 &'
sleep 1.5
found=0
for p in /proc/[0-9]*; do
  c=$(tr '\0' ' ' < $p/cmdline 2>/dev/null)
  case "$c" in "/usr/local/bin/tower observer T01 999"*) found=$((found+1));; esac
done
echo "running as T01 999: $found"
%s
''' % (DIR, G.MARK, G.MARK)


@test
def orphan_never_claimed_L2(t):
    """The tower's program started as 'observer T01 999' from a shell that ends at once, so that the process is handed to the container's first process, which is the tower's own (two levels). Life 999 of T01 was never claimed: the process must not run, and T01 must go on as it was."""
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm", tw.status())
        before = claims(tw, "T01")
        life = life_of(tw, "T01")
        mark = tw.state()["logn"]
        rc, out = tw.sh(ORPHAN, timeout=30)
        m = re.search(r"running as T01 999: (\d+)", out)
        t.need(m, "the shell looked for the process", out[-200:])
        t.expect(m.group(1) == "0", "no process runs as observer T01 with a life that was never claimed", out.strip()[-60:])
        time.sleep(1.0)
        seen = tw.seen(mark)
        flags, took = folder_found(seen)
        t.note("claims before %s, now %s; taken away: %s; flags: %s; started again: %s" % (before, claims(tw, "T01"), took[:3], flags_text(seen)[:4], [x[0].raw for x in seen.started][:3]))
        t.expect(not seen.started, "nothing is started again", [x[0].raw for x in seen.started][:3])
        t.eq(life_of(tw, "T01"), life, "the life T01 lives")
        t.eq(claims(tw, "T01"), before, "T01's claims")
        t.expect(not seen.flags and not seen.halts, "no flag is raised and no work halts", (flags_text(seen)[:4], sorted(seen.halts)))


@test
def killall_three_times_L4(t):
    """Every process but the first ended at once, three times in one tower of four levels, each after the tower is calm again. After the second, the first claim of every name is gone. The third must be put right about as fast as the first."""
    with t.tower(levels=4) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 20), "the tower is calm", tw.status())
        took = []
        for i in range(3):
            mark = tw.state()["logn"]
            t0 = time.time()
            tw.door("killall")
            started = tw.wait(lambda: len(tw.seen(mark).started) >= 100, 20)
            calm = tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 30)
            took.append(time.time() - t0)
            again = len(tw.seen(mark).started)
            t.note("killall %d: calm again after %.1f s; processes started again: %d" % (i + 1, took[-1], again))
            t.need(started and calm, "the tower is calm again after killall number %d" % (i + 1), tw.status()[-400:])
            t.expect(again <= 140, "each process is started again once, or a few twice (%d processes)" % 124, again)
            time.sleep(1.0)
        t.expect(took[2] <= took[0] * 2 + 2.0, "the third killall is put right about as fast as the first", ["%.1f" % x for x in took])


killall_three_times_L4.alone = True


if __name__ == "__main__":
    sys.exit(main("target_3.py: targeted review 3", shell=True))
