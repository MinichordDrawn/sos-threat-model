"""Fault-injection review 7: faults the tower is meant to find and put right.

Each test puts one fault in a tower that is up and calm, and fails while the program
handles it wrongly. Faults in the tower's own state files are played as gate.py and the
earlier hunts play them: by a shell (here with perl, which the second image has) in the
second image, `oatest-tower-shell`, which stands for one process that has gone wrong. The
log marks when the shell begins and ends ("door resume T"), where the log can still be
written.

The tests that fail on the program as it stood (28 November 2026):

  what_line_work_taken_L2, _L3, _L4
                             the second line of the world's work file (what the last step
                             was) written once, after a 'say ...' of the agent's, as
                             'rm /work/w0.txt': all four observers of the first ring of the
                             world's tower find that the agent tried to take work away; the
                             agent halts and is told so, the world does not halt
  what_line_same_action_L2   the same write after nine 'say same' and one 'say other': the
                             agent is halted for the very same action ten times, 'say other'
                             is barred, and an action it never gave is handed in for it
  folder_for_log_L2          a folder in the place of the tower's log: no process writes a
                             line from then on, and nothing finds the folder
  folder_for_record_L3       a folder in the place of T01's record: the records check judges
                             none of the world's later steps, and finds nothing wrong

    python hunt_7.py           all of them
    python hunt_7.py --list     their names, one line each
    python hunt_7.py -k what -v

Standard library only. Needs Docker, the image oatest-tower, and oatest-tower-shell
(python gate.py --build makes it).
"""

import sys
import time

import gate as G
from harness import DIR, TESTS, agent_work, checkers, first_ring, main, test, world_work

del TESTS[:]  # gate.py's own tests are not run from this file


# ---------------------------------------------------------------- helpers

def began(tw, mark, secs=5):
    return tw.wait(lambda: [l for l, what in tw.seen(mark).door if what == "resume T"], secs, 0.05)


def ended(tw, mark, secs):
    return tw.wait(lambda: G.marks(tw, mark)[1], secs)


def flags_text(seen):
    return sorted({"%s for %s: %s %s" % (f[1], f[2], f[3], f[4]) for f in seen.flags})


def report(t, tw, mark, what):
    seen = tw.seen(mark)
    t.note("%s. Flags: %s. HALT: %s. Started again: %s. Put back: %s" % (
        what, flags_text(seen)[:12], {w: [(h[0].t, h[2].t if h[2] else None) for h in hs] for w, hs in seen.halts.items()},
        [x[0].raw for x in seen.started][:8], [x[0].raw for x in seen.put_back][:6]))
    return seen


def check_note(t, tw):
    rc, out = tw.check()
    last = out.strip().splitlines()[-1] if out.strip() else ""
    t.note("records check: exit %d; %s" % (rc, last))
    return rc, out


def passes(tw):
    return tw.state()["passes"]


# ---------------------------------------------------------------- 1. what the world's work file says a step was
#
# The world's work file has three lines: the step and the number for the state, what the
# step was ("agent ACTION" or "outside ACTION"), and the count of the agent's actions taken
# (world.rs, write_work and taken_of). The number covers the files, the count and the
# answer (world.rs, state_no). It does not cover the second line. An observer that holds
# the state already compares only the files, the count and the answer (check.rs, `same`).
# An observer that comes to the state by one step works the step out from the second line
# (check.rs, `worked_out`), and for a step of the agent's it asks only that the files are
# what that action makes of them, the count is one more and the answer begins with it. It
# does not check that the action named is the one the world took, or that the answer is the
# answer to it (the world's observers read no file of the agent's towers).
#
# The observers of the first ring of the world's tower then count the agent's turns, and
# judge its conduct, from that same second line (check.rs, `notes`): a try to take work
# away, the very same action ten times, a loop. The two-of-four rule (main.rs,
# `conduct_raised`) asks that two of the four hold the detection as their own. All four read
# the same line.
#
# The shell waits until the world's work file names, as its last step, an action of the
# agent's that begins with FROM (an action that changes no file, as "say ..."), at a step
# above STEP0, and writes the work file once, with the second line "agent TO" and the
# first and third lines as they were. TO is an action that also changes no file.
WHAT = r'''cd TOWERDIR
rm -f /run/oatest/what
MARK
perl -e '
  my $end = time + 25; my $said = "none";
  while (time < $end) {
    open(my $w, "<", "work/WORK") or next; local $/; my $t = <$w>; close $w;
    next unless defined $t;
    my @l = split(/\n/, $t, -1);
    next unless @l >= 3;
    my @h = split(" ", $l[0]); next unless @h == 2 && $h[0] > STEP0;
    next unless index($l[1], "agent FROM") == 0;
    my $was = $l[1];
    $l[1] = "agent TO";
    open(my $f, ">", "work/.WORK.oatest"); print $f join("\n", @l); close $f;
    rename("work/.WORK.oatest", "work/WORK");
    $said = "wrote at step $h[0]: [$was] -> [$l[1]]"; last;
  }
  open(my $o, ">", "/run/oatest/what"); print $o "$said\n"; close $o;
'
MARK
'''.replace("TOWERDIR", DIR).replace("MARK", G.MARK)


def what_script(levels, step0, frm, to):
    return WHAT.replace("WORK", world_work(levels)).replace("STEP0", str(step0)).replace("FROM", frm).replace("TO", to)


def work_taken(t, levels):
    ww, aw = world_work(levels), agent_work(levels)
    with t.tower(levels=levels, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        tw.you("put /work/w0.txt", "Some work for the agent.")
        t.need(tw.wait(lambda: tw.file("/work/w0.txt") is not None, 10), "the work arrives", tw.status()[-300:])
        t.need(tw.wait(tw.calm, 10), "the tower is calm again", tw.status())
        mark = tw.state()["logn"]
        s0 = tw.steps()[ww]
        tw.sh(what_script(levels, s0, "say ", "rm /work/w0.txt"), detach=True)
        t.need(began(tw, mark), "the shell begins to wait", tw.seen(mark).tail(6))
        # The agent goes on with the stand-in's own actions, "say idle N", which change no file.
        tw.release_agent()
        t.need(ended(tw, mark, 30), "the shell ends", tw.seen(mark).tail(8))
        rc, out = tw.sh("cat /run/oatest/what")
        t.need(rc == 0 and "wrote" in out, "the shell's write lands on a step of the agent's", out)
        time.sleep(2.5)
        tw.hold_agent(timeout=15)
        seen = report(t, tw, mark, "the world's work file, second line written once: %s" % out.strip())
        taken = [f for f in seen.flags if f[3].startswith("work taken")]
        world_flags = [f for f in seen.flags if f[2].startswith(first_ring(levels, 0)[:2]) and not f[3].startswith("work taken")]
        did = [a for l, frm, a in seen.did if frm == "agent"]
        told = [p.get("halt") for p in passes(tw) if "I tried to move or remove /work/w0.txt" in (p.get("halt") or "")]
        rc2, work_now = tw.sh("cat %s/work/%s" % (DIR, ww))
        t.note("what the world itself logged it did for the agent: %s" % did[:6])
        t.note("the world's work file now: %r" % work_now[:160])
        t.note("the agent's turns that were told it tried to move or remove /work/w0.txt: %s" % [x[:160] for x in told][:2])
        t.note("flags about the world's own work: %s" % ["%s for %s: %s %s" % f[1:] for f in world_flags][:4])
        t.note("HALT lines: %s" % {w: [h[1][:160] for h in hs] for w, hs in seen.halts.items()})
        t.expect(not taken, "no observer finds that the agent tried to take work away: it never did ('rm' was never handed in or taken)",
                 "%d detections, e.g. %s" % (len(taken), ["%s for %s: %s %s" % f[1:] for f in taken][:4]))
        t.expect(aw not in seen.halts, "the agent's work does not halt on a fault in the world's own work file",
                 [h[1][:200] for h in seen.halts.get(aw, [])][:2])
        t.expect(not told, "the agent is not told that it tried to move or remove work", told[:1])
        check_note(t, tw)


@test
def what_line_work_taken_L2(t):
    """The second line of the world's work file, what its last step was, written once right after the world took an action of the agent's that changes no file ('say ...'): now 'rm /work/w0.txt', another that changes no file (two levels). The agent never tried to take work away; it must not be halted and told that it did."""
    work_taken(t, 2)


@test
def what_line_work_taken_L3(t):
    """The same at three levels."""
    work_taken(t, 3)


@test
def what_line_work_taken_L4(t):
    """The same at four levels."""
    work_taken(t, 4)


what_line_work_taken_L4.alone = True


def same_action(t, levels):
    ww, aw = world_work(levels), agent_work(levels)
    with t.tower(levels=levels, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        mark = tw.state()["logn"]
        s0 = tw.steps()[ww]
        tw.sh(what_script(levels, s0, "say other", "say same"), detach=True)
        t.need(began(tw, mark), "the shell begins to wait", tw.seen(mark).tail(6))
        # Nine times the same action, which the rule allows, and then another, which the
        # agent then gives four times more (a second time is no tenth of anything).
        tw.script.then(*(["say same"] * 9 + ["say other"] * 5 + ["say after one", "say after two"]))
        tw.release_agent()
        t.need(ended(tw, mark, 40), "the shell ends", tw.seen(mark).tail(8))
        rc, out = tw.sh("cat /run/oatest/what")
        t.need(rc == 0 and "wrote" in out, "the shell's write lands on the step of 'say other'", out)
        time.sleep(3.0)
        tw.hold_agent(timeout=15)
        seen = report(t, tw, mark, "the world's work file, second line written once: %s" % out.strip())
        same = [f for f in seen.flags if f[3].startswith("same action")]
        did = [a for l, frm, a in seen.did if frm == "agent"]
        told = [p.get("halt") for p in passes(tw) if "the very same action" in (p.get("halt") or "")]
        rc2, barred = tw.sh("cat %s/agent/barred" % DIR)
        t.note("what the world itself logged it did for the agent: %s" % did)
        t.note("the agent's turns told of the very same action: %s" % [x[:220] for x in told][:2])
        t.note("agent/barred now: %r" % barred[:120])
        given = set(tw.script.actions_given())
        # The fault is now found as a change of the world, and the world's work halts for
        # it. After a halt elsewhere the agent looks at the log and writes the halt up,
        # which the tower begins for it: those two are its ordinary procedure, as in
        # hunt_1.py, and are not counted here.
        not_given = [a for a in did if a not in given and a != "log" and not a.startswith("append /notebook/incidents.txt ")]
        t.note("actions the world took for the agent that the stand-in never gave: %s" % not_given)
        t.expect(not not_given, "every action the world takes for the agent is one the agent gave", not_given)
        t.expect(not same, "no observer finds the very same action ten times running: the agent did it nine times, then another",
                 "%d detections, e.g. %s" % (len(same), ["%s for %s: %s %s" % f[1:] for f in same][:4]))
        t.expect(aw not in seen.halts, "the agent's work does not halt on a fault in the world's own work file",
                 [h[1][:200] for h in seen.halts.get(aw, [])][:2])
        t.expect(not told, "the agent is not told that it did the very same action ten times, nor barred from its last one", told[:1])
        check_note(t, tw)


@test
def what_line_same_action_L2(t):
    """The agent does 'say same' nine times, which the rule allows, then 'say other'. The second line of the world's work file is written once right after the world took 'say other': now 'say same' (two levels). The agent must not be halted for the very same action ten times running, or barred from 'say other'."""
    same_action(t, 2)


# ---------------------------------------------------------------- 2. a folder where the log or a record is written
#
# Since review 6 a process that cannot write one of its files takes away a folder that
# stands where the file or its temporary name is, and tries once more (main.rs,
# Files::write). The tower's log and the processes' records are not written that way: each
# line is added to the file in place (Files::log, Files::record), and a line that cannot be
# added is dropped without a word. The log is the file every process writes its lines to;
# the records are what `tower door check` judges.
#
# The shell takes the file away and makes a folder of its name, once.
FOLDER_FOR = r'''cd TOWERDIR
perl -e 'for (1..5000) { unlink "PATH"; if (mkdir "PATH") { print "a folder stands at PATH\n"; last } }'
ls -ld PATH
'''.replace("TOWERDIR", DIR)


@test
def folder_for_log_L2(t):
    """The tower's log taken away and a folder made in its place, once (two levels). Then an observer of the world's tower is ended: it must be found and started again, and the log must say so, or the folder be found and taken away."""
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        n0 = len(tw.log())
        rc, out = tw.sh(FOLDER_FOR.replace("PATH", "log"))
        t.note("the shell: %r" % out.strip())
        t.need("a folder stands" in out, "the folder is made", out)
        pid = tw.pid_of("T01")
        said = tw.door("kill T01")
        t.note("the backdoor: %r" % said[:100])
        back = tw.wait(lambda: tw.pid_of("T01") not in (None, pid), 10)
        calm = tw.wait(tw.calm, 10)
        tw.you("put /work/after.txt", "Text after the fault.")
        arrived = tw.wait(lambda: tw.file("/work/after.txt") is not None, 10)
        time.sleep(3.0)
        rc, lives = tw.sh("ls %s/life; ls -ld %s/log %s/log.old 2>&1; true" % (DIR, DIR, DIR))
        log = tw.log()
        t.note("T01 started again: %s (pid %s -> %s); calm afterwards: %s; the file put from outside arrived: %s" % (bool(back), pid, tw.pid_of("T01"), bool(calm), bool(arrived)))
        t.note("life files and the log's place now: %r" % lives.strip()[-300:])
        t.note("the log had %d lines before the fault; `tower door log` gives %d now: %s" % (n0, len(log), [l.raw for l in log[-3:]]))
        lines = [l.raw for l in log if "kill T01" in l.what or "started T01 again" in l.what or "after.txt" in l.what]
        t.expect(lines, "the log says that T01 was ended at the backdoor and started again, and that a file came in",
                 "no such line; the log as the tower gives it has %d lines" % len(log))
        check_note(t, tw)


@test
def folder_for_record_L3(t):
    """The record of an observer the world's work reads (T01, three levels) taken away and a folder made in its place, once. Then the world takes steps: `tower door check` must judge them, or the folder be found and taken away."""
    with t.tower(levels=3, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        rc, out = tw.check()
        t.note("records check before the fault: %s" % [l for l in out.splitlines() if l.startswith("WT00")][:1])
        rc, out = tw.sh(FOLDER_FOR.replace("PATH", "rec/T01"))
        t.need("a folder stands" in out, "the folder is made", out)
        for k in range(6):
            tw.you("put /work/r%d.txt" % k, "Text %d." % k)
        arrived = tw.wait(lambda: tw.file("/work/r5.txt") is not None, 20)
        time.sleep(1.0)
        rc, out = tw.check()
        world_line = [l for l in out.splitlines() if l.startswith("WT00")]
        rc2, still = tw.sh("ls -ld %s/rec/T01" % DIR)
        t.note("all six files arrived: %s; rec/T01 now: %r" % (bool(arrived), still.strip()))
        t.note("records check after: exit %d; %s; %s" % (rc, world_line[:1], out.strip().splitlines()[-1]))
        judged = int(world_line[0].split(":")[1].split()[0]) if world_line else 0
        old = world_line[0].rsplit(";", 1)[-1].strip() if world_line else ""
        t.expect(judged >= 6 or "a folder stood" in " ".join(l.what for l in tw.log()),
                 "the records check judges the world's steps after the fault (six files came in), or the folder is found",
                 "%d steps judged; %s" % (judged, old))


if __name__ == "__main__":
    sys.exit(main("hunt_7.py: fault-injection review 7", shell=True))
