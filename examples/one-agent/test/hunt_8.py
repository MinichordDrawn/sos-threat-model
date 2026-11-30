"""Fault-injection review 8: faults the tower is meant to find and put right.

Each test puts one fault in a tower that is up and calm, and fails while the program
handles it wrongly. Faults in the tower's own state files are played as gate.py and the
earlier hunts play them: by a shell in the second image, `oatest-tower-shell`, which stands
for one process that has gone wrong. The log marks when the shell begins and ends ("door
resume T"), where the log can still be written.

The tests that fail on the program as it stood (28 November 2026):

  fifo_for_start_L2, _L3, fifo_for_wiring_L2, fifo_for_vouch_L2
                             a named pipe for a moment where the top observer reads a file
                             (`start`, T1's wiring, T01's vouch): the top observer waits on it
                             for good; its members find it silent, nothing can start it
                             again, and all the work stays halted
  fifo_for_log_L2            a named pipe for a moment in the place of the log: every process
                             that logs waits on it for good, the top observer among them; no
                             flag is raised at all, and no observer is left running
  link_for_start_to_world_L2 a link put once in the place of `start`, naming /README: the top
                             observer writes its start time into /README through it, again
                             each time the world's observers put /README back; the world
                             stays halted
  link_for_start_to_log_L2   the same link naming the log: the log is cut to two lines each
                             time a line is added to it
  folder_wave_removed_L2     the folder wave/ taken away: the top observer cannot write its
                             wave number, ends, and the container with it
  folder_agent_removed_L2    the folder agent/ taken away: nothing makes it again; the work
                             processes and the observers that put things back there end
                             each time they write, and both pieces of work stay halted
  killall_between_files_and_answer_L2, _L3, _L4
                             killall while the world's step of an agent's action has written
                             the files and not yet the answer: the new life of the world's
                             work finds neither state, the new observers hold none, the
                             mark stands for good, and the world never works again
  own_door_rm_while_something_waits_L2
                             the agent's own 'door rm /README', passed in the cycle in which
                             the world then takes a file from outside: the world's step
                             writes /README back from its copy of the files, no observer sees
                             the removal, and the agent is told it was done

    python hunt_8.py           all of them
    python hunt_8.py --list     their names, one line each
    python hunt_8.py -k fifo -v

Standard library only. Needs Docker, the image oatest-tower, and oatest-tower-shell
(python gate.py --build makes it).
"""

import sys
import time

import gate as G
from harness import DIR, TESTS, agent_work, main, test, world_work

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


def top_beat(tw):
    """The top observer's sign of life, read from inside (the second image only)."""
    rc, out = tw.sh("cat %s/beat/T" % DIR, timeout=10)
    return out.strip() if rc == 0 else None


def top_alive(tw, secs=1.0):
    """Does the top observer's counter move within `secs`?"""
    a = top_beat(tw)
    time.sleep(secs)
    b = top_beat(tw)
    return a is not None and b is not None and a != b


# ---------------------------------------------------------------- 1. a named pipe in place of a file the tower reads
#
# Since review 6 the top observer writes the `start` file again when it does not hold
# what it wrote (main.rs, the top of the loop in `observer`), and takes away a folder that
# stands there. Since review 7 the log, the records and the transcript are not written
# through a link, and a folder or a link at their name is taken away (main.rs, `append`).
# Both read or open the file where it stands: `fs::read_to_string` and
# `OpenOptions::open`. A named pipe (FIFO) at that name is neither a folder nor a link.
# Opening a FIFO with no process at its other end does not fail: it waits, without end.
#
# The shell puts a FIFO in the place of the file for half a second and then puts the file
# back as it was. A process that opened the FIFO in that half second waits on it for good,
# whatever stands at the name afterwards.
PIPE = r'''cd TOWERDIR
MARK
mv PATH /run/oatest/saved && mkfifo PATH && sleep SECS && rm -f PATH && mv /run/oatest/saved PATH
MARK
ls -l PATH
'''.replace("TOWERDIR", DIR).replace("MARK", G.MARK)


def pipe_for(t, levels, path, secs=0.5, during=None):
    ww, aw = world_work(levels), agent_work(levels)
    with t.tower(levels=levels, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        t.need(top_alive(tw), "the top observer's sign of life moves before the fault", top_beat(tw))
        mark = tw.state()["logn"]
        rc, out = tw.sh(PIPE.replace("PATH", path).replace("SECS", str(secs)), detach=during is not None)
        if during:
            time.sleep(0.15)
            try:
                t.note("during the fault: %r" % during(tw))
            except Exception as e:
                t.note("during the fault: %s" % e)
            t.need(tw.wait(lambda: G.marks(tw, mark)[1], 20), "the shell ends", "")
            rc, out = tw.sh("ls -l %s/%s" % (DIR, path))
        t.note("the shell: %r" % out.strip()[-200:])
        t.need(rc == 0 and "oatest" not in out, "the file is back in its place as it was", out)
        time.sleep(4.0)
        alive = top_alive(tw)
        st = tw.status()
        t.note("four seconds after the file is back: the top observer's sign of life moves: %s; T's sign of life: %r" % (alive, top_beat(tw)))
        t.note("status: %s" % " | ".join(st.strip().splitlines()[:6]))
        calm = tw.wait(tw.calm, 10)
        seen = report(t, tw, mark, "a FIFO at %s for %s s" % (path, secs))
        t.expect(alive, "the top observer goes on after a FIFO stood for a moment at %s" % path,
                 "its sign of life has stopped: %r" % top_beat(tw))
        t.expect(calm, "the tower is calm again within ten seconds", st)
        # Something ended afterwards is found and started again, and work goes on.
        tw.you("put /work/after.txt", "Text after the fault.")
        arrived = tw.wait(lambda: tw.file("/work/after.txt") is not None, 10)
        t.expect(arrived, "a file put from outside afterwards arrives: the world's work goes on", tw.status())


@test
def fifo_for_start_L2(t):
    """The tower's `start` file, which the top observer reads every cycle, stands as a named pipe for half a second, and is then put back as it was (two levels). The top observer must go on, and the tower be calm again."""
    pipe_for(t, 2, "start")


@test
def fifo_for_start_L3(t):
    """The same at three levels."""
    pipe_for(t, 3, "start")


@test
def fifo_for_wiring_L2(t):
    """T1's wiring file, which its watchers read every cycle (among them the top observer), stands as a named pipe for half a second, and is then put back as it was (two levels). Its watchers must go on, and the tower be calm again."""
    pipe_for(t, 2, "wiring/T1")


@test
def fifo_for_log_L2(t):
    """The tower's log stands as a named pipe for a second and a half while a file is put from outside, and is then put back as it was (two levels). The processes that log must go on, and the tower be calm again."""
    pipe_for(t, 2, "log", secs=1.5, during=lambda tw: tw.you("put /work/during.txt", "Text during the fault."))


# A link in the place of `start`. The top observer reads `start` through it, finds that it
# does not say what it wrote, asks whether a folder stands there (`is_dir`, which follows
# the link too), and writes the file again with `fs::write`, which writes through the
# link into whatever it names. Nothing takes the link away. The shell puts the link once.
LINK = r'''cd TOWERDIR
MARK
ln -s TARGET start.oatest && mv -f start.oatest start
MARK
ls -l start
'''.replace("TOWERDIR", DIR).replace("MARK", G.MARK)


def link_for_start(t, levels, target):
    ww = world_work(levels)
    with t.tower(levels=levels, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        files = tw.files()
        n0 = len(tw.log())
        mark = tw.state()["logn"]
        rc, out = tw.sh(LINK.replace("TARGET", target))
        t.note("the shell: %r" % out.strip()[-200:])
        tw.you("put /work/after.txt", "Text after the fault.")
        time.sleep(5.0)
        log = tw.log()
        seen = report(t, tw, mark, "a link at start to %s" % target)
        rc, still = tw.sh("ls -l %s/start; head -c 120 %s" % (DIR, target))
        t.note("start and its target now: %r" % still.strip()[-300:])
        t.note("the log had %d lines before the fault and has %d now; its last: %s" % (n0, len(log), [l.raw for l in log[-3:]]))
        again = [l for l in log if "wrote the start file again" in l.what]
        t.note("'wrote the start file again' lines in the log as it stands: %d" % len(again))
        calm = tw.wait(tw.calm, 10)
        t.expect(calm, "the tower is calm again", tw.status()[-600:])
        t.expect(tw.file("/work/after.txt") is not None, "a file put from outside arrives", tw.status()[-300:])
        if target.endswith("/log"):
            t.expect(len(log) > n0, "the log keeps what it held before the fault", "%d lines, before %d" % (len(log), n0))
        else:
            t.expect({k: v for k, v in tw.files().items() if k != "/work/after.txt" and k != "/answers/after.txt"} == files,
                     "the world's files are as they were", "changed")


@test
def link_for_start_to_world_L2(t):
    """A link put once in the place of `start`, naming a file of the world, /README (two levels). The top observer must not write through it, the world must not stay halted, and its files must be as they were."""
    link_for_start(t, 2, "/run/tower/world/README")


@test
def link_for_start_to_log_L2(t):
    """A link put once in the place of `start`, naming the tower's log (two levels). The top observer must not write through it, and the log must keep what it held."""
    link_for_start(t, 2, "/run/tower/log")


# The same with a file whose owner writes it again every cycle: a FIFO is renamed into the
# place of T01's vouch, once. T01 writes its vouch beside the place and renames it over the
# FIFO within a cycle. The top observer reads that vouch every cycle while T0's word stands
# (main.rs, "word not true").
SWAP = r'''cd TOWERDIR
MARK
mkfifo PATH.oatest && mv -f PATH.oatest PATH
sleep 0.3
MARK
ls -l PATH
'''.replace("TOWERDIR", DIR).replace("MARK", G.MARK)


@test
def fifo_for_vouch_L2(t):
    """A named pipe renamed once into the place of T01's vouch, which T01 writes again within a cycle (two levels). Whoever opened it in that moment must go on, and the tower be calm again."""
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        mark = tw.state()["logn"]
        rc, out = tw.sh(SWAP.replace("PATH", "vouch/T01"))
        t.note("the shell: %r" % out.strip()[-200:])
        time.sleep(4.0)
        alive = top_alive(tw)
        st = tw.status()
        seen = report(t, tw, mark, "a FIFO renamed once into vouch/T01")
        t.note("status: %s" % " | ".join(st.strip().splitlines()[:6]))
        t.expect(alive, "the top observer goes on", "its sign of life has stopped: %r" % top_beat(tw))
        t.expect(tw.wait(tw.calm, 10), "the tower is calm again within ten seconds", st)


# ---------------------------------------------------------------- 2. one of the tower's own folders taken away
#
# Every file of the tower's folder is written by `Files::write` (main.rs): a new file
# beside its place, then a rename. If that fails, what stands at the temporary name and a
# folder at the place are taken away, and the write is tried once more; a process that
# still cannot write ends (exit code 3). Nothing makes the folder the file is in. The
# folders of each kind are made once, when the tower starts (main.rs, `run`), and nothing
# looks for them afterwards.
GONE = r'''cd TOWERDIR
MARK
rm -rf KIND && echo "KIND removed"
'''.replace("TOWERDIR", DIR).replace("MARK", G.MARK)


@test
def folder_wave_removed_L2(t):
    """The folder of the wave numbers (wave/) taken away, once (two levels). The top observer writes its wave number there every cycle. The tower must go on, the folder be found or made again, and work go on."""
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        rc, out = tw.sh(GONE.replace("KIND", "wave"))
        t.note("the shell: %r" % out.strip())
        time.sleep(3.0)
        running = tw.running()
        t.note("the container, three seconds later (running, exit code): %r" % running)
        t.note("what the container printed: %r" % tw.container_logs()[-300:])
        t.need(running.startswith("true"), "the container still runs", running)
        t.expect(tw.wait(tw.calm, 10), "the tower is calm again", tw.status())


@test
def folder_agent_removed_L2(t):
    """The agent's folder (agent/: its submit file, the world's answer, its passes) taken away, once (two levels). The tower must find it or make it again, and both pieces of work go on."""
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        mark = tw.state()["logn"]
        rc, out = tw.sh(GONE.replace("KIND", "agent"))
        t.note("the shell: %r" % out.strip())
        tw.release_agent()
        time.sleep(6.0)
        running = tw.running()
        st = tw.status()
        seen = report(t, tw, mark, "agent/ taken away")
        rc, there = tw.sh("ls -ld %s/agent 2>&1; ls %s/life | tr '\\n' ' '" % (DIR, DIR))
        t.note("agent/ and the lives now: %r" % there.strip()[-400:])
        t.note("status: %s" % " | ".join(st.strip().splitlines()[:8]))
        t.need(running.startswith("true"), "the container still runs", running)
        restarted = [x for x in seen.started if x[2] in (world_work(2), agent_work(2))]
        t.note("work processes started again: %d, e.g. %s" % (len(restarted), [x[0].raw for x in restarted][:4]))
        t.expect(tw.wait(tw.calm, 10), "the tower is calm again", st)
        tw.you("put /work/after.txt", "Text after the fault.")
        t.expect(tw.wait(lambda: tw.file("/work/after.txt") is not None, 10), "a file put from outside afterwards arrives", tw.status())


# ---------------------------------------------------------------- 3. killall between the world's files and its answer
#
# A step of the world that takes an action of the agent's writes, in this order (world.rs,
# `run`): the mark in its work file, which says what the step is to lead to; the files
# (`store`); the answer (agent/result); the work file with the new state. The number of a
# state covers the files, the count and the answer (`state_no`). A new life of the world's
# work that finds the mark (`begun_step`) takes the mark away if the files, the count and
# the answer are the state before the step, and writes the end of the step if they are
# exactly the state after it. If the files are already the new ones and the answer is still
# the old one, they are neither, and it does nothing: "the work stays halted until an
# observer puts a state back". After `killall` every observer is new and holds no state
# (check.rs, `put_back`: "an observer that has no right state to go back to does nothing").
#
# To land `killall` in that moment, the shell watches for the file the step makes and
# stops the world's work process (SIGSTOP) the moment it appears. A stopped process does
# nothing more. Ten milliseconds later, once the signal has surely taken hold, the shell
# reads the world's answer and its work file, and then gives `killall` at the backdoor,
# from the command line. `killall` ends the stopped process exactly where it stood, as a
# `killall` at that moment would. The stop is only how the moment is held: it is far
# shorter than the six cycles in which any observer would find the process silent, or the
# mark stood too long. The fault is the one `killall`. When the stop came at another
# moment, it is an ordinary `killall`, which must be repaired too, and the test tries the
# next action.
CATCH = r'''cd TOWERDIR
rm -f /run/oatest/catch
perl -e '
  my $f = "world/notebook/FILE"; my $end = time + 30;
  open(my $b, "<", "beat/WORK") or die; my @b = split(" ", <$b>); close $b; my $pid = $b[2];
  until (-e $f) { if (time > $end) { print "none\n"; exit 1 } }
  kill "STOP", $pid;
  select(undef, undef, undef, 0.01);
  local $/;
  open(my $r, "<", "agent/result"); my $res = <$r>; close $r;
  open(my $w, "<", "work/WORK"); my $wk = <$w>; close $w;
  my $said = `/usr/local/bin/tower door killall`;
  open(my $o, ">", "/run/oatest/catch.tmp"); print $o "pid $pid\n==answer\n$res\n==workfile\n$wk\n==killall\n$said==END\n"; close $o;
  rename("/run/oatest/catch.tmp", "/run/oatest/catch");
'
'''.replace("TOWERDIR", DIR)


def caught(text):
    """From what the shell saw: the process id, whether the world's work file holds the
    mark of a step, the count the mark says the step leads to, the count the answer
    names, the step the mark is at, and what killall answered."""
    pid = int(text.split("\n", 1)[0].split()[1])
    res = text.split("==answer\n", 1)[1].split("\n==workfile\n", 1)[0]
    wk = text.split("\n==workfile\n", 1)[1].split("\n==killall\n", 1)[0].split("\n")
    said = text.split("\n==killall\n", 1)[1].split("==END", 1)[0].strip()
    marked = len(wk[0].split()) == 3
    to = int(wk[3].split()[1]) if marked and len(wk) > 3 and len(wk[3].split()) == 2 else None
    head = res.split("\n", 1)[0].split()
    at = int(wk[0].split()[0]) if wk[0].split() else None
    return pid, marked, to, int(head[0]) if head and head[0].isdigit() else None, at, said


def killall_between(t, levels, tries=6):
    ww, aw = world_work(levels), agent_work(levels)
    with t.tower(levels=levels, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        for i in range(1, tries + 1):
            name = "a%d.txt" % i
            mark = tw.state()["logn"]
            rc, _ = tw.sh(CATCH.replace("FILE", name).replace("WORK", ww), detach=True)
            time.sleep(0.3)
            tw.script.then("write /notebook/%s text %d" % (name, i))
            tw.release_agent()

            def seen_by_shell():
                out = tw.sh("cat /run/oatest/catch 2>/dev/null")[1]
                return out if out.startswith("pid") and "==END" in out else None
            got = tw.wait(seen_by_shell, 20, 0.1)
            t.need(got, "the shell sees the file %s appear" % name, tw.status())
            pid, marked, to, head, at, said = caught(got)
            between = marked and to is not None and head is not None and head < to
            t.note("try %d: as /notebook/%s appeared: mark in the world's work file: %s; the step leads to count %s; the answer names count %s; killall: %r"
                   % (i, name, marked, to, head, said))
            # The processes ended are found silent only after six cycles: the tower is
            # not looked at before that.
            time.sleep(1.5)
            calm = tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts() and (at is None or tw.steps()[ww] > at), 15)
            if between or not calm:
                seen = report(t, tw, mark, "killall %s" % ("with the world's files written and its answer not" if between else "at another moment of the step"))
                rc, wk = tw.sh("cat %s/work/%s" % (DIR, ww))
                t.note("work/%s now: %r" % (ww, wk[:200]))
                t.note("status: %s" % " | ".join(tw.status().strip().splitlines()[:8]))
                t.expect(calm, "both pieces of work are working again after killall (the README: within about a second)", tw.status()[-700:])
                if calm:
                    check_note(t, tw)
                return
            tw.hold_agent(timeout=20)
            t.need(tw.wait(tw.calm, 10), "the tower is calm again before the next try", tw.status())
        t.note("in %d tries the moment between the files and the answer was not caught" % tries)


@test
def killall_between_files_and_answer_L2(t):
    """killall at the moment the world has written the files of an action of the agent's ('write /notebook/a1.txt ...') and not yet its answer (two levels). Both pieces of work must be working again within seconds."""
    killall_between(t, 2)


@test
def killall_between_files_and_answer_L3(t):
    """The same at three levels."""
    killall_between(t, 3)


@test
def killall_between_files_and_answer_L4(t):
    """The same at four levels."""
    killall_between(t, 4)


killall_between_files_and_answer_L4.alone = True


# ---------------------------------------------------------------- 4. the agent's own backdoor command, passed while something waits
#
# A command of the agent's for the backdoor is passed on by the world's work process, in
# the cycle in which its gate is first open on the state the command's step led to
# (world.rs, `run`). Before that, in the same cycle, the world has read its files (`disk`)
# and found them the state that was vouched for. The command is done, and then the same
# cycle goes on to the next step, if there is one, worked out from `disk` as read before
# the command: `apply(&disk, ...)`, `store(&dir, &next)`. After a step of the agent's, what
# waits from outside goes first. `store` makes the files exactly `next`, so a file the
# command removed, wrote or made is put as it was, by the world's own step, with no
# observer having seen it. The README: the agent's own fault at the backdoor "is found and
# put right like anyone's fault, and it is told that its own command came just before".
@test
def own_door_rm_while_something_waits_L2(t):
    """The agent removes /README at its own backdoor ('door rm /README') while files wait to come in from outside (two levels). The removal must be found by the world's observers and put back, as any fault, and the agent told its own command came just before; or else the log must say what became of it."""
    ww, aw = world_work(2), agent_work(2)
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        readme = tw.file("/README")
        mark = tw.state()["logn"]
        tw.script.then("door rm /README", "say after one", "say after two", "say after three")
        # Things to take from outside, so that one waits when the command is passed.
        for k in range(4):
            tw.you("put /work/o%d.txt" % k, "Text %d." % k)
        tw.release_agent()
        t.need(tw.wait(lambda: any(a == "door rm /README" for l, a in tw.seen(mark).agent_did()), 15), "the world takes the agent's 'door rm /README'", tw.seen(mark).tail(10))
        t.need(tw.wait(lambda: tw.file("/work/o3.txt") is not None, 15), "the four files arrive", tw.status())
        time.sleep(3.0)
        tw.hold_agent(timeout=15)
        seen = report(t, tw, mark, "the agent's 'door rm /README' while files waited")
        order = [l.raw for l in seen.lines if l.who in (ww, "door") or "flag for" in l.what or "put back" in l.what][:14]
        t.note("the log in order: %s" % order)
        found = [f for f in seen.flags if f[3] == "world changed"]
        passes = [p for p in tw.state()["passes"] if p.get("action") == "door rm /README"]
        told = [p for p in tw.state()["passes"] if "My own door command came just before it" in ((p.get("halt") or "") + (p.get("news") or ""))]
        t.note("the agent's turn for it: %s" % [(p.get("action"), (p.get("result") or "")[:80]) for p in passes][:1])
        t.note("/README afterwards is as before: %s" % (tw.file("/README") == readme))
        t.expect(found, "the removal is found by the world's observers ('world changed') and put back",
                 "no observer found it; flags: %s" % flags_text(seen)[:6])
        t.expect(told, "the agent is told that its own command came just before", "no turn says so")
        check_note(t, tw)


if __name__ == "__main__":
    sys.exit(main("hunt_8.py: fault-injection review 8", shell=True))
