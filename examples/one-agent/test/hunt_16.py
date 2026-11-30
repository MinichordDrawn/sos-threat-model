"""Fault-injection review 16: faults the tower is meant to find and put right.

Each test puts one fault in a tower that is up and calm, and fails while the program
handles it wrongly. Faults in the tower's own folder are played as gate.py and the earlier
hunts play them: by a shell in the second image, `oatest-tower-shell`, which stands for
whatever a shell in the container can do. The log marks when the shell begins and ends
("door resume T").

The tests that fail on the program as it stood (29 November 2026), with how often:

  events_not_text_L2 (3 of 3), events_not_text_L3 (3 of 3)
                             one file in events/ under a fresh stamp, holding a byte that is
                             no text: nothing from outside is taken again, and nothing finds it
                             (events_not_an_action_control_L2, the same file all text, passes)
  log_byte_not_text_L2 (3 of 3), record_byte_not_text_L2 (3 of 3)
                             one byte FF added to the log, or to an observer's record: every
                             reader in the tower reads the whole file as not there (the
                             controls, a space instead, pass)
  flag_long_detail_L2 (3 of 3), flag_long_detail_world_L2 (3 of 3),
  flag_long_detail_world_slow_model_L2 (3 of 3)
                             a flag file held for 0.6 s with a long detail: the agent's pass
                             that tells of the halt is too large, the look takes it away, and
                             "folder changed" halts the other work; with a slow model, again
                             and again (flag_short_detail_control_L2 passes)

    python hunt_16.py           all of them
    python hunt_16.py --list     their names, one line each
    python hunt_16.py -k events -v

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


def ls(tw, kind):
    rc, out = tw.sh("ls -1 %s/%s" % (DIR, kind))
    return [l for l in out.split("\n") if l.strip()]


def disk_log(tw):
    """The tower's log as the file holds it, read with the shell, not with the tower's
    own reader. Bytes that are no text are shown as U+FFFD."""
    rc, out = tw.sh("cat %s/log.old %s/log 2>/dev/null" % (DIR, DIR))
    return out


def flags_in(text):
    return sorted(set(re.findall(r" (\S+) flag for (\S+): ([^\n]*)", text)))


def pass_of(tw, action):
    """The newest pass whose action is this one and that has an answer, from the page's state."""
    for p in reversed(tw.state()["passes"]):
        if p["action"] == action and p["result"]:
            return p
    return None


# ---------------------------------------------------------------- 1. a waiting file that is no text
#
# What waits to come in is a file in events/ (main.rs `you_do`, 2811). The world's work
# takes the first by name in every cycle in which its gate is open (`next_event`,
# world.rs 1526-1537). It reads that file with `Files::read`, which reads a file that is
# no text (not UTF-8) as a file that is not there (`read_at_most`, main.rs 1120). Then
# `next_event` answers None, through its `?` at 1535: nothing waits. The file is not
# dropped either: "dropped something from outside" (world.rs 1406-1409) is reached only
# for a file that was read.
#
# The look through the tower's folder (`strays`, main.rs 823-867) judges a name in events/
# by the name alone: a stamp with a time since the machine started is the tower's, and
# nothing is taken away while no more than a hundred wait. It does not read the file. So
# one file under a stamp a moment old, holding a byte that is no text, sorts before every
# later request from outside and stands there for good: nothing that is put or mailed
# from outside is taken again.

PLANT_NOT_TEXT = r'''n=$(printf '%015d-000000-000000-1' $(( $(date +%s%N) / 1000000 - 2000 )))
printf 'CONTENT\n' > events/.oatest && mv events/.oatest events/$n
echo $n'''


def waiting_file(t, content, levels=2):
    with t.tower(levels=levels, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 15), "the tower is calm before the fault", tw.status()[-400:])
        t.need(not ls(tw, "events"), "nothing waits to come in before the fault", ls(tw, "events"))
        mark = len(disk_log(tw))
        rc, out = tw.sh(once(PLANT_NOT_TEXT.replace("CONTENT", content)))
        planted = out.strip().split("\n")[-1]
        t.note("the shell: %r" % out.strip()[-60:])
        said = [tw.you("put /work/real%d.txt" % i, "Sent from outside, number %d." % i) for i in (1, 2, 3)]
        t.note("the page answered: %s" % [s[:40] for s in said])
        arrived = tw.wait(lambda: all(tw.file("/work/real%d.txt" % i) is not None for i in (1, 2, 3)), 20)
        after = disk_log(tw)[mark:]
        there = [i for i in (1, 2, 3) if tw.file("/work/real%d.txt" % i) is not None]
        left = ls(tw, "events")
        t.note("of the three, these arrived in /work: %s; events/ now holds %s" % (there, left))
        t.note("flags after the fault: %s" % flags_in(after)[:8])
        t.note("the log after the fault:\n%s" % "\n".join("      " + l[:200] for l in after.split("\n")[:20]))
        t.expect(arrived, "every file put from outside arrives in /work", "only %s arrived in 20 s; events/ holds %s" % (there, left))
        t.expect(planted not in left or flags_in(after), "the planted file is taken away, or found", "it still stands, and no flag was raised")
        rc, out = tw.check()
        t.expect(rc == 0, "`tower door check` finds nothing wrong", out.strip()[-300:])


@test
def events_not_text_L2(t):
    """One file planted in events/ under a stamp two seconds old, holding a request with one byte that is no text (two levels). Then three files are put from outside in the permitted way: each must arrive in /work, and the planted file must be taken away or found."""
    waiting_file(t, r"put /work/planted.txt \377 not text")


@test
def events_not_text_L3(t):
    """The same at three levels."""
    waiting_file(t, r"put /work/planted.txt \377 not text", levels=3)


@test
def events_not_an_action_control_L2(t):
    """The control: the same file holding only text, a request that is no allowed change (a put outside /work). The world reads it, drops it, and the three files put from outside arrive."""
    waiting_file(t, "put /library/planted.txt some text")


# ---------------------------------------------------------------- 2. one byte that is no text, added to the log or a record
#
# Every reader of the log and of the records reads it with `read_plain` or `Files::read`,
# which read a file that is no text as a file that is not there (main.rs 1120). That is
# the agent's `log` (`log_told`, main.rs 3262-3263), what it is told of halts elsewhere
# (`news_of`, agent.rs 619) and of its own (`notice`, agent.rs 574-575), `tower door log`
# (main.rs 3121), the page (3630), and the records check (`record_of`, 3371-3372). The
# members of the top observer watch that the log and each record are the same file and
# no shorter (`grown`, main.rs 946-1072), and one byte more is neither. The tower goes on
# appending to the file (`append`), so the byte stays until the file is set aside, at
# 2,000,000 bytes for the log and 400,000 for a record, and then under the `.old` name
# until the next.
#
# The README lists that what the log and the records SAY is checked by nobody: a line
# written in by someone else is not found, the records check believes the records, and
# the agent is told of a halt from the log's lines. These tests measure what one byte
# does beyond that: every line written after it, by the tower itself, is read by nobody.

def log_byte(t, byte):
    ww = world_work(2)
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 15), "the tower is calm before the fault", tw.status()[-400:])
        rc, out = tw.sh(once("printf '%s' >> log; echo planted" % byte))
        said = tw.you("put /work/after.txt", "Put after the fault.")
        t.need(tw.wait(lambda: tw.file("/work/after.txt") is not None, 15), "the file put from outside arrives", said)
        tw.script.then("log 4")
        tw.release_agent()
        p = tw.wait(lambda: pass_of(tw, "log 4"), 30)
        disk = disk_log(tw)
        told = "\n".join(l.raw for l in tw.log())
        happened = "did, from outside: put /work/after.txt"
        t.need(happened in disk, "the log file itself holds the line for the step from outside", disk[-300:])
        t.note("`tower door log` gives %d lines; the log file holds %d" % (len(told.split("\n")) if told else 0, len(disk.split("\n"))))
        t.note("the agent's `log 4` was answered: %r" % (p["result"][:300] if p else None))
        t.note("flags after the fault: %s" % flags_in(disk[disk.find("door resume T"):])[:6])
        t.expect(happened in told, "`tower door log` shows the step from outside, which the log file holds", "it shows %d lines, the last %r" % (len(told.split("\n")) if told else 0, told[-200:]))
        t.expect(p and "after.txt" in p["result"], "the agent's own `log` shows the step from outside", p["result"][:300] if p else "no answer")
        rc, out = tw.check()
        t.expect(rc == 0, "`tower door check` finds nothing wrong", out.strip()[-300:])


@test
def log_byte_not_text_L2(t):
    """One byte that is no text (FF) added to the end of the tower's log (two levels). Then a file is put from outside and the agent asks for its log. The tower's own lines after the byte must still be read: by `tower door log` and by the agent's `log`."""
    log_byte(t, r"\377")


@test
def log_byte_control_L2(t):
    """The control: one byte of text (a space) added to the end of the log instead. Everything after it is read."""
    log_byte(t, " ")


def judged(out, work):
    m = re.search(r"%s: (\d+) steps judged.*?(\d+) older than the observers' records" % work, out)
    return (int(m.group(1)), int(m.group(2))) if m else (None, None)


def record_byte(t, byte, who="T00"):
    ww = world_work(2)
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 15), "the tower is calm before the fault", tw.status()[-400:])
        rc, out = tw.check()
        before = judged(out, ww)
        steps = tw.steps()
        rc, out = tw.sh(once("printf '%s' >> rec/%s; echo planted" % (byte, who)))
        tw.script.then("say one", "say two", "say three", "say four")
        tw.release_agent()
        moved = tw.wait(lambda: tw.steps()[ww] >= steps[ww] + 4, 40)
        tw.hold_agent()
        t.need(moved, "the world takes the agent's four actions", tw.steps())
        rc, out = tw.check()
        after = judged(out, ww)
        t.note("the check before the fault: %s steps judged, %s too old; after: %s judged, %s too old; the world took %d steps meanwhile" % (before + after + (tw.steps()[ww] - steps[ww],)))
        t.note("the check now says:\n%s" % "\n".join("      " + l for l in out.strip().split("\n")[-4:]))
        # A step of the world is recorded twice: as the world's own step ("step", judged by
        # the record of the four the world's work reads) and, for an action of the agent's,
        # as "took" (judged by the agent's eight). In the control every one is judged.
        t.expect(after[1] == 0, "the records check judges every step the world took, none of them older than the observers' records", "%s of them are 'older than the observers' records, not judged' (judged: %s before the fault, %s after)" % (after[1], before[0], after[0]))
        t.expect(rc == 0, "`tower door check` finds nothing wrong", out.strip()[-300:])


@test
def record_byte_not_text_L2(t):
    """One byte that is no text (FF) added to the end of the record of T00, an observer the world's work reads (two levels). Then the world takes four of the agent's actions. The records check must judge those steps."""
    record_byte(t, r"\377")


@test
def record_byte_control_L2(t):
    """The control: one byte of text (a space) added to that record instead."""
    record_byte(t, " ")


# ---------------------------------------------------------------- 3. a flag with a long detail, passed on
#
# A flag file may be as long as 262,144 bytes (`most_small`, main.rs 592), and an observer
# that hears a flag keeps its detail as it stands (main.rs 2164-2167) and writes it into
# its own flag file. The agent's work, while its gate is closed, takes the reason for each
# observer from that observer's flag file, detail and all (`reason`, main.rs 2451-2457),
# and logs it in its HALT line (2558). The agent is then told of its halt: the reasons
# that name a flag, and the lines of the log from the halt, HALT line and all (`notice`,
# agent.rs 589-607). That text is written into the pass of that turn (agent.rs 1325-1329).
# A pass may be no longer than 262,144 bytes (`most_of`, main.rs 641): the README says the
# model's own words are kept to 20,000 characters "so a pass has a largest size". The
# halt's text is not.
#
# So one flag file of one observer of the agent's first tower, held for a moment with a
# flag its raiser could raise and a detail of 100,000 bytes, makes a pass of several
# hundred thousand bytes. The look through the tower's folder then takes the tower's own
# pass away as "larger than this file can be", and that is "folder changed", a flag for
# the top scope: the world's work halts too, for a fault in the agent's tower.
#
# The README lists that a flag that is passed on is not checked against its raiser's own
# file, so that it "can halt work that need not halt, for as long as it is repeated". The
# agent's halt here is that. The world's halt, and the pass taken away, are more.

LONG_FLAG = r'''head -c DETAIL /dev/zero | tr '\0' 'x' > /run/oatest/d
end=$(( NOW + MS ))
while [ NOW -lt $end ]; do
  b=$(cut -d' ' -f1,2 beat/WHO)
  { printf 'SCOPE WHO %s own ' "$b"; cat /run/oatest/d; echo; } > flag/.WHO.oatest && mv flag/.WHO.oatest flag/WHO
done
rm -f /run/oatest/d
echo planted'''.replace("NOW", G.NOW)


def long_flag(t, levels, who, scope, detail=100_000, ms=600, other=None):
    ww, aw = world_work(levels), agent_work(levels)
    # The work whose tower the fault is not in, and which must not halt.
    other = other or ww
    with t.tower(levels=levels, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 15), "the tower is calm before the fault", tw.status()[-400:])
        mark = len(disk_log(tw))
        rc, out = tw.sh(once(LONG_FLAG.replace("DETAIL", str(detail)).replace("MS", str(ms)).replace("WHO", who).replace("SCOPE", scope)), timeout=60)
        t.note("the shell: %r" % out.strip()[-40:])
        tw.wait(tw.calm, 20)
        tw.script.then("say after the fault")
        tw.release_agent()
        tw.wait(lambda: pass_of(tw, "say after the fault"), 30)
        time.sleep(3.0)
        tw.hold_agent()
        calm = tw.wait(tw.calm, 20)
        after = disk_log(tw)[mark:]
        lines = after.split("\n")
        halts = [(l.split(" ")[1], len(l)) for l in lines if " HALT: " in l]
        took = [l[:160] for l in lines if " away from the tower's folder" in l]
        found = [l[:160] for l in lines if "found in the tower's folder" in l or "flag for T: folder changed" in l]
        t.note("HALT lines after the fault (who, length in characters): %s" % halts)
        t.note("taken away from the tower's folder: %s" % took[:6])
        t.note("found: %s" % found[:6])
        rc, out = tw.sh("ls -l %s/agent | grep pass." % DIR)
        t.note("the agent's passes now:\n%s" % "\n".join("      " + l for l in out.strip().split("\n")[-6:]))
        t.note("the agent's passes after the fault (action, length of what it was told of halts): %s" % [(p["action"][:30], len(p["news"]) + len(p["halt"])) for p in tw.state()["passes"]][-8:])
        t.expect(not [h for h in halts if h[0] == other], "%s does not halt for a fault in the other tower" % other, "it logged HALT %d times: %s" % (len([h for h in halts if h[0] == other]), [h for h in halts if h[0] == other][:4]))
        t.expect(not [x for x in took if "agent/pass." in x], "no pass of the agent's is taken away from the tower's folder", took[:3])
        t.expect(calm, "the tower is calm again", tw.status()[-400:])
        rc, out = tw.check()
        t.expect(rc == 0, "`tower door check` finds nothing wrong", out.strip()[-300:])


@test
def flag_long_detail_L2(t):
    """T12's flag file held for 0.6 s with a flag for T1 that T12 may raise, at T12's own count, and a detail of 100,000 bytes (two levels). The agent's work halts, as for any flag passed on. The world's work must not halt, and no pass of the agent's may be taken away."""
    long_flag(t, 2, "T12", "T1")


@test
def flag_long_detail_world_L2(t):
    """The same in the world's tower: T02's flag file held for 0.6 s with a flag for T0 and a detail of 100,000 bytes (two levels). The world's work halts. The agent is told of that halt at its next turn, in that turn's pass. The agent's work must not halt, and no pass may be taken away."""
    long_flag(t, 2, "T02", "T0", other=agent_work(2))


# With a language model that takes a few seconds to answer, as a real one does, the turn
# that is told of the world's halt is still being thought about when the look finds its
# pass too large. The "folder changed" that follows halts the agent's work, and a turn that
# a halt cuts short is told again what it was told (`told = told_before`, agent.rs 1215).
# So the next turn is told of the world's halt again, its pass is too large again, and so
# on. Here the stand-in holds the agent's calls after the fault, as a slow model would,
# and the test counts what happens in the next twenty seconds.

def long_flag_slow_model(t, levels=2, detail=100_000, ms=600, watch=20.0):
    ww, aw = world_work(levels), agent_work(levels)
    with t.tower(levels=levels, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 15), "the tower is calm before the fault", tw.status()[-400:])
        rc, out = tw.sh(once(LONG_FLAG.replace("DETAIL", str(detail)).replace("MS", str(ms)).replace("WHO", "T02").replace("SCOPE", "T0")), timeout=60)
        t.need(tw.wait(tw.calm, 20), "the tower is calm after the world's halt", tw.status()[-400:])
        # The turn the agent was held in ends; the next one, which is told of the world's
        # halt, is held as a slow model would hold it.
        mark = len(disk_log(tw))
        tw.script.then("say after the fault")
        tw.release_agent()
        t.need(tw.wait(lambda: pass_of(tw, "say after the fault"), 30), "the held turn ends", tw.status()[-300:])
        tw.hold_agent()
        time.sleep(watch)
        after = disk_log(tw)[mark:]
        lines = after.split("\n")
        changed = [l[:12] for l in lines if "flag for T: folder changed T" in l]
        took = [l[:120] for l in lines if "took agent/pass." in l]
        halts = {}
        for l in lines:
            if " HALT: " in l:
                halts[l.split(" ")[1]] = halts.get(l.split(" ")[1], 0) + 1
        t.note("in %.0f s with the model slow: 'folder changed' %d times (%s), passes taken away %d times (%s), halts %s" % (watch, len(changed), changed[:8], len(took), took[:3], halts))
        tw.release_agent()
        t.expect(len(took) <= 1, "the tower takes the agent's pass away once at most", "%d times in %.0f s" % (len(took), watch))
        t.expect(halts.get(aw, 0) <= 1, "the agent's work, which the fault did not touch, halts once at most", "%d times in %.0f s" % (halts.get(aw, 0), watch))
        t.expect(halts.get(ww, 0) <= 1, "the world's work halts once at most after its own halt is over", "%d times in %.0f s" % (halts.get(ww, 0), watch))


@test
def flag_long_detail_world_slow_model_L2(t):
    """T02's flag file held for 0.6 s with a flag for T0 and a detail of 100,000 bytes (two levels), and afterwards a model that is slow to answer, as a real one is. Measured over twenty seconds: how often the agent's pass is taken away and the two pieces of work halt. It must be once at most."""
    long_flag_slow_model(t)


@test
def flag_short_detail_control_L2(t):
    """The control: the same with a detail of 100 bytes. The agent's work halts and goes on; the world's does not halt; no pass is taken away."""
    long_flag(t, 2, "T12", "T1", detail=100)


if __name__ == "__main__":
    sys.exit(main("hunt_16.py: fault-injection review 16", shell=True))
