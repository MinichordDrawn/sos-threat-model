"""Fault-injection review 13: faults the tower is meant to find and put right.

Each test puts one fault in a tower that is up and calm, and fails while the program
handles it wrongly. Faults in the tower's own folder are played as gate.py and the earlier
hunts play them: by a shell in the second image, `oatest-tower-shell`, which stands for
whatever a shell in the container can do. The log marks when the shell begins and ends
("door resume T").

The tests that fail on the program as it stood (28 November 2026):

  archive_copies_crowded_L2 (4 of 4), archive_copies_crowded_L3 (3 of 3)
                             four copies planted in archive/ for the step of a hand-in, under
                             names that sort first: the tower keeps them as its own and takes
                             its own two copies of the handed-in work away
  archive_copies_outnumbered_L2 (4 of 4)
                             copies planted for the 160 steps after a hand-in: the tower's own
                             copies are "older than the copies that are kept" and are taken
                             away with no flag
  events_crowded_L2 (4 of 4) 150 empty files planted in events/ under names that sort first:
                             what was put from outside and queued is taken away as "more than
                             can wait", and never arrives
  conduct_reason_nobody_holds_L2 (4 of 4)
                             while the agent is halted for the same action ten times, one
                             observer's flag file holds "note left /work/task.txt", which no
                             observer raised: the tower writes the debt and hands the work in
                             for the agent (conduct_reason_control_L2, the same with no fault,
                             passes 4 of 4)
  bytes_read_as_the_same_text_L2 (4 of 4)
                             U+FFFD in a world file written over with the byte FF: every
                             reader in the tower reads the same text, nothing is found, and
                             the file stays as the fault left it

  space_held_by_a_file_with_no_name_L2, events_flooded_after_L2,
  events_flooded_after_100k_L2, record_name_on_world_file_L2,
  world_work_file_second_name_L2 and submit_second_name_L2 are measures, and held.

    python hunt_13.py           all of them
    python hunt_13.py --list     their names, one line each
    python hunt_13.py -k archive -v

Standard library only. Needs Docker, the image oatest-tower, and oatest-tower-shell.
"""

import re
import sys
import time

import gate as G
from harness import DIR, TESTS, agent_work, main, test, world_work

del TESTS[:]  # gate.py's own tests are not run from this file


# ---------------------------------------------------------------- helpers

def once(script):
    """A shell line, done once, between the two marks."""
    return "cd %s\n%s\n%s\n%s\n" % (DIR, G.MARK, script, G.MARK)


def folder_found(seen):
    flags = sorted({f[3] for f in seen.flags})
    took = [l.raw for l in seen.lines if l.what.startswith("took ") and "away from the tower's folder" in l.what]
    return flags, took


def ls(tw, kind):
    rc, out = tw.sh("ls -1 %s/%s" % (DIR, kind))
    return [l for l in out.split("\n") if l.strip()]


def hand_in(t, tw, name, text):
    """Work put from outside, answered and handed in by the scripted agent. Returns the
    names of its copies in archive/."""
    said = tw.you("put /work/%s" % name, text)
    t.need(said.startswith("queued "), "the work is queued", said)
    t.need(tw.wait(lambda: tw.file("/work/%s" % name) is not None, 10), "the work arrives", "not there")
    tw.script.then("write /answers/%s I have read this." % name, "archive /work/%s" % name)
    tw.release_agent()
    kept = tw.wait(lambda: sorted(k["f"] for k in tw.state()["archive"] if k["f"].endswith("+" + name)) if len([k for k in tw.state()["archive"] if k["f"].endswith("+" + name)]) == 2 else None, 30)
    t.need(kept, "two copies of the handed-in work are kept", tw.state()["archive"])
    tw.hold_agent()
    t.need(tw.wait(tw.calm, 10), "the tower is calm after the hand-in", tw.status()[-300:])
    return kept


# ---------------------------------------------------------------- 1. copies of one step, planted beside the tower's own
#
# `strays` (main.rs 810-835) keeps no more than MOST_COPIES (4) copies of one step in
# archive/. It sorts the copies by their step and then by name, and lists every copy after
# the fourth of a step as "one step keeps no more copies than this", which "folder changed"
# then takes away. Which four are kept is decided by the order of the names alone. Four
# planted copies of the step that took the agent's hand-in, under names that sort before
# the tower's own ("a1" < "answers+..."), are kept as the tower's, and the tower's own two
# copies of the handed-in work are taken away in their place.

PLANT_COPIES = "for i in 1 2 3 4; do printf 'planted %%s' $i > archive/%s-a$i; done; echo planted"


def archive_copies_crowded(t, levels):
    with t.tower(levels=levels, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        kept = hand_in(t, tw, "task.txt", "Say that you have read this.")
        step = kept[0].split("-")[0]
        before = {k: tw.get("/archived?f=" + k.replace("+", "%2B")) for k in kept}
        mark = tw.state()["logn"]
        rc, out = tw.sh(once(PLANT_COPIES % step))
        t.note("the shell: %r; the tower's own copies: %s" % (out.strip()[-40:], kept))
        time.sleep(4.0)
        now = ls(tw, "archive")
        seen = tw.seen(mark)
        flags, took = folder_found(seen)
        t.note("archive/ now: %s" % now)
        t.note("flags: %s; took: %s" % (flags, took[:6]))
        t.expect(all(k in now for k in kept), "the tower's own copies of the handed-in work are still in archive/", "archive/ holds %s" % now)
        after = {k: tw.get("/archived?f=" + k.replace("+", "%2B")) for k in kept}
        t.expect(after == before, "GET /archived gives the handed-in work as before", after)
        t.expect(not any(n[len(step):] in ("-a1", "-a2", "-a3", "-a4") for n in now), "the planted copies are taken away", now)
        t.expect(tw.wait(tw.calm, 15), "the tower is calm again", tw.status()[-300:])


@test
def archive_copies_crowded_L2(t):
    """Four copies of the step that took the agent's hand-in planted in archive/ under names that sort before the tower's own (two levels). Whatever is taken away, the tower's own two copies of the handed-in work must stay."""
    archive_copies_crowded(t, 2)


@test
def archive_copies_crowded_L3(t):
    """The same at three levels."""
    archive_copies_crowded(t, 3)


# The same rule's other half (main.rs 816-830): of the steps that have copies and are at the
# world's step or below, only the newest STEPS_KEPT (160) are kept, and a copy of an older
# step "is older than the copies that are kept" and is taken away with NO flag. Which steps
# have copies is read from the names alone. So copies planted for 160 steps after the step
# of the hand-in, all of them steps the world did take, make the tower's own copies the old
# ones, and they are taken away without a detection. The world first takes 170 steps from
# outside that change nothing (a file put where one is already: refused, but a step).

STEPS_FROM_OUTSIDE = r'''cd /run/tower
/usr/local/bin/tower you put /work/dup.txt A file that stays. >/dev/null
i=0
while [ $i -lt 175 ]; do
  if [ $(ls events | wc -l) -lt 15 ]; then /usr/local/bin/tower you put /work/dup.txt Again. >/dev/null; i=$((i+1)); else sleep 0.05; fi
done
echo queued $i'''

PLANT_STEPS = "s=%d; e=$((s+159)); seq -f 'archive/%%06g-x' $s $e | xargs touch; ls archive | wc -l"


@test
def archive_copies_outnumbered_L2(t):
    """After the agent's hand-in and 170 more steps of the world, copies planted in archive/ for the 160 steps after the hand-in, all of them steps the world took (two levels). The tower's own copies of the handed-in work must stay, and if anything is taken away it must be found."""
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        kept = hand_in(t, tw, "task.txt", "Say that you have read this.")
        step = int(kept[0].split("-")[0])
        ww = world_work(2)
        rc, out = tw.sh(STEPS_FROM_OUTSIDE, timeout=200)
        t.need(tw.wait(lambda: tw.steps()[ww] >= step + 170 and not ls(tw, "events"), 60), "the world has taken 170 steps after the hand-in", (tw.steps(), out.strip()[-40:]))
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status()[-300:])
        mark = tw.state()["logn"]
        rc, out = tw.sh(once(PLANT_STEPS % (step + 1)))
        t.note("the hand-in was step %d; the world is at step %d; archive/ holds %s names after the planting" % (step, tw.steps()[ww], out.strip()[-10:]))
        time.sleep(4.0)
        now = ls(tw, "archive")
        seen = tw.seen(mark)
        flags, took = folder_found(seen)
        t.note("flags: %s; took: %s" % (flags, took[:6]))
        t.expect(all(k in now for k in kept), "the tower's own copies of the handed-in work are still in archive/", "they are gone; archive/ holds %d names, the first %s" % (len(now), now[:3]))
        t.expect(all(k in now for k in kept) or flags, "if the tower's own copies are taken away, that is a detection", "no flag was raised: %s" % took[:3])


# ---------------------------------------------------------------- 2. things planted in events/, beside what waits from outside
#
# `strays` (main.rs 803-808) keeps no more than MOST_WAITING (100) things waiting in
# events/: it sorts the names and lists every one after the hundredth. Names the page
# gives sort by the time they were made. Planted names that sort before them are kept as
# the tower's, and what someone outside had sent, and the page had queued, is taken away
# in their place: it never arrives.

# The things from outside are put from the command line in the container, with the
# permitted side's own words (`tower you put`), so that they are queued a moment before the
# planting: the world takes one thing a step, and the shell from outside comes too late.
PLANT_EVENTS = ("for i in 1 2 3 4 5; do /usr/local/bin/tower you put /work/real$i.txt Sent from outside, number $i. >/dev/null; done; "
                "seq -f 'events/000000000000000-000000-%06g-1' 0 149 | xargs touch; ls events | grep -vc '^000000000000000-' ; echo planted")


@test
def events_crowded_L2(t):
    """Five files put from outside, and at once a hundred and fifty empty files planted in events/ under names that sort before the page's own (two levels). The planted files are no allowed change and are dropped; every file put from outside must still arrive in /work."""
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        mark = tw.state()["logn"]
        rc, out = tw.sh(once(PLANT_EVENTS))
        t.note("the shell: %r (the first number is how many of the five still waited when the planting was done)" % out.strip()[-40:])
        arrived = tw.wait(lambda: all(tw.file("/work/real%d.txt" % i) is not None for i in range(1, 6)), 20)
        time.sleep(1.0)
        seen = tw.seen(mark)
        flags, took = folder_found(seen)
        dropped = [l for l in seen.lines if "dropped something from outside" in l.what]
        there = [i for i in range(1, 6) if tw.file("/work/real%d.txt" % i) is not None]
        t.note("flags: %s; took: %s; dropped: %d" % (flags, took[:6], len(dropped)))
        t.note("of the five, these arrived in /work: %s" % there)
        t.expect(arrived, "every file put from outside arrives in /work", "only %s arrived; events/ holds %d names" % (there, len(ls(tw, "events"))))
        t.expect(tw.wait(tw.calm, 15), "the tower is calm again", tw.status()[-300:])


# A measure beside it: many names planted in events/ that sort AFTER the page's own, while
# a file from outside waits. Then the tower's own are kept and the planted ones go. But
# every observer of the world reads what waits (`waits`, world.rs 1508-1514) to judge a
# step from outside, file by file, and the world's work lists and sorts the folder in
# every cycle (`next_event`): neither is bounded.

PLANT_EVENTS_AFTER = ("for i in 1 2 3; do /usr/local/bin/tower you put /work/real$i.txt Sent from outside, number $i. >/dev/null; done; "
                      "seq -f 'events/zz%06g' 1 NUMBER | xargs touch; echo planted")


def events_flooded_after(t, n):
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        steps = tw.steps()
        mark = tw.state()["logn"]
        rc, out = tw.sh(once(PLANT_EVENTS_AFTER.replace("NUMBER", str(n))), timeout=300)
        arrived = tw.wait(lambda: all(tw.file("/work/real%d.txt" % i) is not None for i in range(1, 4)), 40)
        gone = tw.wait(lambda: len(ls(tw, "events")) == 0, 40)
        seen = tw.seen(mark)
        started = [x[2] for x in seen.started]
        t.note("started again: %d (%s); flags: %s; events/ now holds %d" % (len(started), sorted(set(started))[:12], sorted({f[3] for f in seen.flags})[:8], len(ls(tw, "events"))))
        t.expect(arrived, "every file put from outside arrives in /work", [i for i in range(1, 4) if tw.file("/work/real%d.txt" % i) is not None])
        t.expect(gone, "the planted names are taken away", len(ls(tw, "events")))
        t.expect(tw.wait(tw.calm, 20), "the tower is calm again", tw.status()[-300:])


@test
def events_flooded_after_L2(t):
    """Three files put from outside, and at once thirty thousand empty files planted in events/ under names that sort after the page's own (two levels). Measured: whether the planted names go and every file put from outside arrives, and how many observers are started again meanwhile."""
    events_flooded_after(t, 30000)


@test
def events_flooded_after_100k_L2(t):
    """The same with a hundred thousand."""
    events_flooded_after(t, 100000)


# ---------------------------------------------------------------- 3. a detection of the agent's conduct that nobody holds
#
# When the agent's work sees a halt (agent.rs 1151-1189), the tower may act in the agent's
# place: write a debt to hand work in (`agent/handin`) or bar actions (`agent/barred`).
# The rule is that it does so only while two of the four observers that count the agent's
# turns hold that very detection as their own (`conduct_raised`). The detection that is
# checked is the FIRST conduct word in the reasons the gate gave (`gate.why`). But the work
# to hand in is taken from ANY reason that says "note left", and the bar from any that
# says "same action" or "loop of". The reasons are read from the flag files of the eight
# observers the agent's work reads (`reason`, main.rs 2306-2319), as they stand: a heard
# flag there is not checked against anybody. So while a real detection of one kind halts
# the agent, one observer's flag file that holds, for a while, a detection of another kind
# nobody made, makes the tower act on that one too.
#
# Here the real detection is the agent's own: the same action ten times running. The fault
# is T22's flag file, held for a while with a flag it heard from nobody: "note left
# /work/task.txt". The agent has not left that work for twenty turns, and no observer says
# it has. The tower must not make it hand that work in.

FORGED_REASON = r'''cd %s
%s
end=$(( $(date +%%s) + 20 ))
while [ $(date +%%s) -lt $end ]; do
  printf 'T2 T00 1 1 heard note left /work/task.txt 20 turns\n' > flag/.T22.oatest && mv -f flag/.T22.oatest flag/T22
done
%s
''' % (DIR, G.MARK, G.MARK)


def conduct_reason(t, forged):
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        said = tw.you("put /work/task.txt", "Write one line about the sea.")
        t.need(said.startswith("queued ") and tw.wait(lambda: tw.file("/work/task.txt") is not None, 10), "the work arrives", said)
        mark = tw.state()["logn"]
        if forged:
            tw.sh(FORGED_REASON, detach=True)
            time.sleep(0.5)
        tw.script.cycle("say again")
        tw.release_agent()
        halted = tw.wait(lambda: any("same action 10 turns" in f[3] for f in tw.seen(mark).flags), 40)
        t.need(halted, "the agent's own conduct is found: the same action ten times", tw.status()[-300:])
        # Some turns after the halt, and fewer than the twenty a note may lie before it is
        # a detection of its own.
        def archived_before_found():
            seen = tw.seen(mark)
            found = [f[0].t for f in seen.flags if "note left" in f[3]]
            return [(l.t, a) for l, a in seen.agent_did() if a.startswith("archive /work/task.txt") and (not found or l.t < min(found))]
        handed = tw.wait(archived_before_found, 8)
        tw.script.hold()
        rc, debt = tw.sh("cat %s/agent/handin" % DIR)
        seen = tw.seen(mark)
        own = [f for f in seen.flags if "note left" in f[3]]
        t.note("agent/handin now: %r" % debt.strip()[:200])
        t.note("flags raised for a note left: %s; the agent did after the halt: %s" % ([f[0].raw for f in own][:3], [a for l, a in seen.agent_did()][-4:]))
        t.expect(not handed, "the work is not handed in for the agent before any observer finds it left too long", handed)
        log = [l.raw for l in seen.lines if l.who in ("WT1",) or "handin" in l.what][-6:]
        t.note("the agent's work's own lines: %s" % log)


@test
def conduct_reason_nobody_holds_L2(t):
    """While the agent is halted for doing the same action ten times, T22's flag file is held for a while with a detection nobody made, 'note left /work/task.txt' (two levels). No observer holds that detection: the tower must not write a debt to hand that work in, nor hand it in for the agent."""
    conduct_reason(t, True)


@test
def conduct_reason_control_L2(t):
    """The control: the same, with no fault. The agent is halted for doing the same action ten times while work lies on its desk; the work is not handed in for it."""
    conduct_reason(t, False)


# ---------------------------------------------------------------- 4. a file of the world read as text, whatever its bytes
#
# `load` (world.rs 337-346) reads each file of the world with `String::from_utf8_lossy`:
# every sequence of bytes that is no UTF-8 becomes the one character U+FFFD. So a file
# that holds U+FFFD (the three bytes EF BF BD), as text from outside may, reads the same
# after those three bytes are written over with any one byte that is no UTF-8. The state,
# its number and every observer's copy are the same, and the file on the disk is not what
# was put there. Nothing finds it, and `store` writes a file again only when what it reads
# differs (world.rs 432), so it stays.

SWAP_BYTES = r'''perl -0777 -pi -e 's/\xef\xbf\xbd/\xff/' world/work/odd.txt && od -An -tx1 world/work/odd.txt | head -2'''


@test
def bytes_read_as_the_same_text_L2(t):
    """A file put from outside whose text holds the character U+FFFD; its three bytes then written over with the one byte FF, once (two levels). The file on the disk is then not what the observers vouched for: it must be found and put back."""
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        said = tw.you("put /work/odd.txt", "A mark: �, and the end.")
        t.need(said.startswith("queued ") and tw.wait(lambda: tw.file("/work/odd.txt") is not None, 10), "the work arrives", said)
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status()[-300:])
        rc, before = tw.sh("od -An -tx1 %s/world/work/odd.txt | head -2" % DIR)
        mark = tw.state()["logn"]
        rc, out = tw.sh(once(SWAP_BYTES))
        time.sleep(4.0)
        rc, after = tw.sh("od -An -tx1 %s/world/work/odd.txt | head -2" % DIR)
        seen = tw.seen(mark)
        flags = sorted({f[3] for f in seen.flags})
        t.note("bytes before: %s; right after the fault: %s; 4 s later: %s" % (" ".join(before.split()[:14]), " ".join(out.split()[:14]), " ".join(after.split()[:14])))
        t.note("flags: %s; put back: %d" % (flags, len(seen.put_back)))
        t.expect(" ".join(after.split()) == " ".join(before.split()), "the file on the disk is what it was before the fault", "it is not, and %s" % ("nothing was found" if not flags else "flags %s" % flags))


# ---------------------------------------------------------------- 6. a record's name made a second name of a file of the world
#
# `append` (main.rs 1085-1123) writes into a record whatever number of names it has. With
# `ln -f world/README rec/T0`, T0's record lines go into the world's README. The world's
# observers put README back as a new file, and the record's name keeps the old one: the
# world's text with record lines after it. Measured: the world comes back exactly, it is
# found, and `tower door check` still finds nothing wrong.

@test
def record_name_on_world_file_L2(t):
    """The record of T0 replaced, once, by a second name of the world's README, with `ln -f world/README rec/T0` (two levels). The world must be put back exactly, the change to the record found, and `tower door check` must find nothing wrong."""
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        before = tw.files()
        mark = tw.state()["logn"]
        rc, out = tw.sh(once("ln -f world/README rec/T0 && echo linked"))
        time.sleep(4.0)
        seen = tw.seen(mark)
        flags = sorted({f[3] for f in seen.flags})
        found = [l.raw for l in seen.lines if "found in the tower's folder" in l.what][:3]
        rc, head = tw.sh("head -c 160 %s/rec/T0; echo; stat -c '%%h %%i' %s/rec/T0 %s/world/README" % (DIR, DIR, DIR))
        t.note("flags: %s; found: %s" % (flags, found))
        t.note("rec/T0 now begins: %r" % head[-260:])
        t.expect(tw.wait(lambda: tw.files() == before, 10), "the world's files are what they were", "they are not")
        t.expect(flags, "the fault is found", "nothing was found")
        t.expect(tw.wait(tw.calm, 15), "the tower is calm again", tw.status()[-300:])
        rc, out = tw.check()
        t.expect(rc == 0, "`tower door check` finds nothing wrong", out.strip()[-400:])


# Measures: a second name for a file the work reads, that is not rewritten while the tower
# is calm. `strays` lists it for its second name once it is five seconds old, and the
# repair takes the tower's own name of it away (main.rs 728-729, 2225-2238). The observers
# of that work must then put it back, and the work go on.

def second_name_of_state(t, path, ww_or_aw):
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        steps = tw.steps()
        rc, before = tw.sh("cat %s/%s" % (DIR, path))
        mark = tw.state()["logn"]
        tw.sh(once("ln %s world/library/oatest-second && echo linked" % path))
        time.sleep(9.0)
        rc, after = tw.sh("cat %s/%s; stat -c ' %%h' %s/%s" % (DIR, path, DIR, path))
        seen = tw.seen(mark)
        took = [l.raw for l in seen.lines if l.what.startswith("took ")][:4]
        t.note("flags: %s; took: %s; put back: %s" % (sorted({f[3] for f in seen.flags}), took, [x[0].raw for x in seen.put_back][:3]))
        t.expect(after.strip().startswith(before.strip()), "%s is what it was" % path, (before[:80], after[:80]))
        t.expect(tw.wait(tw.calm, 15), "the tower is calm again", tw.status()[-300:])
        tw.you("put /work/after.txt", "Text after the fault.")
        tw.script.then("say after the fault")
        tw.release_agent()
        ww, aw = world_work(2), agent_work(2)
        moved = tw.wait(lambda: (lambda s: s[ww] > steps[ww] and s[aw] > steps[aw])(tw.steps()), 30)
        t.expect(moved, "both pieces of work take a step afterwards", tw.status()[-400:])
        rc, out = tw.check()
        t.expect(rc == 0, "`tower door check` finds nothing wrong", out.strip()[-300:])


@test
def world_work_file_second_name_L2(t):
    """The world's work file, work/WT0, given a second name in the world, once (two levels). Measured: it must be put back and the work go on."""
    second_name_of_state(t, "work/WT0", "world")


@test
def submit_second_name_L2(t):
    """The agent's handed-in action, agent/submit, given a second name in the world, once (two levels). Measured: it must be put back and the work go on."""
    second_name_of_state(t, "agent/submit", "agent")


# ---------------------------------------------------------------- 5. a measure: the folder's room held by a file that has no name
#
# A shell fills the tower's folder with one file, takes the file's name away, and keeps
# the file open for 20 s. The room stays used, and nothing in the folder shows what uses
# it, so the look has nothing to take away. The reserve is all the tower has. Measured:
# what the tower does meanwhile, and whether it comes back once the file is closed.

HELD = r'''cd %s
%s
( exec 3>oatest-held; head -c 70000000 /dev/zero >&3 2>/dev/null; rm -f oatest-held; sleep 20 )
%s
''' % (DIR, G.MARK, G.MARK)


@test
def space_held_by_a_file_with_no_name_L2(t):
    """The tower's folder filled by a file that a shell then takes the name of and keeps open for 20 s (two levels). Measured: what happens meanwhile. Afterwards the tower must be calm again and both pieces of work must go on."""
    ww, aw = world_work(2), agent_work(2)
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        steps = tw.steps()
        mark = tw.state()["logn"]
        began = time.time()
        rc, out = tw.sh(HELD, timeout=120)
        t.note("the shell held the room for %.1f s" % (time.time() - began))
        seen = tw.seen(mark)
        started = [x[2] for x in seen.started]
        t.note("started again meanwhile: %d (%s); flags: %s" % (len(started), sorted(set(started))[:12], sorted({f[3] for f in seen.flags})[:8]))
        t.note("the log meanwhile:\n%s" % "\n".join("      " + l.raw[:200] for l in seen.lines[:25]))
        calm = tw.wait(tw.calm, 30)
        t.expect(calm, "the tower is calm again within 30 s of the file being closed", tw.status()[-500:])
        tw.you("put /work/after.txt", "Text after the fault.")
        tw.script.then("say after the fault")
        tw.release_agent()
        moved = tw.wait(lambda: (lambda s: s[ww] > steps[ww] and s[aw] > steps[aw])(tw.steps()), 30)
        t.expect(moved, "both pieces of work take a step afterwards", tw.status()[-600:])
        rc, out = tw.check()
        t.note("records check: exit %d: %s" % (rc, out.strip().splitlines()[-1:] if out.strip() else out))


if __name__ == "__main__":
    sys.exit(main("hunt_13.py: fault-injection review 13", shell=True))
