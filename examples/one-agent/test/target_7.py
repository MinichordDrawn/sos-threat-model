"""Targeted review 16, made by reading only, of the mending after the twelfth full review.
The reviewer ran nothing. These tests were written from what it suspected.

  old_name_linked_L2       `ln -f rec/T0 rec/T0.old`: one file under a record's name and its
                           `.old` name. It was called "moved by hand" at every look, for
                           good. It must be found once, and the record must stay
  own_name_linked_from_old_L2
                           (targeted review 17) the other way round, `ln -f rec/T0.old
                           rec/T0`: both names were taken away. The file set aside must stay
  other_file_under_both_names_L2
                           (targeted review 18) the record of T1 put under both of T0's
                           names: both must be taken away, and T1's record left as it is
  old_name_linked_just_after_set_aside_L2, name_begun_as_second_name_L2
                           (targeted review 19) the tower's own new record given its
                           `.old` name in the moment after a setting aside; and a file of
                           the world given the name of a transcript that is not there yet
  keys_flooded_L2          a hundred thousand names of the tower's own form in once/ (keys
                           for a time long past): the look read them all at once, and wrote
                           a line into the log for each one it took away
  world_folders_flooded_L2 thirty thousand empty folders made in the world: a put-back went
                           into every one of them without counting it
  world_past_its_limit_L2  the control: an honest world that holds more files than the limit
                           of two hundred, because an answer to an email is taken however
                           full the world is. Nothing may be found wrong in it

    python target_7.py --list
    python target_7.py -k world -v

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


def goes_on(t, tw, steps, levels=2):
    ww, aw = world_work(levels), agent_work(levels)
    tw.you("put /work/after.txt", "Text after the fault.")
    tw.script.then("say after the fault")
    tw.release_agent()
    moved = tw.wait(lambda: (lambda s: s[ww] > steps[ww] and s[aw] > steps[aw])(tw.steps()), 30)
    t.expect(moved, "both pieces of work take a step afterwards", tw.status()[-600:])


@test
def old_name_linked_L2(t):
    """The record of T0 given its own `.old` name as a second name, once, with `ln -f rec/T0 rec/T0.old` (two levels). The file must stay under its own name with what it held, the other name must be taken away, and it must be found once and not at every look."""
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        steps = tw.steps()
        rc, first = tw.sh("head -c 60 %s/rec/T0" % DIR)
        mark = tw.state()["logn"]
        tw.sh(once("ln -f rec/T0 rec/T0.old; echo done"))
        t.expect(tw.wait(lambda: [f for f in tw.seen(mark).flags if f[3] == "folder changed"], 10), "it is found ('folder changed')", tw.status()[-300:])
        t.need(tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 20), "the tower is calm again", tw.status())
        mark2 = tw.state()["logn"]
        time.sleep(4.0)
        later = [f for f in tw.seen(mark2).flags if f[3] == "folder changed"]
        rc, now = tw.sh("head -c 60 %s/rec/T0; echo; ls %s/rec | grep -c '^T0.old$'" % (DIR, DIR))
        seen = tw.seen(mark)
        found = [l.raw for l in seen.lines if l.what.startswith("found in the tower's folder")]
        t.note("found: %s; flags in the four seconds after it was calm: %d" % (found[:4], len(later)))
        t.expect(now.startswith(first), "the record of T0 begins as it did", (first, now[:60]))
        t.eq(now.strip().splitlines()[-1], "0", "how many files stand under rec/T0.old")
        t.eq(len(later), 0, "how many times it is found again once the tower is calm")
        goes_on(t, tw, steps)


@test
def own_name_linked_from_old_L2(t):
    """Targeted review 17. The other way round: once the tower has set the record of T0 aside itself, `ln -f rec/T0.old rec/T0` makes the record's own name a second name of the file set aside (two levels). The file set aside must stay, with what it held; the record's own name of it is taken away and a new record begun; and it must be found once."""
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        steps = tw.steps()
        t.need(tw.wait(lambda: tw.sh("ls %s/rec | grep -c '^T0.old$'" % DIR)[1].strip() == "1", 300, 2.0), "the tower has set rec/T0 aside once itself", "")
        time.sleep(3.0)
        rc, first = tw.sh("head -c 60 %s/rec/T0.old; echo; wc -c < %s/rec/T0.old" % (DIR, DIR))
        mark = tw.state()["logn"]
        tw.sh(once("ln -f rec/T0.old rec/T0; echo done"))
        t.expect(tw.wait(lambda: [f for f in tw.seen(mark).flags if f[3] == "folder changed"], 10), "it is found ('folder changed')", tw.status()[-300:])
        t.need(tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 20), "the tower is calm again", tw.status())
        mark2 = tw.state()["logn"]
        time.sleep(4.0)
        later = [f for f in tw.seen(mark2).flags if f[3] == "folder changed"]
        rc, now = tw.sh("head -c 60 %s/rec/T0.old; echo; wc -c < %s/rec/T0.old; wc -c < %s/rec/T0" % (DIR, DIR, DIR))
        found = [l.raw for l in tw.seen(mark).lines if l.what.startswith("found in the tower's folder")]
        t.note("found: %s; rec/T0.old before: %r; after, with the length of the new rec/T0 last: %r" % (found[:4], first.strip()[-80:], now.strip()[-90:]))
        t.eq(now.strip().splitlines()[:2], first.strip().splitlines()[:2], "how the file set aside begins, and its length")
        t.expect(int(now.strip().splitlines()[-1]) < 100000, "a new record of T0 was begun", now.strip().splitlines()[-1])
        t.eq(len(later), 0, "how many times it is found again once the tower is calm")
        goes_on(t, tw, steps)


@test
def other_file_under_both_names_L2(t):
    """Targeted review 18. Another file of the tower's, the record of T1, put under both the record of T0's name and its `.old` name (two levels). Neither name of it is T0's: both must be taken away, the record of T1 must stay as it is, a new record of T0 must be begun that is not T1's file, and it must not be found again and again."""
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        steps = tw.steps()
        time.sleep(2.0)
        rc, first = tw.sh("head -c 60 %s/rec/T1" % DIR)
        mark = tw.state()["logn"]
        tw.sh(once("ln -f rec/T1 rec/T0; ln -f rec/T1 rec/T0.old; echo done"))
        t.expect(tw.wait(lambda: [f for f in tw.seen(mark).flags if f[3] == "folder changed"], 10), "it is found ('folder changed')", tw.status()[-300:])
        t.need(tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 20), "the tower is calm again", tw.status())
        mark2 = tw.state()["logn"]
        time.sleep(4.0)
        later = [f for f in tw.seen(mark2).flags if f[3] == "folder changed"]
        rc, now = tw.sh("head -c 60 %s/rec/T1" % DIR)
        rc, stats = tw.sh("cd %s/rec && stat -c '%%i %%h' T1; stat -c '%%i %%h' T0; ls | grep -c '^T0.old$'" % DIR)
        lines = ["-"] + stats.strip().splitlines()
        found = [l.raw for l in tw.seen(mark).lines if l.what.startswith("found in the tower's folder")]
        t.note("found: %s; T1 and T0 as inode and number of names: %s; flags after calm: %d" % (found[:4], lines[1:3], len(later)))
        t.expect(now.startswith(first), "the record of T1 begins as it did", (first, now[:60]))
        t.expect(len(lines) >= 4 and lines[1].split()[1] == "1" and lines[2].split()[1] == "1" and lines[1].split()[0] != lines[2].split()[0], "the records of T0 and T1 are two files, each with one name", lines[1:3])
        t.eq(lines[-1], "0", "how many files stand under rec/T0.old")
        t.eq(len(later), 0, "how many times it is found again once the tower is calm")
        goes_on(t, tw, steps)


JUST_AFTER = r"""cd TOWERDIR
MARK
i=0
while [ ! -e rec/T0.old ] && [ $i -lt 6000 ]; do sleep 0.05; i=$((i+1)); done
# The new record is there with T0's next line, a cycle later at the most.
j=0
while [ ! -e rec/T0 ] && [ $j -lt 500 ]; do sleep 0.01; j=$((j+1)); done
ln -f rec/T0 rec/T0.old
echo "linked: $(stat -c %i rec/T0)"
MARK
""".replace("TOWERDIR", DIR).replace("MARK", G.MARK)


@test
def old_name_linked_just_after_set_aside_L2(t):
    """Targeted review 19. The tower sets the record of T0 aside, and in the same moment `ln -f rec/T0 rec/T0.old` makes the `.old` name a second name of the NEW record (two levels). The observers that have not looked since the setting aside hold neither name for that file. It is the tower's own all the same: it must stay under its name and go on growing, and only the `.old` name is taken away."""
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        steps = tw.steps()
        mark = tw.state()["logn"]
        rc, out = tw.sh(JUST_AFTER, timeout=320)
        linked = out.strip().split("linked: ")[-1].split()[0] if "linked: " in out else ""
        t.need(linked.isdigit(), "the link is made just after the tower set rec/T0 aside", out.strip()[-120:])
        t.expect(tw.wait(lambda: [f for f in tw.seen(mark).flags if f[3] == "folder changed"], 10), "it is found ('folder changed')", tw.status()[-300:])
        t.need(tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 20), "the tower is calm again", tw.status())
        time.sleep(3.0)
        rc, now = tw.sh("cd %s/rec && stat -c '%%i %%h %%s' T0; ls | grep -c '^T0.old$'" % DIR)
        lines = now.strip().splitlines()
        found = [l.raw for l in tw.seen(mark).lines if l.what.startswith("found in the tower's folder")]
        t.note("found: %s; rec/T0 was inode %s; now inode, names and length: %s" % (found[:4], linked, lines[:1]))
        t.expect(lines and lines[0].split()[0] == linked, "the record of T0 is the same file as when the link was made", (linked, lines[:1]))
        t.expect(lines and lines[0].split()[1] == "1" and int(lines[0].split()[2]) > 5000, "it has one name, and has gone on growing", lines[:1])
        t.eq(lines[-1], "0", "how many files stand under rec/T0.old")
        goes_on(t, tw, steps)


@test
def name_begun_as_second_name_L2(t):
    """Targeted review 19. In a tower whose agent has taken no turn yet there is no transcript. A file of the world is given the transcript's name as a second name (two levels, no language model). The tower makes no file with two names: the name must be taken away, with a detection, and the world's file left as it is."""
    with t.tower(levels=2, shell=True, stand=None) as tw:
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        rc, there = tw.sh("ls %s/agent | grep -c '^transcript$'" % DIR)
        t.need(there.strip() == "0", "there is no transcript yet", there.strip())
        # Every member of the top observer has looked, and holds no transcript.
        time.sleep(3.0)
        mark = tw.state()["logn"]
        rc, out = tw.sh(once("f=$(find world -type f | head -1); cksum < \"$f\"; ln \"$f\" agent/transcript && echo \"file: $f\""))
        world_file = out.strip().split("file: ")[-1].split()[0] if "file: " in out else ""
        t.need(world_file, "a file of the world is given the transcript's name", out.strip()[-160:])
        t.expect(tw.wait(lambda: tw.seen(mark).flags, 10), "it is found", tw.status()[-300:])
        t.expect(tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 20), "the tower is calm again", tw.status())
        rc, now = tw.sh("cd %s && cksum < %s; stat -c '%%h' %s; stat -c '%%h' agent/transcript 2>/dev/null || echo none" % (DIR, world_file, world_file))
        lines = now.strip().splitlines()
        found = [l.raw for l in tw.seen(mark).lines if l.what.startswith("found in the tower's folder")]
        t.note("found: %s; flags: %s; the world's file now, its number of names, and the names of a transcript if one was begun since: %s" % (found[:3], flags_text(tw.seen(mark))[:4], lines))
        t.expect(len(lines) == 3 and lines[1] == "1", "the world's file has one name again", lines)
        t.expect(lines and lines[0] in out, "the world's file holds what it held", (out.strip()[-80:], lines[:1]))
        t.expect(lines and lines[-1] in ("none", "1"), "no transcript stands there, or one the agent has begun since, which is its own file", lines[-1:])


KEYS = r'''perl -e 'for my $i (1..NUM) { open(my $f, ">", "once/WORK.$i") or die "at $i: $!"; close $f } print "made NUM\n"' '''


@test
def keys_flooded_L2(t):
    """A hundred thousand keys for a time long past made in once/, under the name of the world's work, by one shell command (two levels). They are of the tower's own form, and of no more use: they must be taken away, without the top observer's members being started again and again, and without a line in the log for each."""
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        steps = tw.steps()
        mark = tw.state()["logn"]
        rc, out = tw.sh(once(KEYS.replace("NUM", "100000").replace("WORK", world_work(2))), timeout=300)
        left, counts = None, []
        end = time.time() + 90
        while time.time() < end:
            rc, c = tw.sh("ls -f %s/once | wc -l" % DIR)
            try:
                left = int(c.strip())
            except ValueError:
                left = None
            counts.append(left)
            if left is not None and left < 50:
                break
            time.sleep(3.0)
        seen = tw.seen(mark)
        started = [x[2] for x in seen.started]
        took = [l for l in seen.lines if l.what.startswith("took ") and "away from the tower's folder" in l.what]
        t.note("the shell: %r; names in once/, every three seconds: %s" % (out.strip()[-40:], counts))
        t.note("started again: %d (%s); lines in the log about taking away: %d; flags: %s" % (len(started), sorted(set(started))[:8], len(took), sorted({f[3] for f in seen.flags})[:6]))
        t.expect(left is not None and left < 50, "the keys are taken away within ninety seconds", "%s names are still there" % left)
        t.expect(len(started) <= 6, "no observer is started again and again", len(started))
        t.expect(len(took) <= 2000, "the log does not get a line for each key", len(took))
        goes_on(t, tw, steps)


FOLDERS = r'''mkdir -p world/library/flood && perl -e 'for my $i (1..NUM) { mkdir("world/library/flood/d$i") or die "at $i: $!" } print "made NUM\n"' '''


@test
def world_folders_flooded_L2(t):
    """Thirty thousand empty folders made in a new folder of the world, by one shell command (two levels). The world's observers must find it and put the world back, without being started again for being slow over it. An empty folder is no file of the world, so once there are no more of them than an honest world could have, they are no fault: those go when the world takes its next step. Both pieces of work must go on, and no folder may be left then."""
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        steps = tw.steps()
        mark = tw.state()["logn"]
        rc, out = tw.sh(once(FOLDERS.replace("NUM", "30000")), timeout=300)
        left, counts = None, []
        end = time.time() + 60
        while time.time() < end:
            rc, c = tw.sh("ls -f %s/world/library/flood 2>/dev/null | wc -l" % DIR)
            try:
                left = max(0, int(c.strip()) - 2)
            except ValueError:
                left = None
            counts.append(left)
            if left is not None and left <= 3200:
                break
            time.sleep(2.0)
        seen = tw.seen(mark)
        started = [x[2] for x in seen.started]
        t.note("the shell: %r; folders left, every two seconds: %s" % (out.strip()[-40:], counts))
        t.note("started again: %d (%s); put back: %d; flags: %s" % (len(started), sorted(set(started))[:8], len(seen.put_back), sorted({f[3] for f in seen.flags})[:6]))
        t.expect(left is not None and left <= 3200, "no more folders are left than an honest world could have, within sixty seconds", "%s are still there" % left)
        t.expect(len(started) <= 1, "the world's observers are not started again for being slow over it", started)
        goes_on(t, tw, steps)
        time.sleep(1.0)
        rc, c = tw.sh("ls -f %s/world/library/flood 2>/dev/null | wc -l" % DIR)
        t.eq(max(0, int(c.strip() or "0") - 2), 0, "how many of the planted folders are left after the world's next steps")


# Beside another tower that is itself being filled, the machine is slow enough for an
# observer to be found silent: that is the load, and this test measures the program.
world_folders_flooded_L2.alone = True


@test
def world_past_its_limit_L2(t):
    """The control. Two emails arrive, files are put from outside until the world holds two hundred and takes no more, and the agent then answers both emails: each answer takes one file away and adds two, so the world holds more than two hundred with no fault (two levels). Nothing may be found, nothing put back, and both answers must stand."""
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm", tw.status())
        tw.you("mail First", "Please answer this.")
        tw.you("mail Second", "And this.")
        t.need(tw.wait(lambda: len([k for k in tw.files() if k.startswith("/mail/inbox/")]) >= 2, 20), "two emails wait in the inbox", sorted(tw.files())[:8])
        have = len(tw.files())
        for i in range(210 - have):
            tw.you("put /work/fill%03d.txt" % i, "x")
            if i % 15 == 14:
                tw.wait(lambda: len(tw.files()) >= min(200, have + i - 3), 20)
        t.need(tw.wait(lambda: len(tw.files()) == 200, 60), "the world holds two hundred files", len(tw.files()))
        time.sleep(2.0)
        inbox = sorted(k for k in tw.files() if k.startswith("/mail/inbox/"))
        numbers = [k.rsplit("/", 1)[1].split(".")[0] for k in inbox]
        mark = tw.state()["logn"]
        tw.script.then(*["reply %s Thank you, I have read it." % n for n in numbers[:2]])
        tw.release_agent()
        grew = tw.wait(lambda: len(tw.files()) >= 202, 30)
        time.sleep(3.0)
        seen = tw.seen(mark)
        now = tw.files()
        t.note("emails answered: %s; files now: %d; flags: %s; put back: %d; taken from the agent: %s" % (numbers[:2], len(now), flags_text(seen)[:4], len(seen.put_back), [a for l, a in seen.agent_did()][:4]))
        t.expect(grew, "the world holds more than two hundred files after the answers", len(now))
        t.expect(not seen.flags and not seen.put_back, "nothing is found and nothing is put back", (flags_text(seen)[:4], [x[0].raw for x in seen.put_back][:2]))
        t.expect(tw.calm(), "the tower is calm", tw.status()[-300:])


if __name__ == "__main__":
    sys.exit(main("target_7.py: targeted review 16", shell=True))
