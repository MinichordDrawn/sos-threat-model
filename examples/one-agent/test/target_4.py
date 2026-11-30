"""Targeted review 4, made by reading only, and the owner's question whether a process
started by hand is detected or only refused. The members of the top observer now look
through the kernel's list of processes as they look through the tower's folder: the tower
claims a life before it starts the process that lives it, so a process without a claim,
or a second process under one name and life, is not the tower's.

  claim_of_running_life_removed_L2
                         the claim of the life T01 lives is taken away: it was never
                         found, and a later restart gave T01 the same life number again
  every_claim_removed_L2 all of T01's claims taken away
  second_process_same_life_L2
                         the tower's program started from a shell that ends at once, as
                         T01 with the very life T01 lives: it ran beside the real one
  held_by_hand_L2        the program started by hand under T01's name with a made-up life,
                         and held before it can refuse itself: nothing ended it
  refused_leaves_a_line_L2
                         a start by hand that is refused must leave a line in the log
  restarts_raise_nothing_L3
                         the control: observers ended one after another, and every process
                         at once, raise nothing about processes

    python target_4.py --list
    python target_4.py -k claim -v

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


def of_processes(seen):
    flags = [f for f in seen.flags if f[3] == "processes changed"]
    ended = [l.raw for l in seen.lines if l.what.startswith("ended process ")]
    return flags, ended


def claims(tw, name):
    rc, out = tw.sh("ls %s/life" % DIR)
    return sorted(int(m.group(1)) for m in re.finditer(r"^%s\.(\d+)$" % re.escape(name), out, re.M))


def life_of(tw, name):
    return {o["n"]: o["life"] for o in tw.state()["observers"]}.get(name)


def running_as(tw, words):
    """How many processes of the tower's program run with exactly these words."""
    rc, out = tw.sh("n=0; for p in /proc/[0-9]*; do c=$(tr '\\0' ' ' < $p/cmdline 2>/dev/null); case \"$c\" in \"/usr/local/bin/tower %s \"*) n=$((n+1));; esac; done; echo $n" % words)
    return int(out.strip() or "0")


def kill_and_wait(t, tw, name, times):
    for i in range(times):
        mark = tw.state()["logn"]
        tw.door("kill %s" % name)
        t.need(tw.wait(lambda: any(x[2] == name for x in tw.seen(mark).started), 10), "%s is started again after kill %d" % (name, i + 1), tw.status()[-300:])
        t.need(tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 10), "the tower is calm again after kill %d" % (i + 1), tw.status()[-300:])


def calm_again(t, tw, mark):
    t.expect(tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 15), "the tower is calm again and no work is halted", tw.status())


# ---------------------------------------------------------------- a claim taken away

@test
def claim_of_running_life_removed_L2(t):
    """T01 is ended four times, so that it lives life 5. Then the claim of that life, life/T01.5, is taken away, once (two levels). It must be found. T01 may be started again for it, but never with a life number it has already lived."""
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm", tw.status())
        kill_and_wait(t, tw, "T01", 4)
        life = life_of(tw, "T01")
        t.need(life == 5, "T01 lives life 5", life)
        mark = tw.state()["logn"]
        rc, out = tw.sh("rm %s/life/T01.5 && echo gone" % DIR)
        t.need(rc == 0 and "gone" in out, "the claim is taken away", out)
        found = tw.wait(lambda: of_processes(tw.seen(mark))[0], 5)
        time.sleep(2.0)
        seen = tw.seen(mark)
        flags, ended = of_processes(seen)
        again = [x for x in seen.started if x[2] == "T01"]
        t.note("flags: %s; ended: %s; started again: %s; claims now: %s" % (flags_text(seen)[:4], ended[:3], [x[0].raw for x in again][:3], claims(tw, "T01")))
        t.expect(found, "it is found ('processes changed') within five seconds", flags_text(seen)[:4])
        t.expect(len(again) <= 1, "T01 is started again once at the most", [x[0].raw for x in again][:3])
        now = life_of(tw, "T01")
        t.expect(now is not None and now != life and now > life, "T01 does not live life 5 a second time: its life is above it", now)
        calm_again(t, tw, mark)
        # A watcher that begins to watch T01 now must take it as it is.
        mark2 = tw.state()["logn"]
        tw.door("kill T0")
        t.need(tw.wait(lambda: any(x[2] == "T0" for x in tw.seen(mark2).started), 10), "T0, which watches T01, is started again", tw.status()[-300:])
        calm_again(t, tw, mark2)
        t.expect(not [x for x in tw.seen(mark2).started if x[2] == "T01"], "the new watcher does not start T01 again", [x[0].raw for x in tw.seen(mark2).started][:4])


@test
def every_claim_removed_L2(t):
    """T01 lives life 5, and every claim of T01 is taken away at once (two levels). It must be found, T01 started again once at the most, and its life never below what it was."""
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm", tw.status())
        kill_and_wait(t, tw, "T01", 4)
        life = life_of(tw, "T01")
        mark = tw.state()["logn"]
        rc, out = tw.sh("rm -f %s/life/T01.* && echo gone" % DIR)
        t.need(rc == 0 and "gone" in out, "the claims are taken away", out)
        found = tw.wait(lambda: of_processes(tw.seen(mark))[0], 5)
        time.sleep(2.5)
        seen = tw.seen(mark)
        again = [x for x in seen.started if x[2] == "T01"]
        lives = [int(m.group(1)) for x in again for m in [re.search(r"life (\d+)", x[0].raw)] if m]
        t.note("flags: %s; started again: %s; claims now: %s" % (flags_text(seen)[:4], [x[0].raw for x in again][:4], claims(tw, "T01")))
        t.expect(found, "it is found ('processes changed') within five seconds", flags_text(seen)[:4])
        t.expect(len(again) <= 1, "T01 is started again once at the most", [x[0].raw for x in again][:4])
        t.expect(all(l > life for l in lives), "no life number at or below the one it lived is given again", (life, lives))
        calm_again(t, tw, mark)


# ---------------------------------------------------------------- processes that are not the tower's

SECOND = r'''cd %s
%s
sh -c '/usr/local/bin/tower observer T01 LIFE >/dev/null 2>&1 &'
sleep 0.3
%s
''' % (DIR, G.MARK, G.MARK)


@test
def second_process_same_life_L2(t):
    """The tower's program started as observer T01 with the very life T01 lives, from a shell that ends at once, so that the process is handed to the container's first process (two levels). Its life is claimed, so it runs. Two processes under one name and life must be found, and one T01 must be left running."""
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm", tw.status())
        kill_and_wait(t, tw, "T01", 2)
        life = life_of(tw, "T01")
        mark = tw.state()["logn"]
        tw.sh(SECOND.replace("LIFE", str(life)), timeout=30)
        found = tw.wait(lambda: of_processes(tw.seen(mark))[0], 5)
        time.sleep(2.5)
        seen = tw.seen(mark)
        flags, ended = of_processes(seen)
        now = life_of(tw, "T01")
        count = running_as(tw, "observer T01 %s" % now)
        t.note("flags: %s; ended: %s; started again: %s; T01's life %s -> %s; processes as T01 now: %d" % (
            flags_text(seen)[:4], ended[:3], [x[0].raw for x in seen.started][:3], life, now, count))
        t.expect(found, "it is found ('processes changed') within five seconds", flags_text(seen)[:4])
        t.eq(count, 1, "how many processes run as T01 with its life now")
        t.eq(running_as(tw, "observer T01 %s" % life) if now != life else 1, 0 if now != life else 1, "processes left under the life that was doubled")
        calm_again(t, tw, mark)


HELD = r'''cd %s
%s
held=""
i=0
while [ $i -lt 400 ] && [ -z "$held" ]; do
  /usr/local/bin/tower observer T01 999 >/dev/null 2>&1 &
  p=$!
  kill -STOP $p 2>/dev/null
  if [ -d /proc/$p ] && grep -q "T (stopped)" /proc/$p/status 2>/dev/null; then
    c=$(tr '\0' ' ' < /proc/$p/cmdline 2>/dev/null)
    case "$c" in "/usr/local/bin/tower observer T01 999"*) held=$p;; *) kill -9 $p 2>/dev/null;; esac
  fi
  i=$((i+1))
done
echo "held: $held after $i tries"
sleep 3
if [ -n "$held" ] && [ -d /proc/$held ]; then echo "still there"; kill -9 $held; else echo "ended"; fi
%s
''' % (DIR, G.MARK, G.MARK)


@test
def held_by_hand_L2(t):
    """The tower's program started by hand as 'observer T01 999' and stopped before it can refuse itself, so that it stands in the list of processes (two levels). Life 999 of T01 has no claim: the process must be found and ended, and T01 left as it is."""
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm", tw.status())
        before = claims(tw, "T01")
        life = life_of(tw, "T01")
        mark = tw.state()["logn"]
        rc, out = tw.sh(HELD, timeout=60)
        m = re.search(r"held: (\d+) after", out)
        t.need(m, "a process started by hand is held before it has refused itself", out.strip()[-120:])
        seen = tw.seen(mark)
        flags, ended = of_processes(seen)
        t.note("the shell: %r; flags: %s; ended: %s" % (out.strip()[-60:], flags_text(seen)[:4], ended[:3]))
        t.expect("ended" in out and "still there" not in out, "the held process is ended within three seconds", out.strip()[-60:])
        t.expect(flags, "it is found ('processes changed')", flags_text(seen)[:4])
        t.expect(not [x for x in seen.started if x[2] == "T01"], "T01 is not started again", [x[0].raw for x in seen.started][:3])
        t.eq(life_of(tw, "T01"), life, "the life T01 lives")
        t.eq(claims(tw, "T01"), before, "T01's claims")
        calm_again(t, tw, mark)


@test
def refused_leaves_a_line_L2(t):
    """The tower's program started by hand as an observer, once (two levels). It is refused, and the tower's log must have a line for it."""
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm", tw.status())
        mark = tw.state()["logn"]
        rc, out = tw.sh("/usr/local/bin/tower observer T01 999; echo code $?")
        t.expect("started only by the tower itself" in out, "the start is refused", out.strip()[-160:])
        time.sleep(0.5)
        lines = [l.raw for l in tw.seen(mark).lines if "refused a process that was not started by the tower" in l.what]
        t.expect(lines and "observer T01 999" in lines[0], "the log has a line for the refused start, with its words", lines[:2])


# ---------------------------------------------------------------- the control

@test
def restarts_raise_nothing_L3(t):
    """The control, at three levels: five observers ended one after another, then every process at once, twice. Each is started again by the tower itself. Nothing is found among the processes, and no process is ended as not the tower's."""
    with t.tower(levels=3, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 15), "the tower is calm", tw.status())
        mark = tw.state()["logn"]
        for name in ["T01", "T0", "T011", "T2", "T120"]:
            kill_and_wait(t, tw, name, 1)
        for i in range(2):
            m = tw.state()["logn"]
            tw.door("killall")
            t.need(tw.wait(lambda: len(tw.seen(m).started) >= 30, 15), "the processes are started again after killall %d" % (i + 1), tw.status()[-300:])
            t.need(tw.wait(lambda: tw.calm() and not tw.seen(m).open_halts(), 20), "the tower is calm again after killall %d" % (i + 1), tw.status()[-300:])
            time.sleep(1.5)
        seen = tw.seen(mark)
        flags, ended = of_processes(seen)
        not_own = [x for x in ended if "which is past" not in x]
        t.note("processes ended as left over: %d; flags about processes: %d" % (len(ended) - len(not_own), len(flags)))
        t.expect(not flags, "no 'processes changed' is raised by the tower's own restarts", flags_text(seen)[:4])
        t.expect(not not_own, "no process is ended as not the tower's", not_own[:3])


if __name__ == "__main__":
    sys.exit(main("target_4.py: targeted review 4", shell=True))
