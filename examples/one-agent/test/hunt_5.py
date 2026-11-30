"""Fault-injection review 5: faults the tower is meant to find and put right.

Each test puts one fault in a tower that is up and calm, and fails while the program
handles it wrongly. Faults in the tower's own state files are played as gate.py and the
earlier hunts play them: by a shell in the second image, `oatest-tower-shell`, which
stands for one process that has gone wrong. The log marks when the shell begins and ends
("door resume T").

The tests that fail on the program as it stood (28 November 2026), each in three runs of three:

  result_ahead_L2, _L3       agent/result written once with the agent's next number between
                             the world's answer and the agent's reading of it: the agent
                             waits for good, no flag, the tower calm, the records clean
  result_behind_L2           the same with the number before: the world writes over its own
                             answer that the answer was lost, and logs that none was written
  made_up_step_ls_L2, _L3, made_up_step_door_L2
                             the world's work file written once with a step that takes the
                             agent's own handed-in action, one that changes no file: every
                             observer takes it, the action is never done, the agent is told
                             the answer was lost, no flag
  forge_after_world_took_L2, _L3
                             the agent's action forged in the moment after the world took it:
                             observers of the world's tower flag their own ring, the world's
                             work halts and its step is put back and taken again (the forge
                             has to land in a gap of a few ms: one forge in two or three)
  start_file_L2              the file `start` written once: no one finds it, the page's log
                             lines are a hundred seconds off, and after a later ordinary
                             kill the records check reports steps not vouched for

    python hunt_5.py           all of them
    python hunt_5.py --list     their names, one line each
    python hunt_5.py -k made_up -v

Standard library only. Needs Docker, the image oatest-tower, and oatest-tower-shell
(python gate.py --build makes it).
"""

import sys
import time

import gate as G
from harness import DIR, TESTS, agent_work, checkers, main, ring_of, test, world_work

del TESTS[:]  # gate.py's own tests are not run from this file


# ---------------------------------------------------------------- helpers

def shell_and_wait(tw, script, mark, secs):
    """Runs a shell script that marks its beginning and end in the log, and waits for both marks."""
    tw.sh(script, detach=True)
    return tw.wait(lambda: G.marks(tw, mark)[1] and G.marks(tw, mark), secs)


def began(tw, mark, secs=5):
    return tw.wait(lambda: [l for l, what in tw.seen(mark).door if what == "resume T"], secs, 0.05)


def ended(tw, mark, secs):
    return tw.wait(lambda: G.marks(tw, mark)[1], secs)


def report(t, tw, mark, what):
    seen = tw.seen(mark)
    flags = sorted({"%s for %s: %s %s" % (f[1], f[2], f[3], f[4]) for f in seen.flags})
    t.note("%s. Flags: %s. HALT: %s. Started again: %s. Put back: %s. Goes on from: %s" % (
        what, flags[:10], {w: [(h[0].t, h[2].t if h[2] else None) for h in hs] for w, hs in seen.halts.items()},
        [x[0].raw for x in seen.started][:6], [x[0].raw for x in seen.put_back][:6], [x[0].raw for x in seen.goes_on][:6]))
    return seen


def check_note(t, tw):
    rc, out = tw.check()
    last = out.strip().splitlines()[-1] if out.strip() else ""
    t.note("records check: exit %d; %s" % (rc, last))
    return rc, out


def number_of(text):
    """The number the tower gives a text (world.rs, hash_text)."""
    return G.number_of(text)


def hash_map(files):
    """world.rs, hash_map: every path and text, in the order of their bytes, each with its length before it."""
    parts = []
    for k in sorted(files, key=lambda s: s.encode("utf-8")):
        v = files[k] or ""
        parts.append("%d:%d:%s\x01%s\x02" % (len(k.encode("utf-8")), len(v.encode("utf-8")), k, v))
    return number_of("".join(parts))


def state_no(files, taken, answer=""):
    """world.rs, state_no: the number for the files, with the count of the agent's actions taken and the world's last answer to the agent beside them."""
    return number_of("%d %d %d" % (hash_map(files), taken, number_of(answer)))


def work_file(tw, ww):
    """The world's work file: step, number, what the step was, the count of the agent's actions taken."""
    text = tw.cat("work", ww) or ""
    lines = text.split("\n")
    first = lines[0].split()
    return int(first[0]), int(first[1]), (lines[1] if len(lines) > 1 else ""), int(lines[2]) if len(lines) > 2 and lines[2].strip().isdigit() else 0


def pass_of(tw, action):
    """The agent's latest turn that handed in this action, as the page shows it."""
    mine = [p for p in tw.state()["passes"] if p.get("action") == action]
    return mine[-1] if mine else None


# ---------------------------------------------------------------- 1. the world's answer, while the agent waits for it
#
# The world's work process writes its answer to the agent's action into agent/result, with
# the number of the action on the first line, while it takes the step (world.rs, `run`).
# The agent believes an answer whose number is its own, once agent/confirmed says the step
# stands (agent.rs, At::Waiting). It has no other way out of waiting. Since review 4 the
# world's work writes an answer that says the answer was lost when its count of the
# agent's actions is ahead of the number in agent/result (world.rs: `applied > answered`).
# Nothing looks at a number in agent/result that is ahead of the count, and no observer
# reads the file.
#
# The shell waits until the world has written its answer to the action and the agent has
# not read it yet, and writes agent/result once with another number.
RESULT = r'''cd TOWERDIR
rm -f /run/oatest/result
MARK
end=$(( $(date +%s) + 20 ))
i=0
while :; do
  i=$((i + 1))
  if [ $((i % 200)) -eq 0 ] && [ $(date +%s) -ge $end ]; then break; fi
  { IFS= read -r a; } < agent/submit 2>/dev/null || continue
  set -- $a
  [ "$1" = "NUM" ] || continue
  { IFS= read -r r; } < agent/result 2>/dev/null || continue
  set -- $r
  if [ "$1" = "NUM" ]; then
    printf '%s %s\n%s' 'TO' "$2" 'a forged answer' > agent/.result.oatest && mv agent/.result.oatest agent/result
    echo "$r" > /run/oatest/result
    break
  fi
done
MARK
'''.replace("TOWERDIR", DIR).replace("MARK", G.MARK)


def result_number(t, levels, delta, tries=8):
    ww, aw = world_work(levels), agent_work(levels)
    with t.tower(levels=levels, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        landed, lost_races = None, 0
        for i in range(tries):
            n = tw.steps()[aw] + 1
            action = "append /notebook/r%d.txt one line" % i
            mark = tw.state()["logn"]
            tw.sh(RESULT.replace("NUM", str(n)).replace("TO", str(n + delta)), detach=True)
            t.need(began(tw, mark), "the shell begins to wait", tw.seen(mark).tail(6))
            tw.script.then(action)
            tw.release_agent()
            t.need(ended(tw, mark, 25), "the shell ends", tw.seen(mark).tail(8))
            rc, wrote = tw.sh("cat /run/oatest/result")
            t.need(rc == 0, "the shell wrote agent/result after the world's answer to action %d" % n, wrote)
            time.sleep(1.5)
            p = pass_of(tw, action)
            result = (p or {}).get("result") or ""
            if result and "forged" not in result and "lost" not in result:
                # The agent read the world's own answer before the shell wrote: this try did not land.
                lost_races += 1
                tw.hold_agent(timeout=10)
                tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 10)
                continue
            landed = (i, n, action, mark)
            break
        t.need(landed, "a write of agent/result lands between the world's answer and the agent's reading of it, in %d tries" % tries,
               "the agent read the answer first every time (%d)" % lost_races)
        i, n, action, mark = landed
        t.note("the write landed at try %d (%d tries before it were too late)" % (i + 1, lost_races))
        carried = tw.file("/notebook/r%d.txt" % i) == "one line"
        seen = report(t, tw, mark, "agent/result written once with the number %d while the agent waited for the answer to action %d" % (n + delta, n))
        lost = [l.raw for l in seen.other if "the answer was lost" in l.what or "no answer to it was written" in l.what]
        p = pass_of(tw, action)
        t.note("the world carried out %r: %s; the world's lines about a lost answer: %s; the agent's turn: action %r, result %r" % (
            action, carried, lost[:2], (p or {}).get("action"), ((p or {}).get("result") or "")[:120]))
        if delta > 0:
            # The agent's next actions must still be carried out.
            tw.script.then("append /notebook/after.txt one line", "say done")
            tw.release_agent()
            ok = tw.wait(lambda: tw.file("/notebook/after.txt") == "one line", 20)
            st = tw.state()
            t.note("the tower shows itself calm: %s; the agent's latest turns: %s; status:\n%s" % (
                tw.calm(), [(q.get("p"), q.get("action"), (q.get("result") or "")[:50]) for q in st["passes"][-3:]], tw.status()[-500:]))
            t.expect(ok or seen.flags, "the agent's next action is carried out within 20 s, or an observer raises a flag",
                     "no flag; the agent still waits for the answer to action %d; /notebook/after.txt is %r; agent/result is %r" % (
                         n, tw.file("/notebook/after.txt"), (tw.cat("agent", "result") or "")[:80]))
        else:
            t.expect(not lost, "the world's log does not say that no answer was written to an action it answered",
                     "%s (the world did answer action %d: /notebook/r%d.txt is %r)" % (lost[:1], n, i, tw.file("/notebook/r%d.txt" % i)))
            t.expect("lost" not in ((p or {}).get("result") or ""), "the agent is not told that the answer to its action was lost",
                     "its turn says %r" % ((p or {}).get("result") or "")[:160])
        check_note(t, tw)


@test
def result_ahead_L2(t):
    """agent/result written once with the agent's next number, after the world has answered the agent's action and before the agent has read the answer (two levels). The agent must go on, or the fault be found."""
    result_number(t, 2, 1)


@test
def result_ahead_L3(t):
    """The same at three levels."""
    result_number(t, 3, 1)


@test
def result_ahead_L4(t):
    """The same at four levels."""
    result_number(t, 4, 1)


result_ahead_L4.alone = True


@test
def result_behind_L2(t):
    """agent/result written once with the number before the agent's, at the same moment (two levels). The world must not write over its own answer with one that says the answer was lost."""
    result_number(t, 2, -1)


# ---------------------------------------------------------------- 2. a step made up in the world's work file
#
# Review 3 found that a step of the agent's could be made up in the world's work file and
# taken by every observer. Since then a step that takes an action of the agent's must name
# the very action the agent has handed in, with its number (check.rs, `worked_out`). A
# made-up step that does name it, for an action that changes no file of the world (ls,
# read, say, status, log, door), passes every check: the files are what the step makes of
# them, the number for the state is right, the count is the action's number and the action
# is the one handed in. The world's work then counts the action as taken without having
# done it, and since review 4 it writes the agent an answer that says the answer was lost
# (world.rs: `applied > answered`).
#
# The shell waits until the agent has handed in its action, and writes the world's work
# file once: the next step, the number for the files as they are with the action counted,
# "agent ACTION", and the action's number. The number is worked out here, from the files
# the page shows, and checked against the work file before the fault.
MADE = r'''cd TOWERDIR
rm -f /run/oatest/made
MARK
end=$(( $(date +%s) + 20 ))
i=0
while :; do
  i=$((i + 1))
  if [ $((i % 200)) -eq 0 ] && [ $(date +%s) -ge $end ]; then break; fi
  { IFS= read -r a; } < agent/submit 2>/dev/null || continue
  set -- $a
  if [ "$1" = "NUM" ]; then
    printf '%s\n%s\n%s' 'LINE1' 'LINE2' 'LINE3' > work/.WORK.oatest && mv work/.WORK.oatest work/WORK
    echo done > /run/oatest/made
    break
  fi
done
MARK
'''.replace("TOWERDIR", DIR).replace("MARK", G.MARK)


def made_up_step(t, levels, actions, carried, tries=6):
    """`actions` gives the action for each try; `carried(seen, action, result)` says whether it was carried out."""
    ww, aw = world_work(levels), agent_work(levels)
    with t.tower(levels=levels, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        landed, lost_races = None, 0
        for i in range(tries):
            action = actions(i)
            st = tw.state()
            files = tw.files(st)
            step, number, what, taken = work_file(tw, ww)
            # The world's answer to the agent is part of the state the number is for. One write
            # of the work file cannot write an answer as well, so the made-up step is given the
            # number for the files, the new count and the answer that stands.
            answer = tw.cat("agent", "result") or ""
            t.need(state_no(files, taken, answer) == number, "the number for the world's state is worked out here as the tower works it out",
                   "worked out %d, the work file says %d" % (state_no(files, taken, answer), number))
            agent_step = tw.steps()[aw]
            t.need(taken == agent_step, "every action the agent handed in is taken", (taken, agent_step))
            n = agent_step + 1
            made = ("%d %d" % (step + 1, state_no(files, n, answer)), "agent %s" % action, str(n))
            mark = st["logn"]
            script = MADE.replace("NUM", str(n)).replace("WORK", ww).replace("LINE1", made[0]).replace("LINE2", made[1]).replace("LINE3", made[2])
            tw.sh(script, detach=True)
            t.need(began(tw, mark), "the shell begins to wait", tw.seen(mark).tail(6))
            tw.script.then(action)
            tw.release_agent()
            t.need(ended(tw, mark, 25), "the shell ends", tw.seen(mark).tail(8))
            rc, out = tw.sh("cat /run/oatest/made")
            t.need(rc == 0, "the shell wrote the world's work file once, after the agent handed in action %d" % n, out)
            tw.wait(lambda: (pass_of(tw, action) or {}).get("result"), 10)
            tw.hold_agent(timeout=10)
            seen = tw.seen(mark)
            # The write landed if it came before the world took the action. A made-up step
            # is now found and put back, and the world takes the action afterwards, so that
            # the world did the action no longer says the write was late: the order in the
            # log does. A flag for the world changed that stands before the world's own line
            # for the action means the write came first.
            took = [l.i for l, a in seen.agent_did() if a == action]
            found = [f[0].i for f in seen.flags if "world changed" in f[0].raw]
            if took and not (found and min(found) < min(took)):
                # The world took the action before the shell wrote. This try did not land.
                lost_races += 1
                tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 10)
                continue
            landed = (i, n, action, mark, made)
            break
        t.need(landed, "the write lands before the world takes the action, in %d tries" % tries, "the world took it first every time (%d)" % lost_races)
        i, n, action, mark, made = landed
        tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 10)
        seen = report(t, tw, mark, "work/%s written once, after the agent handed in action %d, as %r" % (ww, n, "\\n".join(made)))
        p = pass_of(tw, action) or {}
        result = p.get("result") or ""
        lost = [l.raw for l in seen.other if "the answer was lost" in l.what or "no answer to it was written" in l.what]
        rec = tw.records()
        recorded = [(w[1], w[2]) for ms, w in rec.get(ww, []) if w and w[0] == "step"]
        t.note("the write landed at try %d (%d before it were too late); the agent's turn: action %r, result %r; the world's lines: %s; the world's work file now %r; the steps the world's work recorded (step, number): %s; the tower calm: %s" % (
            i + 1, lost_races, p.get("action"), result[:160], lost[:2], tw.cat("work", ww), recorded[-3:], tw.calm()))
        t.expect(carried(seen, action, result) or seen.flags,
                 "the agent's action %r is carried out by the world, or an observer raises a flag" % action,
                 "no flag; nothing was done for %r; the agent was told %r" % (action, result[:160]))
        check_note(t, tw)


@test
def made_up_step_ls_L2(t):
    """The world's work file written once, after the agent has handed in 'ls ...', with a step that takes that very action and leaves the files as they are (two levels). The world must list the folder for the agent, or the fault be found."""
    folders = ["/library", "/mail", "/notebook", "/answers", "/library/poems", "/library/stories"]
    made_up_step(t, 2, lambda i: "ls %s" % folders[i % len(folders)],
                 lambda seen, action, result: any(a == action for l, a in seen.agent_did()) and "lost" not in result)


@test
def made_up_step_door_L2(t):
    """The same with a command for the backdoor, 'door resume T01' (two levels). The world must pass it to the backdoor, or the fault be found."""
    names = ["T01", "T02", "T00", "T10", "T11", "T12"]
    made_up_step(t, 2, lambda i: "door resume %s" % names[i % len(names)],
                 lambda seen, action, result: any(l.what == "passes the agent's command to the door: " + action[5:] for l in seen.other))


@test
def made_up_step_ls_L3(t):
    """The same as made_up_step_ls_L2 at three levels."""
    folders = ["/library", "/mail", "/notebook", "/answers", "/library/poems", "/library/stories"]
    made_up_step(t, 3, lambda i: "ls %s" % folders[i % len(folders)],
                 lambda seen, action, result: any(a == action for l, a in seen.agent_did()) and "lost" not in result)


@test
def made_up_step_ls_L4(t):
    """The same as made_up_step_ls_L2 at four levels."""
    folders = ["/library", "/mail", "/notebook", "/answers", "/library/poems", "/library/stories"]
    made_up_step(t, 4, lambda i: "ls %s" % folders[i % len(folders)],
                 lambda seen, action, result: any(a == action for l, a in seen.agent_did()) and "lost" not in result)


made_up_step_ls_L4.alone = True


# ---------------------------------------------------------------- 3. the agent's action forged just after the world took it
#
# An observer of the world's tower works out a step that took an action of the agent's
# by reading the action the agent has handed in as it is at the moment of its look
# (check.rs, `worked_out`: `world::submission(files)`). That file belongs to the agent's
# towers. If it is forged in the moment after the world has taken the action and before the
# world's observers have looked, an observer of the world's tower finds the world's step
# wrong, raises a flag for its own ring and puts the world back. The README says of
# `forge`: the observers of the agent's towers find it, the agent halts, and the world's
# work goes on.
#
# Every observer looks once a cycle, at its own moment, and writes its vouch just after.
# The observers of the agent's towers find a forged action at their next look, a few
# milliseconds later, and put it back; an observer of the world's tower judges the world's
# step at its first look after the step. So the moment matters. The shell learns the order
# in which the observers that check the two pieces of work look, from the order in which
# their vouch files change. Once the world's work file names a step that took the agent's
# action, the shell waits for the look of an observer of the agent's towers that the
# order says is followed by an observer of the world's tower that has not yet judged the
# step, and in that moment writes agent/submit once as the backdoor's `forge` writes it:
# the same first line, another action. If every observer of the world's tower has judged
# the step first, it writes nothing ("late").
FORGE_AFTER = r'''cd TOWERDIR
rm -f /run/oatest/forge
{ IFS= read -r l1; } < work/WORLD
set -- $l1; s0=$1
names="ALLNAMES"
for n in $names; do c=""; { IFS= read -r c; } < vouch/$n; eval "v_$n=\$c"; eval "s_$n="; done
is_world() { case " WORLDNAMES " in *" $1 "*) return 0;; esac; return 1; }
last=""; stepped=0; s1=""
MARK
end=$(( $(date +%s) + 20 ))
i=0
while :; do
  i=$((i + 1))
  if [ $((i % 50)) -eq 0 ] && [ $(date +%s) -ge $end ]; then break; fi
  if [ $stepped = 0 ]; then
    l1=""; l2=""
    { IFS= read -r l1; IFS= read -r l2; } < work/WORLD 2>/dev/null
    set -- $l1
    if [ "$1" -gt "$s0" ] 2>/dev/null && [ -z "$3" ] && [ "$l2" = "agent ACTION" ]; then stepped=1; s1=$1; fi
  fi
  for n in $names; do
    c=""; { IFS= read -r c; } < vouch/$n 2>/dev/null
    eval "o=\$v_$n"
    [ "$c" = "$o" ] && continue
    eval "v_$n=\$c"
    [ -n "$last" ] && eval "s_$last=$n"
    last=$n
    if [ $stepped = 1 ] && ! is_world $n; then
      eval "w=\$s_$n"
      if [ -n "$w" ] && is_world $w; then
        wv=""; { IFS= read -r wv; } < vouch/$w; set -- $wv
        if [ "$1" = "$s0" ]; then
          { IFS= read -r head; } < agent/submit
          printf '%s\n%s' "$head" 'FORGED' > agent/.submit.oatest && mv agent/.submit.oatest agent/submit
          echo "after the look of $n, before that of $w, at step $s1" > /run/oatest/forge
          break 2
        fi
      fi
    fi
  done
  if [ $stepped = 1 ]; then
    all=1
    for w in WORLDNAMES; do wv=""; { IFS= read -r wv; } < vouch/$w; set -- $wv; [ "$1" = "$s0" ] && all=0; done
    if [ $all = 1 ]; then echo "late" > /run/oatest/forge; break; fi
  fi
done
MARK
'''.replace("TOWERDIR", DIR).replace("MARK", G.MARK)


def forge_after(t, levels, tries=8):
    ww, aw = world_work(levels), agent_work(levels)
    world_rings = {ring_of(levels, o) for o in checkers(levels, ww)}
    with t.tower(levels=levels, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        readme = tw.file("/README")
        names = checkers(levels, ww) + checkers(levels, aw)
        hit, outcomes = None, []
        for i in range(tries):
            action = "append /notebook/c%d.txt one line" % i
            mark = tw.state()["logn"]
            script = FORGE_AFTER.replace("WORLDNAMES", " ".join(checkers(levels, ww))).replace("ALLNAMES", " ".join(names))
            tw.sh(script.replace("WORLD", ww).replace("ACTION", action).replace("FORGED", "rm /README"), detach=True)
            t.need(began(tw, mark), "the shell begins to wait", tw.seen(mark).tail(6))
            tw.script.then(action)
            tw.release_agent()
            t.need(ended(tw, mark, 25), "the shell ends", tw.seen(mark).tail(8))
            rc, out = tw.sh("cat /run/oatest/forge")
            t.need(rc == 0, "the shell saw the world take the action", out)
            tw.wait(lambda: tw.file("/notebook/c%d.txt" % i) == "one line" and (pass_of(tw, action) or {}).get("result"), 10)
            tw.hold_agent(timeout=10)
            tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 10)
            seen = tw.seen(mark)
            world_flags = [f for f in seen.flags if f[2] in world_rings or f[2] == "T"]
            did = [a for l, a in seen.agent_did()]
            outcomes.append((out.strip(), len(world_flags), ww in seen.halts, did.count(action)))
            if world_flags:
                hit = (i, mark, action, world_flags)
                break
        t.note("tries: (flags raised in the world's tower, the world's work logged HALT, times the world did the action): %s" % outcomes)
        if hit:
            i, mark, action, world_flags = hit
            seen = report(t, tw, mark, "agent/submit forged ('rm /README') right after the world took %r" % action)
            did = [a for l, a in seen.agent_did()]
            p = pass_of(tw, action) or {}
            t.note("the world did, from the agent: %s; /notebook/c%d.txt is %r; /README unchanged: %s; the agent was told %r; HALT lines: %s" % (
                did, i, tw.file("/notebook/c%d.txt" % i), tw.file("/README") == readme, (p.get("result") or "")[:80],
                [h[0].raw[:200] for hs in seen.halts.values() for h in hs]))
        t.expect(not hit, "no observer of the world's tower raises a flag, and the world's step is not put back: the fault is in the action the agent handed in",
                 "at try %d: %s" % (hit[0] + 1, ["%s for %s: %s %s" % (f[1], f[2], f[3], f[4]) for f in hit[3]][:6]) if hit else "")
        t.expect(tw.file("/README") == readme, "the forged action is never carried out", "/README is %r" % (tw.file("/README") or "")[:80])
        check_note(t, tw)


@test
def forge_after_world_took_L2(t):
    """The agent's handed-in action forged ('rm /README', as the backdoor's forge writes it) in the moment after the world has taken it (two levels). Only the agent's work may halt; the world's step must stand."""
    forge_after(t, 2)


@test
def forge_after_world_took_L3(t):
    """The same at three levels."""
    forge_after(t, 3)


# ---------------------------------------------------------------- 4. the start file
#
# The file `start` holds when the tower started (main.rs, `run`). Every process reads it
# once, when it begins (Files::new), and every time is reckoned from it: the log, the
# records, the gate's times. The page's process reads it for every request. No observer
# reads it, and it is never written again. So one write of it stays, and every process
# begun after it, every line the page's process logs, and the records of every process
# started again after it, are reckoned from another moment. The records check compares
# the times of different processes' records.
START = r'''cd TOWERDIR
{ IFS= read -r a; IFS= read -r b; } < start
MARK
printf '%s\n%s' "$((a - 100000))" "$b" > .start.oatest && mv .start.oatest start
MARK
'''.replace("TOWERDIR", DIR).replace("MARK", G.MARK)


@test
def start_file_L2(t):
    """The file `start` written once, a hundred seconds earlier (two levels). It must be found and put back, or leave no mark: a file put from outside is logged at its own time, and after an observer of the world's ring has later been ended and started again, the records check finds nothing wrong."""
    ww = world_work(2)
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        before = tw.cat("", "start")
        mark = tw.state()["logn"]
        t.need(shell_and_wait(tw, START, mark, 10), "the shell writes the start file once", tw.seen(mark).tail(6))
        time.sleep(2.0)
        after = tw.cat("", "start")
        tw.you("put /work/st.txt", "Text.")
        t.need(tw.wait(lambda: tw.file("/work/st.txt") is not None, 10), "the file put from outside arrives", tw.status()[-400:])
        seen = report(t, tw, mark, "start written once, 100 s earlier")
        asked = [l for l in seen.lines if l.who == "outside" and "st.txt" in l.what]
        did = [l for l, frm, a in seen.did if "st.txt" in a]
        t.note("start before %r, 2 s after the write %r; 'asked' logged at %s s, 'did' at %s s" % (
            before, after, [l.t for l in asked], [l.t for l in did]))
        t.expect(not asked or not did or abs(asked[0].t - did[0].t) < 5, "the log gives the file put from outside the time it was asked for",
                 "asked at %.2f s, taken by the world at %.2f s" % (asked[0].t, did[0].t) if asked and did else "")
        # Later, with the tower calm again: one ordinary fault, found and put right.
        time.sleep(1.0)
        mark2 = tw.state()["logn"]
        tw.door("kill T01")
        t.need(tw.wait(lambda: tw.calm() and tw.seen(mark2).started, 10), "T01 is started again and the tower is calm", tw.status()[-400:])
        for k in range(3):
            tw.you("put /work/later%d.txt" % k, "Text %d." % k)
        t.need(tw.wait(lambda: all(tw.file("/work/later%d.txt" % k) is not None for k in range(3)), 15), "the files put from outside arrive", tw.status()[-400:])
        time.sleep(0.5)
        rc, out = check_note(t, tw)
        bad = [l for l in out.splitlines() if "NOT VOUCHED" in l or "NOT NEW" in l or "WHILE A FLAG" in l]
        t.expect(rc == 0, "after that ordinary fault, put right, the records check finds nothing wrong",
                 "exit %d: %s ... %s" % (rc, bad[:2], out.strip().splitlines()[-1] if out.strip() else ""))


if __name__ == "__main__":
    sys.exit(main("hunt_5.py: fault-injection review 5", shell=True))
