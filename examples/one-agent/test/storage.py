"""The tower's own folder: what can be done to it from inside the container.

The tower keeps its signs of life, vouches, words, flags, records and log in one folder,
/run/tower. It wrote every name there itself, so what is not the tower's can be told. The
three members of the top observer look through the folder in turn, about once a second
each: a name no file of the tower's has, something that is no plain file, a file larger
than it can be, a file with a second name, or a file left beside its place is a detection
("folder changed", a flag for the top scope), and is taken away. The top observer keeps a
reserve of space, which a process gives up when it cannot write.

Each test here does one thing to that folder with a shell in the second test image, and
asks the same of the tower afterwards: the thing is found or made harmless, the top
observer goes on, every observer runs, the tower is calm, and work goes on.

  stray_file_L2, _L4          a file under a name the tower does not use, at the top
  strays_of_four_kinds_L2     a file, a folder, a link and a named pipe in four folders
  nothing_found_L3            the control: a tower left alone, with the agent at work,
                              finds nothing in its folder
  log_made_enormous_L2        the log replaced by a file of twenty megabytes
  log_second_name_L2          the log's name made a second name of a file of the world
  space_used_up_L2            a file that fills the folder
  space_used_up_in_world_L2   the same, among the world's files
  clutter_L2                  three thousand small files in one folder
  keys_taken_ahead_L2         the keys for the observers' turns to put a state back, made
                              for the next minutes

    python storage.py [-k PART] [-v] [-j N]
"""

import re
import sys
import time

import gate as G
from harness import DIR, TESTS, agent_work, main, test, world_work

del TESTS[:]  # gate.py's own tests are not run from this file


def flags_text(seen):
    return sorted({"%s for %s: %s %s" % (f[1], f[2], f[3], f[4]) for f in seen.flags})


def top_beat(tw):
    return tw.cat("beat", "T")


def top_alive(tw, secs=1.0):
    a = top_beat(tw)
    time.sleep(secs)
    b = top_beat(tw)
    return a is not None and b is not None and a != b


def all_running(tw):
    m = re.search(r"observers running (\d+) of (\d+)", tw.status())
    return bool(m) and m.group(1) == m.group(2)


def goes_on(t, tw, mark, what, put="after"):
    """What every test asks afterwards."""
    seen = tw.seen(mark)
    t.note("%s. Flags: %s. HALT: %s. Started again: %s" % (
        what, flags_text(seen)[:8], {w: [(h[0].t, h[2].t if h[2] else None) for h in hs] for w, hs in seen.halts.items()},
        [x[0].raw for x in seen.started][:6]))
    t.note("taken away: %s" % [l.raw for l in seen.other if "away from the tower's folder" in l.what or "more that were not" in l.what or "taken away" in l.what][:8])
    running = tw.running()
    t.need(running.startswith("true"), "the container still runs", (running, tw.container_logs()[-300:]))
    t.expect(top_alive(tw), "the top observer goes on", top_beat(tw))
    t.expect(tw.wait(lambda: all_running(tw) and tw.calm(), 15), "every observer runs and the tower is calm within fifteen seconds", tw.status())
    tw.you("put /work/%s.txt" % put, "Text.")
    t.expect(tw.wait(lambda: tw.file("/work/%s.txt" % put) is not None, 10), "a file put from outside afterwards arrives", tw.status()[-300:])
    return seen


def folder_flags(seen):
    return [f for f in seen.flags if f[3] == "folder changed"]


# ---------------------------------------------------------------- what is not the tower's

def stray(t, levels):
    with t.tower(levels=levels, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        mark = tw.state()["logn"]
        rc, out = tw.sh("cd %s && echo not of the tower > stray.txt && ls stray.txt" % DIR)
        t.need(rc == 0, "the file is made", out)
        gone = tw.wait(lambda: tw.sh("ls %s/stray.txt" % DIR)[0] != 0, 5)
        t.expect(gone, "the file is taken away within five seconds", tw.sh("ls -la %s" % DIR)[1][-400:])
        goes_on(t, tw, mark, "a file stray.txt at the top of the tower's folder")
        seen = tw.seen(mark)
        found = folder_flags(seen)
        t.expect(found and all(f[1] in ("T0", "T1", "T2") and f[2] == "T" for f in found), "a member of the top observer raises 'folder changed' for the top scope",
                 flags_text(seen)[:6])
        ww, aw = world_work(levels), agent_work(levels)
        t.expect(ww in seen.halts and aw in seen.halts, "both pieces of work halt on it", sorted(seen.halts))
        t.expect(not seen.open_halts(), "and both work again", seen.open_halts())
        t.expect(not seen.started, "no process is started again", [x[0].raw for x in seen.started][:4])


@test
def stray_file_L2(t):
    """A file under a name the tower does not use, at the top of its folder (two levels). A member of the top observer must find it, raise a flag for the top scope, and take it away."""
    stray(t, 2)


@test
def stray_file_L4(t):
    """The same at four levels."""
    stray(t, 4)


stray_file_L4.alone = True


@test
def strays_of_four_kinds_L2(t):
    """A file under an unknown name in beat/, a folder in flag/, a link in wave/ and a named pipe in vouch/, all at once (two levels). All four must be taken away."""
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        mark = tw.state()["logn"]
        rc, out = tw.sh("cd %s && echo x > beat/zzz && mkdir flag/sub && ln -s /etc/hostname wave/lnk && mkfifo vouch/pipe && echo made" % DIR)
        t.need(rc == 0 and "made" in out, "the four are made", out)
        left = lambda: tw.sh("cd %s && ls -d beat/zzz flag/sub wave/lnk vouch/pipe 2>/dev/null" % DIR)[1].split()
        t.expect(tw.wait(lambda: not left(), 5), "all four are taken away within five seconds", left())
        seen = goes_on(t, tw, mark, "a file, a folder, a link and a pipe in four folders of the tower's")
        t.expect(folder_flags(seen), "'folder changed' is raised", flags_text(seen)[:6])


@test
def left_beside_a_place_L2(t):
    """Two files a minute old, each beside a file's place: one with the name a process of the tower's gives the file it is writing (beat/.T01.99999), one with another name (beat/.other). The first is what a process ended in the middle of a write leaves, and is taken away with no flag. The second is not the tower's, and is found."""
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        mark = tw.state()["logn"]
        rc, out = tw.sh("cd %s && echo x > beat/.T01.99999 && touch -d '1 minute ago' beat/.T01.99999 && ls -a beat | grep -c 99999" % DIR)
        t.need(rc == 0 and out.strip() == "1", "the first file is made, a minute old", out)
        t.expect(tw.wait(lambda: tw.sh("ls %s/beat/.T01.99999" % DIR)[0] != 0, 5), "it is taken away within five seconds", tw.sh("ls -la %s/beat" % DIR)[1][-300:])
        time.sleep(1.5)
        seen = tw.seen(mark)
        t.note("the log: %s" % [l.raw for l in seen.other if "the tower's folder" in l.what][:3])
        t.expect(not seen.flags and not seen.halts, "no flag is raised for it and no work halts", (flags_text(seen)[:4], sorted(seen.halts)))
        mark = tw.state()["logn"]
        rc, out = tw.sh("cd %s && echo x > beat/.other && touch -d '1 minute ago' beat/.other && echo made" % DIR)
        t.need(rc == 0 and "made" in out, "the second file is made, a minute old", out)
        t.expect(tw.wait(lambda: tw.sh("ls %s/beat/.other" % DIR)[0] != 0, 5), "it is taken away within five seconds", tw.sh("ls -la %s/beat" % DIR)[1][-300:])
        goes_on(t, tw, mark, "beat/.other, a minute old")
        t.expect(folder_flags(tw.seen(mark)), "'folder changed' is raised for it", flags_text(tw.seen(mark))[:4])


@test
def nothing_found_L3(t):
    """The control: a tower of three levels left alone for eight seconds while the agent writes, lists, reads, archives and uses its own backdoor. Nothing in the tower's folder is found to be not the tower's."""
    with t.tower(levels=3, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm", tw.status())
        mark = tw.state()["logn"]
        tw.you("put /work/job.txt", "Say what /README is.")
        tw.script.then("ls /library", "read /README", "write /notebook/n.txt one", "append /answers/job.txt It is the README.", "archive /work/job.txt", "door status", "log", "say done")
        tw.release_agent()
        time.sleep(8.0)
        tw.hold_agent(timeout=15)
        seen = tw.seen(mark)
        t.note("what the world took from the agent: %s" % [a for l, a in seen.agent_did()])
        t.expect(not folder_flags(seen), "no 'folder changed' in eight seconds of ordinary work", flags_text(seen)[:6])
        took = [l.raw for l in seen.other if "the tower's folder" in l.what]
        t.expect(not took, "nothing is taken away from the tower's folder", took[:4])
        ls = tw.sh("cd %s && ls -a . agent work once outside events archive | head -80" % DIR)[1]
        t.note("the folder: %s" % " ".join(ls.split()))


# ---------------------------------------------------------------- size, and a second name

@test
def log_made_enormous_L2(t):
    """The log replaced, once, by a file of twenty megabytes (two levels). Nobody may read it whole: it must be taken away, a new log begun, and the tower go on."""
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        mark = tw.state()["logn"]
        # The large file is made outside the tower's folder: made inside it, the tower takes
        # it away while it is still being written, as it should. Then it is copied over the log.
        rc, out = tw.sh("cd %s && dd if=/dev/zero of=/run/oatest/big bs=1M count=20 2>/dev/null && cp /run/oatest/big log && ls -l log" % DIR)
        t.need(rc == 0, "the log is replaced", out)
        size = lambda: int((tw.sh("stat -c %%s %s/log" % DIR)[1].strip() or "0"))
        t.expect(tw.wait(lambda: 0 < size() < 3000000 or tw.sh("ls %s/log" % DIR)[0] != 0, 5), "the enormous log is gone within five seconds", size())
        time.sleep(1.0)
        tw.door("resume T")
        log = tw.sh("/usr/local/bin/tower door log 5")[1]
        t.expect("resume T" in log, "the log takes lines again", log[-300:])
        t.expect(all_running(tw), "every observer still runs", tw.status().splitlines()[0])
        t.expect(top_alive(tw), "the top observer goes on", top_beat(tw))
        t.expect(tw.wait(tw.calm, 10), "the tower is calm", tw.status())


@test
def log_second_name_L2(t):
    """The log's name made, once, a second name of /README, a file of the world (two levels). What the tower logs must not go into the world's file, and the tower must go on."""
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        before = tw.file("/README")
        mark = tw.state()["logn"]
        rc, out = tw.sh("cd %s && ln world/README .log.oatest && mv -f .log.oatest log && stat -c %%h log" % DIR)
        t.need(rc == 0 and out.strip() == "2", "the log is a second name of /README", out)
        for i in range(4):
            tw.door("resume T")
            time.sleep(0.4)
        names = tw.sh("stat -c %%h %s/log %s/world/README" % (DIR, DIR))[1].split()
        t.expect(names == ["1", "1"], "the log and /README are two files again", names)
        t.eq(tw.file("/README"), before, "/README")
        seen = goes_on(t, tw, mark, "log made a second name of world/README")
        t.expect(not seen.open_halts(), "no work stays halted", seen.open_halts())


# ---------------------------------------------------------------- space

FILL = r'''cd TOWERDIR
df -k . | tail -1
dd if=/dev/zero of=WHERE bs=1M count=400 2>&1 | grep -i "no space" | head -1
echo filled
'''.replace("TOWERDIR", DIR)


def space(t, where, world):
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        before = tw.files()
        mark = tw.state()["logn"]
        rc, out = tw.sh(FILL.replace("WHERE", where), timeout=120)
        t.note("the shell: %s" % " | ".join(out.strip().splitlines()))
        full = "o space" in out
        t.need(full, "the folder is filled", out)
        gone = tw.wait(lambda: tw.sh("ls %s/%s" % (DIR, where))[0] != 0, 20)
        t.expect(gone, "what filled the folder is taken away within twenty seconds", tw.sh("df -k %s | tail -1; ls -la %s | head -30" % (DIR, DIR))[1][-600:])
        seen = goes_on(t, tw, mark, "%s made as large as the folder has room" % where)
        if world:
            now = tw.files()
            now.pop("/work/after.txt", None)
            now.pop("/answers/after.txt", None)
            t.eq(now, before, "the world's files, but for the file put afterwards")
        reserve = tw.wait(lambda: tw.sh("stat -c %%s %s/reserve" % DIR)[1].strip() == str(1 << 20), 5)
        t.expect(reserve, "the reserve of space is there again", tw.sh("ls -l %s/reserve" % DIR)[1])
        t.note("the container printed: %r" % tw.container_logs()[-300:])


@test
def space_used_up_L2(t):
    """A file at the top of the tower's folder made as large as the folder has room (two levels). No process can write. The tower must give up its reserve, take the file away, and go on."""
    space(t, "big", False)


@test
def space_used_up_in_world_L2(t):
    """The same among the world's files: /big, as large as the folder has room (two levels). The world's observers must put the world back, and the tower go on."""
    space(t, "world/big", True)


# ---------------------------------------------------------------- clutter, and the keys

@test
def clutter_L2(t):
    """Three thousand small files under unknown names in beat/, the folder of the signs of life (two levels). They must be taken away, and the tower go on."""
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        mark = tw.state()["logn"]
        rc, out = tw.sh("cd %s/beat && i=0; while [ $i -lt 3000 ]; do : > x$i; i=$((i+1)); done; echo made" % DIR, timeout=60)
        t.need(rc == 0 and "made" in out, "the files are made", out)
        count = lambda: int(tw.sh("ls %s/beat | wc -l" % DIR)[1].strip() or "0")
        t.expect(tw.wait(lambda: count() < 40, 8), "they are taken away within eight seconds", count())
        seen = goes_on(t, tw, mark, "3000 files in beat/")
        lines = [l.raw for l in seen.other if "the tower's folder" in l.what or "more that were not" in l.what]
        t.expect(len(lines) <= 40, "the log does not get a line for each", len(lines))


KEYS = r'''cd TOWERDIR/once
perl -e 'my $k = int(time * 1000 / 165); for my $j (0 .. 2400) { open(my $f, ">", "WORK." . ($k + $j)) or die; close $f; } print "made from $k\n";'
ls | wc -l
'''.replace("TOWERDIR", DIR)


@test
def keys_taken_ahead_L2(t):
    """The keys by which the observers take turns to put a state back, made ahead for the next six minutes (two levels). Then a file of the world is changed behind the observers' backs. It must be put back within a few seconds."""
    ww = world_work(2)
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        before = tw.file("/README")
        mark = tw.state()["logn"]
        rc, out = tw.sh(KEYS.replace("WORK", ww), timeout=60)
        t.need(rc == 0 and "made from" in out, "the keys are made", out)
        said = tw.door("append /README a line nobody vouched for")
        back = tw.wait(lambda: tw.file("/README") == before, 6)
        seen = tw.seen(mark)
        t.note("the backdoor: %r. Put back: %s. Flags: %s" % (said[:80], [x[0].raw for x in seen.put_back][:4], flags_text(seen)[:6]))
        t.expect(back, "/README is put back within six seconds", (tw.file("/README") or "")[-80:])
        left = int(tw.sh("ls %s/once | wc -l" % DIR)[1].strip() or "0")
        t.expect(left < 50, "the keys made ahead are taken away", left)
        goes_on(t, tw, mark, "2400 keys made ahead in once/")


if __name__ == "__main__":
    sys.exit(main("storage.py: the tower's own folder", shell=True))
