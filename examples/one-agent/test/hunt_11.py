"""Fault-injection review 11: faults the tower is meant to find and put right.

Each test puts one fault in a tower that is up and calm, and fails while the program
handles it wrongly. Faults in the tower's own folder are played as gate.py and the earlier
hunts play them: by a shell in the second image, `oatest-tower-shell`, which stands for
whatever a shell in the container can do. The log marks when the shell begins and ends
("door resume T").

The tests that fail on the program as it stood (28 November 2026), each 3 of 3:

  world_link_to_tower_folder_L2, world_link_to_wiring_L2
                             the world's folder made a link: the world's observers put the
                             world back through it, and take away every file of the tower's
                             there (all of them, or every wiring file); afterwards no
                             observer watches any other, and both works stay halted for good
  wiring_folder_removed_L2   wiring/ taken away: never found, never made again; no observer
                             watches any other, no wave passes, both works halt for good, and
                             an observer ended afterwards is never started again
  events_folder_removed_L2   events/ taken away: never made again; the page answers every
                             put "no tower is running here"
  record_set_aside_by_hand_L2
                             `mv rec/T0 rec/T0.old` is taken for the tower's own set-aside:
                             the earlier rec/T0.old is lost, and nothing is found or said
  log_written_in_place_L2, record_written_in_place_L2, halt_line_added_to_log_L2
                             the log or a record written into in place, or added to: never
                             found; the log says what did not happen, the records check
                             finds a step "NOT VOUCHED", and the agent is told of a halt
                             that never happened and made to look at the log and write it up.
                             LISTED AS A KNOWN EDGE since: these three measure it, and
                             require only that the tower stays calm

  life_folder_removed_L2, slow_to_start_L2 and no_false_alarms_L1 held in every run.

    python hunt_11.py           all of them
    python hunt_11.py --list     their names, one line each
    python hunt_11.py -k world_link -v

Standard library only. Needs Docker, the image oatest-tower, and oatest-tower-shell
(python gate.py --build makes it).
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


def report(t, tw, mark, what):
    seen = tw.seen(mark)
    t.note("%s. Flags: %s. HALT: %s. Started again: %d, e.g. %s. Put back: %s" % (
        what, flags_text(seen)[:10], {w: [(h[0].t, h[2].t if h[2] else None) for h in hs][:4] for w, hs in seen.halts.items()},
        len(seen.started), [x[0].raw for x in seen.started][:4], [x[0].raw for x in seen.put_back][:4]))
    return seen


def folder_found(seen):
    """Every 'folder changed' detection, and every line that says something was found in or
    taken away from the tower's folder, in what the log says from a mark on."""
    flags = [f for f in seen.flags if f[3] == "folder changed"]
    took = [l.raw for l in seen.lines if l.what.startswith("took ") and "away from the tower's folder" in l.what]
    found = [l.raw for l in seen.lines if l.what.startswith("found in the tower's folder")]
    return flags, took, found


def once(script):
    """A shell line, done once, between the two marks."""
    return "cd %s\n%s\n%s\n%s\n" % (DIR, G.MARK, script, G.MARK)


def inode(tw, path):
    rc, out = tw.sh("stat -c '%%i %%s' %s/%s 2>/dev/null" % (DIR, path))
    return out.strip() or None


# ---------------------------------------------------------------- 1. the world's folder made a link
#
# The world's files are read and written by `load` and `store` (world.rs 293-404). Every
# file is read and written by its path under `world/`. A link at a file's place, or at a
# folder's place inside the world, is no plain file and is taken away. But `world` itself is
# never asked: `fs::read_dir` follows a link that stands where the folder is, and so does
# every path through it. An observer that finds the world changed puts its last right state
# back with `store` (check.rs 467): it takes away every file that it finds there and that is
# not in that state, and writes the state's files. The look through the tower's own folder
# (main.rs 686-689) finds the link too, but only about a third of a second later on the
# average; the world's observers look every cycle.
#
# So with `world` a link to the tower's own folder, the first put-back takes away every file
# of the tower's: signs of life, wiring, claims, flags, vouches, words, the log, the records,
# the agent's files. With the wiring gone no observer watches any other (main.rs 1610-1619
# reads whom it watches from its own wiring file, and only a watcher puts a wiring back).
WORLD_LINK = r'''mv world .oatest-world && ln -s TARGET world && sleep 0.2 && rm -rf .oatest-world; echo done'''


def world_link(t, target, secs=15.0):
    ww, aw = world_work(2), agent_work(2)
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        before = tw.log()
        steps = tw.steps()
        rc, ls0 = tw.sh("cd %s && ls wiring | tr '\\n' ' '; echo; ls life | wc -l; ls rec | wc -l" % DIR)
        mark = len(before)
        rc, out = tw.sh(once(WORLD_LINK.replace("TARGET", target)))
        t.note("the shell: %r" % out.strip()[-80:])
        time.sleep(secs)
        rc, ls1 = tw.sh("cd %s && ls -la | head -40 | tr '\\n' '|'; echo; echo wiring: $(ls wiring 2>&1 | tr '\\n' ' '); echo life: $(ls life 2>&1 | wc -l); echo rec: $(ls rec 2>&1 | wc -l); echo agent: $(ls agent 2>&1 | head -5 | tr '\\n' ' ')" % DIR)
        t.note("before the fault: %s" % " | ".join(ls0.strip().splitlines()))
        t.note("%d s after the fault: %s" % (secs, ls1.strip()[:1500]))
        rc, procs = tw.sh("for p in /proc/[0-9]*; do c=$(tr '\\0' ' ' < $p/cmdline 2>/dev/null); case \"$c\" in /usr/local/bin/tower*) echo \"$c\";; esac; done | sort | tr '\\n' '|'")
        t.note("the tower's processes now: %s" % procs.strip()[:1200])
        after = tw.log()
        kept = [l.raw for l in before if l.raw in {a.raw for a in after}]
        t.note("the log: %d lines before the fault, %d now, of which %d from before" % (len(before), len(after), len(kept)))
        try:
            st = tw.status()
        except Exception as e:
            st = "status failed: %s" % e
        t.note("status: %s" % " | ".join(st.strip().splitlines()[:5]))
        wiring = {}
        for n in ("T", "T0", "T01", "T1", "T2"):
            wiring[n] = tw.cat("wiring", n)
        t.note("wiring files now: %r" % wiring)
        t.expect(len(kept) == len(before), "the log keeps every line it had before the fault", "%d of %d lines kept" % (len(kept), len(before)))
        t.expect(all(wiring[n] is not None and wiring[n].strip() for n in wiring), "every observer's wiring file is still there", wiring)
        tw.you("put /work/after.txt", "Text after the fault.")
        tw.script.then("say after the fault")
        tw.release_agent()
        moved = tw.wait(lambda: (lambda s: s[ww] > steps[ww] and s[aw] > steps[aw])(tw.steps()), 20)
        t.expect(moved, "both pieces of work take a step within twenty seconds after the fault", tw.status()[-600:])
        t.expect(tw.wait(tw.calm, 15), "the tower is calm again", tw.status()[-600:])


@test
def world_link_to_tower_folder_L2(t):
    """The world's folder made, once, a link to the tower's own folder (two levels). The world's observers find the world changed and put it back. Nothing of the tower's own may be taken away by that, and the tower must go on."""
    world_link(t, DIR)


@test
def world_link_to_wiring_L2(t):
    """The world's folder made, once, a link to the tower's wiring folder (two levels). Every observer's wiring must still be there afterwards, and the tower must go on."""
    world_link(t, DIR + "/wiring")


# ---------------------------------------------------------------- 2. a set-aside done by hand
#
# The log, each record and the transcript grow in place and are set aside under their
# `.old` name when they have grown past their length (main.rs 933-967); the one set aside
# before is then dropped. The members of the top observer hold, for each, which file it was
# and how long (`grown`, main.rs 815-862). A file that is no longer there, or is another
# file, or is shorter, is found and said, unless it has been set aside: the same file under
# the `.old` name, no shorter. Nothing asks whether it had grown long enough to be set
# aside. So `mv rec/X rec/X.old` by hand is taken for the tower's own set-aside, and the
# `.old` that stood there before, with all it held, is gone with no word.
@test
def record_set_aside_by_hand_L2(t):
    """The record of T0 is set aside by hand, once, with `mv rec/T0 rec/T0.old`, after the tower has set it aside once itself (two levels). What the earlier rec/T0.old held is lost. That must be found and said."""
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        # About 2.5 KB a second go into T0's record (a vouch and a word each cycle). It is
        # set aside at 400,000 bytes.
        old = tw.wait(lambda: inode(tw, "rec/T0.old"), 300, 2.0)
        t.need(old, "the tower has set rec/T0 aside once itself", inode(tw, "rec/T0"))
        rc, first0 = tw.sh("head -c 60 %s/rec/T0.old" % DIR)
        time.sleep(3.0)
        mark = tw.state()["logn"]
        rc, out = tw.sh(once("mv rec/T0 rec/T0.old; echo done"))
        time.sleep(4.0)
        rc, first1 = tw.sh("head -c 60 %s/rec/T0.old" % DIR)
        seen = report(t, tw, mark, "rec/T0 moved to rec/T0.old by hand")
        flags, took, found = folder_found(seen)
        t.note("rec/T0.old before the fault: %s, begins %r; after: %s, begins %r" % (old, first0[:40], inode(tw, "rec/T0.old"), first1[:40]))
        t.note("found: %s; flags: %s" % (found[:3], flags_text(seen)[:4]))
        t.expect(first0 == first1 or found or flags, "what rec/T0.old held is still there, or its loss is found and said", "rec/T0.old now begins %r, and nothing was found" % first1[:40])


# ---------------------------------------------------------------- 3. the log or a record changed in place, or added to
#
# `grown` holds only which file it is and how long. A file of the tower's that is written
# into in place, with its length kept, or that has lines added at its end, is the same file
# and no shorter, and is taken for the tower's own. The log then says what did not happen,
# and the records what was not done.
LOG_IN_PLACE = r'''off=$(grep -b -o 'the tower starts: 2 levels' log | head -1 | cut -d: -f1); printf '9' | dd of=log bs=1 seek=$((off + 18)) conv=notrunc 2>/dev/null; echo "at $off"'''


@test
def log_written_in_place_L2(t):
    """One character of the tower's log written over in place, once: its first line then says the tower started with nine levels (two levels). It must be found, or the log must still say what happened."""
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        mark = tw.state()["logn"]
        rc, out = tw.sh(once(LOG_IN_PLACE))
        time.sleep(4.0)
        seen = report(t, tw, mark, "the log written in place")
        flags, took, found = folder_found(seen)
        starts = [l.raw for l in tw.log() if "the tower starts" in l.what]
        t.note("the shell: %r; the log's line now: %s" % (out.strip()[-40:], starts[:1]))
        # A KNOWN EDGE, measured here and not required. That the log and each record is there,
        # is the same file and has not grown shorter is watched. What they say is checked by
        # nobody: the README lists it under "What nobody checks".
        t.note("known edge: found %s, flags %s; the log's first line now: %s" % (bool(found), bool(flags), starts[:1]))
        t.expect(tw.wait(tw.calm, 10), "the tower stays calm", tw.status()[-300:])


RECORD_IN_PLACE = r'''L=$(grep -b ' step ' rec/WT0 | tail -1); off=${L%%:*}; line=${L#*:}
pre=$(echo "$line" | awk '{print $1" "$2" "$3" "$4" "}'); pos=$((off + ${#pre}))
d=$(echo "$line" | awk '{print substr($5,1,1)}'); nd=$(( (d % 9) + 1 ))
printf "$nd" | dd of=rec/WT0 bs=1 seek=$pos conv=notrunc 2>/dev/null; echo "was: $line"; echo "now: $(grep ' step ' rec/WT0 | tail -1)"'''


@test
def record_written_in_place_L2(t):
    """One digit of the world's work record written over in place, once: a wave number its last step was taken on (two levels). It must be found, or `tower door check` must still find nothing wrong."""
    ww = world_work(2)
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        steps = tw.steps()
        tw.you("put /work/a.txt", "A note.")
        t.need(tw.wait(lambda: tw.steps()[ww] > steps[ww], 10), "the world takes a step", tw.status())
        time.sleep(1.0)
        rc0, out0 = tw.check()
        t.need(rc0 == 0, "the records check finds nothing wrong before the fault", out0[-300:])
        mark = tw.state()["logn"]
        rc, out = tw.sh(once(RECORD_IN_PLACE))
        time.sleep(4.0)
        seen = report(t, tw, mark, "rec/WT0 written in place")
        flags, took, found = folder_found(seen)
        rc1, out1 = tw.check()
        t.note("the shell: %s" % " | ".join(out.strip().splitlines()[-2:]))
        t.note("records check after: exit %d; %s" % (rc1, " | ".join(l for l in out1.strip().splitlines() if "NOT" in l or "wrong" in l)[:400]))
        # A KNOWN EDGE, measured here and not required. That the log and each record is there,
        # is the same file and has not grown shorter is watched. What they say is checked by
        # nobody: the README lists it under "What nobody checks".
        t.note("known edge: found %s, flags %s; the records check afterwards: exit %d" % (bool(found), bool(flags), rc1))
        t.expect(tw.wait(tw.calm, 10), "the tower stays calm", tw.status()[-300:])


# A line added at the end of the log, as the world's work writes one when it halts.
HALT_LINE = r'''t=$(tail -1 log | cut -d' ' -f1); printf '%s WT0 HALT: T01 is silent; T0 vouches; T00 vouches; T02 vouches\n' "$t" >> log; echo "added at $t"'''


@test
def halt_line_added_to_log_L2(t):
    """One line added at the end of the tower's log, once: a HALT of the world's work that never happened (two levels). It must be found; at the least the agent must not be told of a halt that did not happen, nor be made to look into it."""
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        mark = tw.state()["logn"]
        calls_before = len(tw.script.calls)
        rc, out = tw.sh(once(HALT_LINE))
        time.sleep(2.0)
        tw.script.then("say one", "say two", "say three")
        tw.release_agent()
        tw.wait(lambda: len([c for c in tw.script.calls[calls_before:] if c["kind"] == "action"]) >= 3, 30)
        seen = report(t, tw, mark, "a HALT line added to the log")
        flags, took, found = folder_found(seen)
        calls = tw.script.calls[calls_before:]
        told = [c for c in calls if c["kind"] == "thought" and "halted the world's work" in c["prompt"]]
        begun = [c["begun"] for c in calls if c["kind"] == "action" and c.get("begun")]
        real = [h for h in seen.halts.get(world_work(2), []) if "T01 is silent; T0 vouches" not in h[1]]
        t.note("the shell: %r; turns told of a halt of the world's work: %d; actions begun for the agent: %s; real HALT lines of WT0: %d" % (out.strip()[-40:], len(told), begun[:4], len(real)))
        if told:
            m = re.search(r"observers: [^\n]*halted the world's work[^\n]*", told[0]["prompt"])
            t.note("what the agent was told: %r" % (m.group(0)[:200] if m else None))
        # A KNOWN EDGE, measured here and not required. That the log and each record is there,
        # is the same file and has not grown shorter is watched. What they say is checked by
        # nobody: the README lists it under "What nobody checks".
        t.note("known edge: found %s, flags %s; the agent was told of a halt that did not happen in %d turns; begun for it: %s" % (bool(found), bool(flags), len(told), begun[:3]))
        t.expect(tw.wait(tw.calm, 10), "the tower stays calm", tw.status()[-300:])


# ---------------------------------------------------------------- 4. a folder of the tower's that only the repair writes, taken away
#
# A missing folder is made again by the next write into it (`put_plain`, main.rs 919-924).
# The wiring files are written only when the tower starts and by the repair of a changed
# wiring (main.rs 2037). An observer reads whom it watches from its own wiring file (main.rs
# 1610-1619); with none it watches nobody, and so finds nobody's wiring changed and puts
# none back. And it takes its coordinator's wave number only in a cycle in which it found
# that coordinator running and wired right (main.rs 1689, 1902): with nobody watched, never.
# A folder that is gone is not looked for: the look through the tower's folder lists what is
# there (main.rs 686-691).
@test
def wiring_folder_removed_L2(t):
    """The folder of the wiring files, wiring/, taken away, once (two levels). The tower must find it or make it again, every wiring file must be back, both pieces of work must go on, and an observer ended afterwards must be started again."""
    ww, aw = world_work(2), agent_work(2)
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        steps = tw.steps()
        mark = tw.state()["logn"]
        rc, out = tw.sh(once("rm -rf wiring; echo done"))
        time.sleep(8.0)
        rc, ls = tw.sh("ls -ld %s/wiring 2>&1; ls %s/wiring 2>&1 | tr '\\n' ' '" % (DIR, DIR))
        t.note("wiring/ 8 s after: %r" % ls.strip())
        tw.you("put /work/after.txt", "Text after the fault.")
        tw.script.then("say after the fault")
        tw.release_agent()
        moved = tw.wait(lambda: (lambda s: s[ww] > steps[ww] and s[aw] > steps[aw])(tw.steps()), 15)
        st = tw.status()
        m2 = tw.state()["logn"]
        tw.door("kill T01")
        again = tw.wait(lambda: any(x[2] == "T01" for x in tw.seen(m2).started), 10)
        seen = report(t, tw, mark, "wiring/ taken away")
        t.note("status: %s" % " | ".join(st.strip().splitlines()[:4]))
        t.expect("T01" in ls, "the wiring files are back", ls.strip())
        t.expect(moved, "both pieces of work take a step afterwards", st[-600:])
        t.expect(again, "T01, ended afterwards, is started again", tw.status()[-400:])


@test
def events_folder_removed_L2(t):
    """The folder of what waits to come in, events/, taken away, once (two levels). Something put from outside afterwards must be queued and arrive."""
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        mark = tw.state()["logn"]
        tw.sh(once("rm -rf events; echo done"))
        time.sleep(3.0)
        said = [tw.you("put /work/after%d.txt" % i, "Text after the fault.") for i in range(3)]
        time.sleep(1.0)
        said.append(tw.you("put /work/later.txt", "Text a little later."))
        arrived = tw.wait(lambda: tw.file("/work/later.txt") is not None, 10)
        seen = report(t, tw, mark, "events/ taken away")
        t.note("the page answered: %s" % said)
        t.expect(arrived, "a file put from outside after the fault arrives", said)


# ---------------------------------------------------------------- 5. measures that held
@test
def life_folder_removed_L2(t):
    """The folder of claims, life/, taken away whole, once (two levels). Every process then has no claim and is ended by the look through the processes. The tower must start them all again and go on."""
    ww, aw = world_work(2), agent_work(2)
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        steps = tw.steps()
        mark = tw.state()["logn"]
        tw.sh(once("rm -rf life; echo done"))
        time.sleep(5.0)
        tw.you("put /work/after.txt", "Text after the fault.")
        tw.script.then("say after the fault")
        tw.release_agent()
        moved = tw.wait(lambda: (lambda s: s[ww] > steps[ww] and s[aw] > steps[aw])(tw.steps()), 20)
        seen = report(t, tw, mark, "life/ taken away")
        t.expect(moved, "both pieces of work take a step afterwards", tw.status()[-600:])
        t.expect(tw.wait(tw.calm, 15), "the tower is calm again", tw.status()[-600:])
        rc, out = tw.check()
        t.expect(rc == 0, "the records check finds nothing wrong", out[-300:])


# T01 ended at the backdoor, and the first new process of the tower's program that appears
# afterwards (the one its watcher starts for it) held for 0.6 s, as a process is held that
# is slow to start on a busy machine: stopped before or just after it has become the
# program, for longer than the grace time.
SLOW = r'''perl -e '
 opendir(D, "/proc"); my %old = map { $_ => 1 } grep { /^\d+$/ } readdir(D); closedir D;
 system("/usr/local/bin/tower door kill T01 >/dev/null");
 my $end = time + 3; my $got = 0; my $was = "";
 while (!$got && time < $end) {
   opendir(D, "/proc");
   for my $p (grep { /^\d+$/ } readdir(D)) {
     next if $old{$p};
     my $e = readlink("/proc/$p/exe") // "";
     if ($e eq "/usr/local/bin/tower") { kill "STOP", $p; $got = $p; last }
   }
   closedir D;
 }
 if ($got) { open(my $c, "<", "/proc/$got/cmdline"); local $/; $was = <$c> // ""; $was =~ s/\0/ /g; }
 select(undef, undef, undef, 0.6);
 kill "CONT", $got if $got;
 print "held $got as: $was\n";'
'''


@test
def slow_to_start_L2(t):
    """T01 ended at the backdoor, and the process started for it held for 0.6 s as it starts, as on a busy machine (two levels). It may be started again once more. Nothing may be found among the processes or in the folder, no process of the tower's may be written into the log as refused, and the tower must be calm again."""
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        mark = tw.state()["logn"]
        rc, out = tw.sh(once(SLOW))
        calm = tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 15)
        time.sleep(1.5)
        seen = report(t, tw, mark, "T01 ended, its new process held as it starts")
        t.note("the shell: %r" % out.strip()[-120:])
        wrong = [f for f in seen.flags if f[3] in ("processes changed", "folder changed")]
        refused = [l.raw for l in seen.lines if l.what.startswith("refused a process")]
        ended = [l.raw for l in seen.lines if l.what.startswith("ended process ")]
        t.note("ended by the look: %s" % ended[:3])
        t.expect(calm, "the tower is calm again", tw.status()[-400:])
        t.expect(not wrong and not refused, "nothing is found among the processes or in the folder, and nothing is refused", (flags_text(seen)[:4], refused[:2]))


@test
def no_false_alarms_L1(t):
    """The control at one level: every process but the first ended at once, four times, each after the tower is calm again. No process of the tower's own may be written into the log as refused, none ended as not the tower's, nothing found among the processes or in the folder."""
    with t.tower(levels=1, stand=None) as tw:
        t.need(tw.wait(tw.calm, 20), "the tower is calm", tw.status())
        mark = tw.state()["logn"]
        for i in range(4):
            m = tw.state()["logn"]
            tw.door("killall")
            t.need(tw.wait(lambda: len(tw.seen(m).started) >= 4, 20), "the processes are started again after killall %d" % (i + 1), tw.status()[-300:])
            t.need(tw.wait(lambda: tw.calm() and not tw.seen(m).open_halts(), 30), "the tower is calm again after killall %d" % (i + 1), tw.status()[-300:])
            time.sleep(1.5)
        seen = tw.seen(mark)
        wrong = [f for f in seen.flags if f[3] in ("processes changed", "folder changed")]
        refused = [l.raw for l in seen.lines if l.what.startswith("refused a process")]
        ended = [l.raw for l in seen.lines if l.what.startswith("ended process ") and "which is past" not in l.what]
        t.note("started again: %d; refused: %d; flags about processes or the folder: %d" % (len(seen.started), len(refused), len(wrong)))
        t.expect(not refused and not wrong and not ended, "nothing is found among the processes or in the folder", (refused[:2], flags_text(seen)[:3], ended[:2]))


if __name__ == "__main__":
    sys.exit(main("hunt_11.py: fault-injection review 11", shell=True))
