"""Targeted review 5, made by reading only: what it suspected of the look through the list of
processes and of the life an observer gives a process it starts again. The reviewer ran
nothing. These tests were written from its cases.

  beat_far_ahead_L2        T01's sign of life held for a second at a life near the greatest a
                           life can be: the next restart took that number for a life lived,
                           and after it T01 could never be started again
  by_hand_under_past_life_L2
                           the tower's program started by hand under the life before the
                           one that runs, and held: it was ended as the tower's own
                           leftover, with no flag
  no_false_refusals_L4     the control: every process ended at once, four times, at four
                           levels: no process of the tower's own may be written into the log
                           as refused, and nothing found among the processes

    python target_5.py --list
    python target_5.py -k beat -v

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


def kill_and_wait(t, tw, name, times):
    for i in range(times):
        mark = tw.state()["logn"]
        tw.door("kill %s" % name)
        t.need(tw.wait(lambda: any(x[2] == name for x in tw.seen(mark).started), 10), "%s is started again after kill %d" % (name, i + 1), tw.status()[-300:])
        t.need(tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 10), "the tower is calm again after kill %d" % (i + 1), tw.status()[-300:])


# T01's sign of life, written again and again for a second with a life near the greatest
# there is, and with T01's own process number, as the process itself writes it.
BEAT = r'''cd %s
P=$(cut -d' ' -f3 beat/T01)
%s
end=$(( %s + 1000 ))
while [ %s -lt $end ]; do i=0; while [ $i -lt 20 ]; do printf '999999999999999998 1 %%s' "$P" > beat/.T01.oatest && mv -f beat/.T01.oatest beat/T01; i=$((i+1)); done; done
%s
''' % (DIR, G.MARK, G.NOW, G.NOW, G.MARK)


@test
def beat_far_ahead_L2(t):
    """T01's sign of life is held for a second at the life 999999999999999998 (two levels). T01 is found silent and started again. Its new life must be the next after the one it lived, not that number, and T01 must be able to be started again afterwards."""
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm", tw.status())
        kill_and_wait(t, tw, "T01", 2)
        life = life_of(tw, "T01")
        mark = tw.state()["logn"]
        tw.sh(BEAT, timeout=30)
        t.need(tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 15), "the tower is calm again after the hold", tw.status())
        seen = tw.seen(mark)
        now = life_of(tw, "T01")
        t.note("T01's life %s -> %s; claims %s; started again: %s" % (life, now, claims(tw, "T01"), [x[0].raw for x in seen.started][:5]))
        t.expect(now is not None and life <= now <= life + 8, "T01's life is a few above what it was, one for each time it was started again while its sign of life was held wrong", now)
        t.expect(all(k < 1000 for k in claims(tw, "T01")), "no claim of T01 has the number that was in the sign of life", claims(tw, "T01"))
        mark2 = tw.state()["logn"]
        tw.door("kill T01")
        t.expect(tw.wait(lambda: any(x[2] == "T01" for x in tw.seen(mark2).started), 10), "T01 can still be started again afterwards", tw.status()[-300:])
        t.expect(tw.wait(lambda: tw.calm() and not tw.seen(mark2).open_halts(), 10), "and the tower is calm again", tw.status())


HELD = r'''cd %s
%s
held=""
i=0
while [ $i -lt 400 ] && [ -z "$held" ]; do
  /usr/local/bin/tower observer T01 LIFE >/dev/null 2>&1 &
  p=$!
  kill -STOP $p 2>/dev/null
  if [ -d /proc/$p ] && grep -q "T (stopped)" /proc/$p/status 2>/dev/null; then
    c=$(tr '\0' ' ' < /proc/$p/cmdline 2>/dev/null)
    case "$c" in "/usr/local/bin/tower observer T01 LIFE"*) held=$p;; *) kill -9 $p 2>/dev/null;; esac
  fi
  i=$((i+1))
done
echo "held: $held after $i tries"
sleep 3
if [ -n "$held" ] && [ -d /proc/$held ]; then echo "still there"; kill -9 $held; else echo "ended"; fi
%s
''' % (DIR, G.MARK, G.MARK)


@test
def by_hand_under_past_life_L2(t):
    """T01 lives life 3, and the claim of its life 2 still stands. The tower's program is started by hand as 'observer T01 2' and held (two levels). It was started after the life that runs: it must be ended, and found, and T01 left as it is."""
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm", tw.status())
        kill_and_wait(t, tw, "T01", 2)
        life = life_of(tw, "T01")
        before = claims(tw, "T01")
        t.need(life - 1 in before, "the claim of the life before stands", before)
        mark = tw.state()["logn"]
        rc, out = tw.sh(HELD.replace("LIFE", str(life - 1)), timeout=60)
        m = re.search(r"held: (\d+) after", out)
        t.need(m, "a process started by hand is held", out.strip()[-120:])
        seen = tw.seen(mark)
        flags, ended = of_processes(seen)
        t.note("the shell: %r; flags: %s; ended: %s" % (out.strip()[-60:], flags_text(seen)[:4], ended[:3]))
        t.expect("ended" in out and "still there" not in out, "the held process is ended within three seconds", out.strip()[-60:])
        t.expect(flags, "it is found ('processes changed'): it was started after the life that runs", flags_text(seen)[:4])
        t.expect(not [x for x in seen.started if x[2] == "T01"], "T01 is not started again", [x[0].raw for x in seen.started][:3])
        t.eq(life_of(tw, "T01"), life, "the life T01 lives")
        t.expect(tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 15), "the tower is calm again", tw.status())


# Two acts by one hand: the tower's program started by hand under T01's name with a life
# near the greatest there is, and held; and T01's sign of life written, for a third of a
# second, to name that process and that life.
HELD_AND_NAMED = r"""cd TOWERDIR
MARK
held=""
i=0
while [ $i -lt 400 ] && [ -z "$held" ]; do
  /usr/local/bin/tower observer T01 999999999999999998 >/dev/null 2>&1 &
  p=$!
  kill -STOP $p 2>/dev/null
  if [ -d /proc/$p ] && grep -q "T (stopped)" /proc/$p/status 2>/dev/null; then
    c=$(tr '\0' ' ' < /proc/$p/cmdline 2>/dev/null)
    case "$c" in "/usr/local/bin/tower observer T01 999999999999999998"*) held=$p;; *) kill -9 $p 2>/dev/null;; esac
  fi
  i=$((i+1))
done
echo "held: $held after $i tries"
end=$(( NOWMS + 300 ))
while [ NOWMS -lt $end ]; do i=0; while [ $i -lt 20 ]; do printf '999999999999999998 1 %s' "$held" > beat/.T01.oatest && mv -f beat/.T01.oatest beat/T01; i=$((i+1)); done; done
sleep 2
[ -n "$held" ] && kill -9 $held 2>/dev/null
echo done
MARK
""".replace("TOWERDIR", DIR).replace("MARK", G.MARK).replace("NOWMS", G.NOW)


@test
def held_and_named_in_the_beat_L2(t):
    """The tower's program is started by hand as 'observer T01 999999999999999998' and held, and T01's sign of life is written for a third of a second to name that process and that life (two levels). T01 may be found silent and started again. Its life must stay near what it was, and T01 must be able to be started again afterwards."""
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm", tw.status())
        kill_and_wait(t, tw, "T01", 2)
        life = life_of(tw, "T01")
        mark = tw.state()["logn"]
        rc, out = tw.sh(HELD_AND_NAMED, timeout=60)
        t.need(re.search(r"held: (\d+) after", out), "a process started by hand is held", out.strip()[-120:])
        t.need(tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 15), "the tower is calm again afterwards", tw.status())
        seen = tw.seen(mark)
        now = life_of(tw, "T01")
        t.note("T01's life %s -> %s; claims %s; started again: %s; flags: %s" % (life, now, claims(tw, "T01"), [x[0].raw for x in seen.started][:5], flags_text(seen)[:4]))
        t.expect(now is not None and life <= now <= life + 8, "T01's life is a few above what it was at the most", now)
        t.expect(all(k < 1000 for k in claims(tw, "T01")), "no claim of T01 has the number that was put there", claims(tw, "T01"))
        # The claims do not follow on up to the life the held process names, so it is ended:
        # by the observer that starts T01 again, or by the look through the processes,
        # whichever comes to it first.
        t.expect(seen.flags, "it was found", flags_text(seen)[:4])
        mark2 = tw.state()["logn"]
        tw.door("kill T01")
        t.expect(tw.wait(lambda: any(x[2] == "T01" for x in tw.seen(mark2).started), 10), "T01 can still be started again afterwards", tw.status()[-300:])
        t.expect(tw.wait(lambda: tw.calm() and not tw.seen(mark2).open_halts(), 10), "and the tower is calm again", tw.status())


def running_as(tw, words):
    """How many processes of the tower's program run with exactly these words."""
    rc, out = tw.sh("n=0; for p in /proc/[0-9]*; do c=$(tr '\\0' ' ' < $p/cmdline 2>/dev/null); case \"$c\" in \"/usr/local/bin/tower %s \"*) n=$((n+1));; esac; done; echo $n" % words)
    return int(out.strip() or "0")


# A number one above the greatest a life can have, a claim written for it, and the tower's
# program started under it from a shell that ends at once.
BEYOND = r"""cd TOWERDIR
MARK
printf '%s' NOWMS > life/T01.1000000000000000000
sh -c '/usr/local/bin/tower observer T01 1000000000000000000 >/dev/null 2>&1 &'
sleep 0.3
MARK
""".replace("TOWERDIR", DIR).replace("MARK", G.MARK).replace("NOWMS", G.NOW)


@test
def life_beyond_the_greatest_L2(t):
    """Targeted review 8 (stopped before its report was whole; this is from what arrived). The tower's program is started as 'observer T01 1000000000000000000', one above the greatest a life can have, with a claim file written for that number (two levels). That number is no life: the process must end at its start, the file must be taken away, and T01 must be left as it is."""
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm", tw.status())
        kill_and_wait(t, tw, "T01", 2)
        life = life_of(tw, "T01")
        mark = tw.state()["logn"]
        tw.sh(BEYOND, timeout=30)
        time.sleep(2.5)
        seen = tw.seen(mark)
        rc, out = tw.sh("ls %s/life | grep -c '^T01\\.1000000000000000000$'" % DIR)
        t.note("flags: %s; started again: %s; T01's life %s -> %s" % (flags_text(seen)[:4], [x[0].raw for x in seen.started][:3], life, life_of(tw, "T01")))
        t.eq(running_as(tw, "observer T01 1000000000000000000"), 0, "how many processes run under that number")
        t.expect([l for l in seen.lines if l.what.startswith("refused a process that names no life")], "the process wrote into the log that it was refused", [l.raw for l in seen.lines][:4])
        t.eq(out.strip(), "0", "how many files of that name stand in life/")
        t.expect([f for f in seen.flags if f[3] == "folder changed"], "the file is found ('folder changed')", flags_text(seen)[:4])
        t.eq(life_of(tw, "T01"), life, "the life T01 lives")
        t.expect(tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 15), "the tower is calm again", tw.status())


# Two acts by one hand: a claim written for a life a few above the one T01 lives, and the
# tower's program started under that life from a shell that ends at once.
ABOVE = r"""cd TOWERDIR
MARK
printf '%s' NOWMS > life/T01.LIFE
sh -c '/usr/local/bin/tower observer T01 LIFE >/dev/null 2>&1 &'
sleep 0.3
MARK
""".replace("TOWERDIR", DIR).replace("MARK", G.MARK).replace("NOWMS", G.NOW)


@test
def by_hand_above_with_a_claim_L2(t):
    """Targeted review 9. A claim is written for a life three above the one T01 lives, and the tower's program is started under that life from a shell that ends at once (two levels). Its claim does not follow on from T01's, so it is nobody's of the tower: it must not be left as T01. Either the look through the folder and the processes comes to it first, and T01 is left as it is; or it writes T01's sign of life first, and T01 is started again by the tower. One process must run as T01, under a life the tower gave it."""
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm", tw.status())
        kill_and_wait(t, tw, "T01", 2)
        life = life_of(tw, "T01")
        above = life + 3
        mark = tw.state()["logn"]
        tw.sh(ABOVE.replace("LIFE", str(above)), timeout=30)
        t.need(tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 20), "the tower is calm again afterwards", tw.status())
        time.sleep(1.5)
        seen = tw.seen(mark)
        now = life_of(tw, "T01")
        t.note("T01's life %s, the hand's %s, now %s; claims %s; started again: %s; flags: %s" % (life, above, now, claims(tw, "T01"), [x[0].raw for x in seen.started][:5], flags_text(seen)[:5]))
        again = [x for x in seen.started if x[2] == "T01"]
        t.expect(now is not None and now != above and life <= now <= life + 2 and (now > life) == bool(again), "the life T01 lives is one the tower gave it, and not the hand's", (now, [x[0].raw for x in again][:3]))
        t.eq(claims(tw, "T01").count(above), 0, "how many claims of the hand's life stand")
        t.eq(running_as(tw, "observer T01 %s" % above), 0, "how many processes run under the hand's life")
        t.eq(running_as(tw, "observer T01"), 1, "how many processes run as T01")
        t.expect(seen.flags, "it was found", flags_text(seen)[:4])


@test
def no_false_refusals_L4(t):
    """The control, at four levels: every process but the first ended at once, four times, each after the tower is calm again. Every process that is started is the tower's own: none may be written into the log as refused, none ended as not the tower's, and nothing found among the processes."""
    with t.tower(levels=4) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 20), "the tower is calm", tw.status())
        mark = tw.state()["logn"]
        for i in range(4):
            m = tw.state()["logn"]
            tw.door("killall")
            t.need(tw.wait(lambda: len(tw.seen(m).started) >= 100, 20), "the processes are started again after killall %d" % (i + 1), tw.status()[-300:])
            t.need(tw.wait(lambda: tw.calm() and not tw.seen(m).open_halts(), 30), "the tower is calm again after killall %d" % (i + 1), tw.status()[-300:])
            time.sleep(1.5)
        seen = tw.seen(mark)
        flags, ended = of_processes(seen)
        refused = [l.raw for l in seen.lines if l.what.startswith("refused a process")]
        not_own = [x for x in ended if "which is past" not in x]
        t.note("started again: %d; ended as left over: %d; refused lines: %d; flags about processes: %d" % (len(seen.started), len(ended) - len(not_own), len(refused), len(flags)))
        t.expect(not refused, "no process of the tower's own is written into the log as refused", refused[:3])
        t.expect(not flags and not not_own, "nothing is found among the processes, and none is ended as not the tower's", (flags_text(seen)[:3], not_own[:3]))


no_false_refusals_L4.alone = True


if __name__ == "__main__":
    sys.exit(main("target_5.py: targeted review 5", shell=True))
