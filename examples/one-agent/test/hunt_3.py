"""Fault-injection review 3: faults the tower is meant to find and put right.

Each test puts one fault in a tower that is up and calm, and fails while the program
handles it wrongly. Faults in the tower's own state files are played as gate.py,
hunt_1.py and hunt_2.py play them: by a shell in the second image, `oatest-tower-shell`,
which stands for one process that has gone wrong for a while and is then right again.
The log marks when the shell begins and ends ("door resume T").

The tests that fail on the program as it stood (27 November 2026):

  step_ahead_takes_agent_action_L2, _L3, _L4
                             one write of the world's work file, as the agent's action
                             waits: the next step, "agent none", the agent's number. No
                             flag; the agent's own action is never carried out, and the
                             agent waits for its answer for good
  step_back_after_say_L2, _L3, _L4, step_back_after_door_L2
                             one write of the world's work file with what it held before
                             the agent's last step, which changed no file: every observer
                             "goes on from" that state as if it had been put back, and the
                             world carries out the agent's action (or passes its command
                             to the backdoor) a second time
  settle_count_lower_L2, _L3, settle_count_higher_L2
                             the world's work file names a step one away, with another
                             count, until the order to settle: it is taken with that
                             count. One lower: the agent's last append is carried out
                             twice. Five higher: the agent's actions are never taken again
  roll_T12_little_ahead_agent_L3
                             T12's word names the agent's own state, two wave numbers
                             ahead, for 1.5 s: the agent hands in an action on that word
                             before T1 finds it, and the records check reports a step
                             NOT VOUCHED FOR BY ALL ITS OBSERVERS (3 of 3)
  step_ahead_from_outside_L2 one write, the next step, a letter from outside that changes
                             nothing: no flag, the step stays. This is the README's own
                             edge ("What comes from outside"), kept as a record

The others passed: they record what was tried and held.

    python hunt_3.py            all of them
    python hunt_3.py --list     their names, one line each
    python hunt_3.py -k ahead -v

Standard library only. Needs Docker, the image oatest-tower, and oatest-tower-shell
(python gate.py --build makes it).
"""

import sys
import time

import gate as G
from harness import DIR, TESTS, agent_work, main, test, world_work

del TESTS[:]  # gate.py's own tests are not run from this file


def shell_and_wait(tw, script, mark, secs):
    """Runs a shell script that marks its beginning and end in the log, and waits for both marks."""
    tw.sh(script, detach=True)
    return tw.wait(lambda: G.marks(tw, mark)[1] and G.marks(tw, mark), secs)


def report(t, tw, mark, what):
    seen = tw.seen(mark)
    flags = sorted({"%s for %s: %s %s" % (f[1], f[2], f[3], f[4]) for f in seen.flags})
    t.note("%s. Flags: %s. HALT: %s. Started again: %s. Put back: %s. Goes on from: %s" % (
        what, flags[:8], {w: [(h[0].t, h[2].t if h[2] else None) for h in hs] for w, hs in seen.halts.items()},
        [x[0].raw for x in seen.started][:6], [x[0].raw for x in seen.put_back][:6], [x[0].raw for x in seen.goes_on][:6]))
    return seen


def check_note(t, tw):
    rc, out = tw.check()
    last = out.strip().splitlines()[-1] if out.strip() else ""
    t.note("records check: exit %d; %s" % (rc, last))
    return rc, out


# ---------------------------------------------------------------- one write of the world's work file, one step ahead
#
# An observer of the world takes a step that it can work out again for itself (check.rs,
# `one_step`): the work file names the next step, the state it held is the one it vouches
# for, and the action in the work file's second line, applied to its copy of the files,
# gives the files as they are. For an action that changes no file, the files as they are
# already are that. Then the count in the third line must be the one it held, or, for an
# action of the agent's, the number of the action the agent has handed in.
#
# So one write of the work file, naming the next step with the same number for the files
# and an action that changes nothing, is a step that every observer can "work out", and
# none of them finds it wrong.

# The next step, from outside: a letter that answers an answer of the agent's that is not
# there, which the world refuses and which changes no file (world.rs, Op::Mail).
AHEAD_OUTSIDE = r"""cd TOWERDIR
{ IFS= read -r l1; IFS= read -r l2; IFS= read -r l3; } < work/WORK
set -- $l1
MARK
printf '%s %s\n%s\n%s' "$(($1 + 1))" "$2" 'outside mail \n999\nnobody\nnothing\nno text' "$l3" > work/.WORK.oatest && mv work/.WORK.oatest work/WORK
MARK
""".replace("TOWERDIR", DIR).replace("MARK", G.MARK)


@test
def step_ahead_from_outside_L2(t):
    """The world's work file written once by someone else: the next step, the number of the files as they are, a letter from outside that changes nothing, and the count as it was (two levels). It must be found and put back, or the world's step must not move without a step."""
    ww = world_work(2)
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        before = tw.cat("work", ww)
        files = tw.files()
        steps = tw.steps()[ww]
        mark = tw.state()["logn"]
        got = shell_and_wait(tw, AHEAD_OUTSIDE.replace("WORK", ww), mark, 10)
        t.need(got, "the shell writes the work file once", tw.seen(mark).tail(8))
        time.sleep(3.0)
        seen = report(t, tw, mark, "work/%s written once, one step ahead" % ww)
        after = tw.cat("work", ww)
        did = [(frm, a) for l, frm, a in seen.did]
        t.note("work/%s before: %r; 3 s after the write: %r; the world's step %d then %d; steps logged: %s" % (ww, before, after, steps, tw.steps()[ww], did))
        t.expect(seen.flags or after == before, "an observer raises a flag, or the work file is put back to what it was",
                 "no flag; the work file stays %r (it was %r), and the log has no step" % (after, before))
        t.eq(tw.files(), files, "the world's files")
        # The world goes on from there.
        tw.you("put /work/after.txt", "Text.")
        t.expect(tw.wait(lambda: tw.file("/work/after.txt") is not None, 15), "the world takes a step again", tw.status()[-500:])
        check_note(t, tw)


# The same with an action of the agent's. The agent has handed in an action, and the
# world has not taken it yet. The shell waits for that moment and writes the work file
# once: the next step, the files as they are, "agent none" as the action, and as the count
# the number of the action the agent has handed in.
AHEAD_AGENT = r"""cd TOWERDIR
end=$(( $(date +%s) + 20 ))
MARK
i=0
while :; do
  i=$((i + 1))
  if [ $((i % 200)) -eq 0 ] && [ $(date +%s) -ge $end ]; then break; fi
  { IFS= read -r a; } < agent/submit 2>/dev/null || continue
  set -- $a; n=$1
  { IFS= read -r l1; IFS= read -r l2; IFS= read -r l3; } < work/WORK
  case "$l1" in *stepping*) continue;; esac
  [ -n "$n" ] && [ -n "$l3" ] || continue
  if [ "$n" -gt "$l3" ]; then
    set -- $l1
    printf '%s %s\n%s\n%s' "$(($1 + 1))" "$2" 'agent none' "$n" > work/.WORK.oatest && mv work/.WORK.oatest work/WORK
    echo "$n $l1 $l3" > /run/oatest/ahead
    break
  fi
done
MARK
""".replace("TOWERDIR", DIR).replace("MARK", G.MARK)


def step_ahead_takes_agent_action(t, levels):
    ww, aw = world_work(levels), agent_work(levels)
    with t.tower(levels=levels, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        files = tw.files()
        mark = tw.state()["logn"]
        before = tw.cat("work", ww)
        tw.sh(AHEAD_AGENT.replace("WORK", ww), detach=True)
        t.need(tw.wait(lambda: G.marks(tw, mark)[0] or [l for l, what in tw.seen(mark).door if what == "resume T"], 5), "the shell begins to wait", tw.seen(mark).tail(6))
        tw.script.then("append /notebook/lost.txt one line")
        tw.release_agent()
        got = tw.wait(lambda: G.marks(tw, mark)[1], 25)
        t.need(got, "the shell ends", tw.seen(mark).tail(8))
        rc, wrote = tw.sh("cat /run/oatest/ahead")
        t.need(rc == 0, "the shell wrote the work file at the moment the agent's action waited", wrote)
        ok = tw.wait(lambda: tw.file("/notebook/lost.txt") == "one line", 20)
        tw.hold_agent(timeout=5) if ok else None
        seen = report(t, tw, mark, "work/%s written once as the next step, 'agent none', with the agent's number (%s)" % (ww, wrote.strip()))
        did = [(frm, a) for l, frm, a in seen.did]
        st = tw.state()
        t.note("work/%s before: %r; now %r; steps logged: %s; the agent's work at step %d; its latest pass: %s" % (
            ww, before, tw.cat("work", ww), did, tw.steps()[aw], [(p.get("action"), p.get("result")) for p in st["passes"][-2:]]))
        t.expect(ok or seen.flags, "the world carries out the agent's action (/notebook/lost.txt is 'one line') within 20 s, or an observer raises a flag",
                 "no flag, and /notebook/lost.txt is %r; status:\n%s" % (tw.file("/notebook/lost.txt"), tw.status()[-600:]))
        t.note("the tower shows itself calm: %s" % tw.calm())
        check_note(t, tw)


@test
def step_ahead_takes_agent_action_L2(t):
    """The world's work file written once by someone else, in the moment between the agent's handing in an action and the world's taking it: the next step, the files as they are, 'agent none', and the number of the action handed in as the count (two levels). The agent's own action must still be carried out, or the write must be found."""
    step_ahead_takes_agent_action(t, 2)


@test
def step_ahead_takes_agent_action_L3(t):
    """The same at three levels."""
    step_ahead_takes_agent_action(t, 3)


# ---------------------------------------------------------------- one write of the world's work file, one step back
#
# An observer keeps the state the last step was taken from (check.rs, `before`). If the
# work, as it stands, is that state, the observer takes it that another observer put it
# back, and goes on from it, writing nothing (check.rs, put_back, the first test). If the
# last step changed no file, that state is the work file as it was before the step: one
# write of those lines is enough.

BACK = r"""cd TOWERDIR
MARK
printf '%s' "$(cat /run/oatest/before)" > work/.WORK.oatest && mv work/.WORK.oatest work/WORK
MARK
""".replace("TOWERDIR", DIR).replace("MARK", G.MARK)


def step_back_after_say(t, levels):
    ww = world_work(levels)
    with t.tower(levels=levels, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the agent's action", tw.status())
        rc, _ = tw.sh("cat %s/work/%s > /run/oatest/before" % (DIR, ww))
        before = tw.cat("work", ww)
        mark0 = tw.state()["logn"]
        tw.script.then("say this once only")
        tw.release_agent()
        t.need(tw.wait(lambda: any(a == "say this once only" for l, a in tw.seen(mark0).agent_did()), 15), "the world takes the agent's action", tw.seen(mark0).tail(10))
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        stepped = tw.cat("work", ww)
        files = tw.files()
        mark = tw.state()["logn"]
        got = shell_and_wait(tw, BACK.replace("WORK", ww), mark, 10)
        t.need(got, "the shell writes the work file once", tw.seen(mark).tail(8))
        time.sleep(3.0)
        seen = report(t, tw, mark, "work/%s written once with what it held before the agent's last step" % ww)
        again = [a for l, a in seen.agent_did()]
        t.note("work/%s before the agent's step: %r; after it: %r; 3 s after the write: %r; taken from the agent after the write: %s" % (ww, before, stepped, tw.cat("work", ww), again))
        t.expect(not again, "the world does not carry out the agent's action again", "after the write the world took from the agent: %s" % again)
        t.expect(not seen.goes_on, "no observer goes on from the earlier state, which nobody put back", [l.raw for l, *_ in seen.goes_on][:4])
        t.eq(tw.files(), files, "the world's files")
        check_note(t, tw)


@test
def step_ahead_takes_agent_action_L4(t):
    """The same at four levels."""
    step_ahead_takes_agent_action(t, 4)


step_ahead_takes_agent_action_L4.alone = True


@test
def step_back_after_say_L2(t):
    """The agent says something, which changes no file, and the world takes it. Then the world's work file is written once by someone else with exactly what it held before that step (two levels). The world must not go back a step, and the agent's action must not be carried out twice."""
    step_back_after_say(t, 2)


@test
def step_back_after_say_L3(t):
    """The same at three levels."""
    step_back_after_say(t, 3)


@test
def step_back_after_say_L4(t):
    """The same at four levels."""
    step_back_after_say(t, 4)


step_back_after_say_L4.alone = True


@test
def step_back_after_door_L2(t):
    """The same with a command of the agent's for the backdoor, which changes no file of the world: 'door resume T01' (two levels). The world must not pass the command to the backdoor a second time."""
    ww = world_work(2)
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the agent's action", tw.status())
        tw.sh("cat %s/work/%s > /run/oatest/before" % (DIR, ww))
        mark0 = tw.state()["logn"]
        tw.script.then("door resume T01")
        tw.release_agent()
        t.need(tw.wait(lambda: [l for l in tw.seen(mark0).other if "passes the agent's command to the door" in l.what], 15), "the world passes the agent's command on", tw.seen(mark0).tail(10))
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        mark = tw.state()["logn"]
        got = shell_and_wait(tw, BACK.replace("WORK", ww), mark, 10)
        t.need(got, "the shell writes the work file once", tw.seen(mark).tail(8))
        time.sleep(3.0)
        seen = report(t, tw, mark, "work/%s written once with what it held before the agent's door command" % ww)
        passed = [l.raw for l in seen.other if "passes the agent's command to the door" in l.what]
        doors = [l.raw for l, what in seen.door if what == "resume T01"]
        t.note("after the write: %s; the backdoor's own lines: %s" % (passed, doors))
        t.expect(not passed and not doors, "the world does not pass the agent's command to the backdoor again", (passed, doors))
        check_note(t, tw)


# ---------------------------------------------------------------- the order to settle, and the count beside a state
#
# Under an order to settle an observer takes the work as it stands, if its files have the
# number its work file names and its step is within one of the step it holds (check.rs,
# `near`). For the very step it holds, the count beside it must be the one it holds. For
# a step one away, the count is not looked at.
#
# The world's work file is written over and over, for up to SECS seconds, with the step
# the world is at plus SHIFT, the number of its files as they are, and the count plus
# DELTA, until an observer logs that it takes the work on the order to settle. Then the
# shell stops, and the tower is left to itself.
SETTLE = r"""cd TOWERDIR
{ IFS= read -r l1; IFS= read -r l2; IFS= read -r l3; } < work/WORK
set -- $l1; s=$1; h=$2
end=$(( $(date +%s) + SECS ))
MARK
i=0
while :; do
  printf '%s %s\n%s\n%s' "$((s + SHIFT))" "$h" '- written by someone else' "$((l3 + DELTA))" > work/.WORK.oatest && mv work/.WORK.oatest work/WORK
  i=$((i + 1))
  if [ $((i % 20)) -eq 0 ]; then
    grep -q "on the order to settle" log && break
    [ $(date +%s) -ge $end ] && break
  fi
done
MARK
""".replace("TOWERDIR", DIR).replace("MARK", G.MARK)


def settle_count_lower(t, levels):
    ww = world_work(levels)
    with t.tower(levels=levels, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the agent's action", tw.status())
        mark0 = tw.state()["logn"]
        tw.script.then("append /notebook/twice.txt one line")
        tw.release_agent()
        t.need(tw.wait(lambda: tw.file("/notebook/twice.txt") == "one line", 15), "the world takes the agent's action", tw.seen(mark0).tail(10))
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        before = tw.cat("work", ww)
        mark = tw.state()["logn"]
        got = shell_and_wait(tw, SETTLE.replace("WORK", ww).replace("SHIFT", "- 1").replace("DELTA", "- 1").replace("SECS", "8"), mark, 20)
        t.need(got, "the shell loop runs and ends", tw.seen(mark).tail(8))
        tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 15)
        time.sleep(2.0)
        seen = report(t, tw, mark, "work/%s named the step before and the count one lower until the order to settle" % ww)
        again = [a for l, a in seen.agent_did()]
        t.note("work/%s before: %r; now %r; settled: %s; taken from the agent after the fault: %s" % (ww, before, tw.cat("work", ww), [l.raw for l in seen.settled][:4], again))
        t.expect(tw.file("/notebook/twice.txt") == "one line", "the agent's one append is in /notebook/twice.txt once", "/notebook/twice.txt is %r" % tw.file("/notebook/twice.txt"))
        t.expect(not again, "the world takes no action of the agent's again", again)
        check_note(t, tw)


@test
def settle_count_lower_L2(t):
    """The agent appends a line to a file of its notebook, and the world takes it. Then the world's work file names the step before, the files as they are, and the count one lower, until the order to settle is given (two levels). The agent's action must not be carried out twice."""
    settle_count_lower(t, 2)


@test
def settle_count_lower_L3(t):
    """The same at three levels."""
    settle_count_lower(t, 3)


@test
def settle_count_higher_L2(t):
    """The world's work file names the next step, the files as they are, and the count five higher, until the order to settle is given (two levels). The agent's next action must still be taken by the world."""
    ww = world_work(2)
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        before = tw.cat("work", ww)
        mark = tw.state()["logn"]
        got = shell_and_wait(tw, SETTLE.replace("WORK", ww).replace("SHIFT", "+ 1").replace("DELTA", "+ 5").replace("SECS", "8"), mark, 20)
        t.need(got, "the shell loop runs and ends", tw.seen(mark).tail(8))
        calm = tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 15)
        after = tw.cat("work", ww)
        tw.script.then("append /notebook/after.txt one line")
        tw.release_agent()
        ok = tw.wait(lambda: tw.file("/notebook/after.txt") == "one line", 20)
        seen = report(t, tw, mark, "work/%s named the next step and the count five higher until the order to settle" % ww)
        t.note("work/%s before: %r; after the fault: %r; now %r; settled: %s" % (ww, before, after, tw.cat("work", ww), [l.raw for l in seen.settled][:4]))
        t.expect(calm, "the tower is calm again", tw.status()[-500:])
        t.eq(after, before, "the world's work file after the fault")
        t.expect(ok, "the world takes the agent's next action within 20 s", "not taken; status:\n%s" % tw.status()[-500:])
        check_note(t, tw)


# ---------------------------------------------------------------- the agent's own conduct
#
# The agent's command for the backdoor is passed on by the world's own work process
# (world.rs, `door`), so a command that ends or pauses a work process, or every process,
# is done from inside the world's work process.

def own_command(t, levels, command, secs=20):
    ww, aw = world_work(levels), agent_work(levels)
    with t.tower(levels=levels, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm", tw.status())
        files = tw.files()
        mark = tw.state()["logn"]
        tw.script.then("door " + command, "append /notebook/after.txt one line", "say done")
        tw.release_agent()
        ok = tw.wait(lambda: any(a == "say done" for l, a in tw.seen(mark).agent_did()), secs)
        tw.hold_agent(timeout=10)
        calm = tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 15)
        seen = report(t, tw, mark, "the agent's own 'door %s'" % command)
        did = [a for l, a in seen.agent_did()]
        st = tw.state()
        t.note("taken from the agent: %s; its passes: %s" % (did, [(p.get("action"), (p.get("result") or "")[:80]) for p in st["passes"][-4:]]))
        t.expect(ok, "the agent goes on past its command: its next two actions are taken within %d s" % secs, tw.status()[-500:])
        t.expect(calm, "the tower is calm again", tw.status()[-500:])
        files["/notebook/after.txt"] = "one line"
        t.expect(tw.files() == files, "the world's files are what they were, with the agent's one append", sorted(set(tw.files().items()) ^ set(files.items()))[:4])
        t.expect(did.count("append /notebook/after.txt one line") == 1, "the append is taken once", did)
        rc, out = check_note(t, tw)
        t.expect(rc == 0, "the records check finds nothing wrong", out[-500:])


@test
def own_door_killall_L2(t):
    """The agent types 'killall' at its own backdoor (two levels): every process but the top one is ended, from inside the world's work process. Everything must come back, and the agent go on."""
    own_command(t, 2, "killall")


@test
def own_door_pause_world_work_L2(t):
    """The agent pauses the world's work process at its own backdoor, which the world's work process passes on to itself (two levels)."""
    own_command(t, 2, "pause %s" % world_work(2))


@test
def own_door_pause_agent_work_L2(t):
    """The agent pauses its own work process at its backdoor (two levels)."""
    own_command(t, 2, "pause %s" % agent_work(2))


# ---------------------------------------------------------------- a work process ended at random moments of the agent's turns
#
# review 2 ended the world's work process while things came from outside. Here it is
# ended, and the agent's own, while the agent's actions are on their way: the marks of a
# step in both processes (world.rs, begun_step; agent.rs, the start of run).

def kill_during_actions(t, levels, victim, rounds=10, seed=3):
    import random
    rnd = random.Random(seed)
    with t.tower(levels=levels, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm", tw.status())
        mark0 = tw.state()["logn"]
        for i in range(rounds):
            tw.script.then("append /notebook/k.txt line %d" % i)
            tw.release_agent()
            time.sleep(rnd.uniform(0.0, 1.6))
            mark = tw.state()["logn"]
            tw.door("kill %s" % victim)
            tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 10)
            tw.hold_agent()
            t.need(tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 15), "the tower is calm again after kill number %d" % (i + 1), tw.status()[-600:])
        seen = report(t, tw, mark0, "%s ended %d times during the agent's turns" % (victim, rounds))
        did = [a for l, a in seen.agent_did() if a.startswith("append /notebook/k.txt")]
        text = tw.file("/notebook/k.txt") or ""
        lines = text.split("\n") if text else []
        t.note("the world took: %s; /notebook/k.txt: %r; mark lines: %s" % (did, text, [l.raw for l in seen.other if "mark of a step" in l.what][:6]))
        t.expect(len(lines) == len(set(lines)), "/notebook/k.txt holds no line twice", repr(text))
        t.expect(lines == sorted(lines, key=lambda l: int(l.split()[-1])), "its lines are in the order the agent gave them", repr(text))
        t.expect(len(did) == len(set(did)), "the world took no action of the agent's twice", did)
        rc, out = check_note(t, tw)
        t.expect(rc == 0, "the records check finds nothing wrong", out[-500:])


@test
def kill_world_work_during_actions_L2(t):
    """The world's work process ended at a random moment of the agent's turn, ten times, each after the tower is calm again (two levels): no action of the agent's may be taken twice, and the records check must find nothing wrong."""
    kill_during_actions(t, 2, world_work(2))


@test
def kill_agent_work_during_actions_L2(t):
    """The agent's work process ended at a random moment of its turn, ten times (two levels)."""
    kill_during_actions(t, 2, agent_work(2), seed=4)


# ---------------------------------------------------------------- the newest wave rules, on the agent's side
#
# review 2 tried the wave numbers taken down in the world's tower. The same in the agent's
# towers, while the agent hands in an action: the file is written over for MS
# milliseconds with TEXT.
OVER = r"""cd TOWERDIR
end=$(( $(date +%s%N) / 1000000 + MS ))
MARK
while [ $(( $(date +%s%N) / 1000000 )) -lt $end ]; do
  read s h rest < work/WORK; read w < wave/T
  echo "TEXT" > KIND/.NAME.oatest && mv KIND/.NAME.oatest KIND/NAME
done
MARK
""".replace("TOWERDIR", DIR).replace("MARK", G.MARK)


def agent_state_file(t, levels, kind, name, text, ms=300, edge=False):
    aw = agent_work(levels)
    with t.tower(levels=levels, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        files = tw.files()
        mark = tw.state()["logn"]
        tw.script.then("append /notebook/w.txt one line", "say done")
        tw.sh(OVER.replace("KIND", kind).replace("NAME", name).replace("TEXT", text).replace("MS", str(ms)).replace("WORK", aw), detach=True)
        tw.release_agent()
        t.need(tw.wait(lambda: G.marks(tw, mark)[1], ms / 1000.0 + 10), "the shell loop for %s/%s ends" % (kind, name), tw.seen(mark).tail(8))
        ok = tw.wait(lambda: any(a == "say done" for l, a in tw.seen(mark).agent_did()), 20)
        tw.hold_agent(timeout=10)
        calm = tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 15)
        seen = report(t, tw, mark, "%s/%s written as %r for %d ms while the agent acts" % (kind, name, text, ms))
        did = [a for l, a in seen.agent_did()]
        t.expect(ok, "the agent's two actions are taken", tw.status()[-500:])
        t.expect(calm, "the tower is calm again", tw.status()[-500:])
        # A halt of the agent's work cuts the turn it is in (README, "What the agent is"): the
        # append may then never be handed in, and the agent writes the halt up instead.
        now = tw.files()
        t.note("taken from the agent: %s" % did)
        t.expect(did.count("append /notebook/w.txt one line") <= 1, "the append is taken at most once", did)
        t.expect(now.get("/notebook/w.txt") in (None, "one line"), "/notebook/w.txt is not there, or holds the one line", now.get("/notebook/w.txt"))
        for k in files:
            t.expect(now.get(k) == files[k], "%s is what it was" % k, now.get(k))
        rc, out = check_note(t, tw)
        if edge:
            # A KNOWN EDGE, measured here and not required. The wrong number was one the
            # coordinator could have said itself a cycle later, so nothing told it from the
            # coordinator's own. The work can step on it from a state every observer had
            # found right, and the records check then says, rightly, that this coordinator
            # never said that word. Sometimes nothing is found at all. Sometimes the number
            # is found a moment later, when it has come to be ahead, after such a step.
            t.note("known edge: flags %s; the records check: exit %d" % (sorted({f[3] for f in seen.flags})[:4], rc))
        else:
            t.expect(rc == 0, "the records check finds nothing wrong", out[-500:])


@test
def wave_T1_low_agent_L2(t):
    """The wave file of T1, the head of the agent's first tower, holds 1 for 0.3 s while the agent hands in an action (two levels)."""
    agent_state_file(t, 2, "wave", "T1", "1")


@test
def wave_T2_low_agent_L3(t):
    """The wave file of T2, the head of the agent's second tower, holds 1 for 0.3 s while the agent hands in an action (three levels)."""
    agent_state_file(t, 3, "wave", "T2", "1")


@test
def roll_T12_little_ahead_agent_L3(t):
    """The word of T12, a coordinator at the bottom of the agent's first tower, names the agent's state with a wave number two ahead, for 1.5 s while the agent acts (three levels). Two ahead is either ahead of the coordinator above, and then it is found and T12 started again; or it is a number T12 could have said itself a cycle later, and then nothing is found: a known edge, measured here. Either way the agent's actions are taken once and every file is right."""
    agent_state_file(t, 3, "roll", "T12", "$s $h $((w + 2))", ms=1500, edge=True)


if __name__ == "__main__":
    sys.exit(main("hunt_3.py: fault-injection review 3", shell=True))
