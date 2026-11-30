"""Fault-injection review 4: faults the tower is meant to find and put right.

Each test puts one fault in a tower that is up and calm, and fails while the program
handles it wrongly. Faults in the tower's own state files are played as gate.py and the
earlier hunts play them: by a shell in the second image, `oatest-tower-shell`, which
stands for one process that has gone wrong for a while and is then right again. The log
marks when the shell begins and ends ("door resume T").

The tests that fail on the program as it stood (28 November 2026):

  confirmed_ahead_L2, _L3, _L4
                             agent/confirmed one (or a thousand) ahead for 0.3 s, then
                             written back: the world's work keeps the number, never takes
                             another action of the agent's, no flag, the tower calm
  count_kept_L2              the count line of the world's work file five higher, one
                             write at a time: each is found and put back, but about one in
                             four is kept by the world's work, with the same result
  flag_for_agent_from_world_L2, _L4, flag_for_top_from_world_L3
                             one observer of the world's tower publishes a flag of its own
                             for a scope of the agent's towers (or the top): the agent's
                             work halts; with an agent scope the world's does not
  conduct_by_one_L2, _L3, _L4
                             one observer of the world's first ring publishes "note left"
                             for a note that came a turn ago: the agent is halted and the
                             tower writes the answer and the hand-in of that work for it
  submit_number_L2           agent/submit written once with the next number while the agent
                             waits: the agent is told the observers took its action back,
                             and the world carries it out (fails in about one try of three)
  submit_pass_number_L2      agent/submit with another pass number: no flag, it stays
                             (minor: no effect seen)

The reorientation tests passed: they record what was tried and held.

    python hunt_4.py           all of them
    python hunt_4.py --list     their names, one line each
    python hunt_4.py -k confirmed -v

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


def first_action(t, tw, line, check):
    """The agent hands in one action and the world takes it; then the agent is held in its next turn."""
    mark0 = tw.state()["logn"]
    tw.script.then(line)
    tw.release_agent()
    t.need(tw.wait(check, 15), "the world takes the agent's action %r" % line, tw.seen(mark0).tail(10))
    tw.hold_agent()
    t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())


# ---------------------------------------------------------------- the count of the agent's actions that have stood
#
# The world's work process keeps `stood`, the highest number of an action of the agent's
# it has seen stand, and takes an action of the agent's only if its number is higher
# (world.rs, `run`: `n > applied && n > stood`). It takes `stood` up, every cycle in
# which its gate is open, from the file agent/confirmed (`on_file`) as well as from its
# own work file, and only ever up. agent/confirmed is a state file of the tower's own:
# the world's work process writes it, and the agent reads it before it hands in an action
# and before it believes an answer. No observer reads it.

CONFIRMED = r'''cd TOWERDIR
read c < agent/confirmed
end=$(( $(date +%s%N) / 1000000 + MS ))
MARK
while [ $(( $(date +%s%N) / 1000000 )) -lt $end ]; do
  echo "$((c + DELTA))" > agent/.confirmed.oatest && mv agent/.confirmed.oatest agent/confirmed
done
echo "$c" > agent/.confirmed.oatest && mv agent/.confirmed.oatest agent/confirmed
echo "$c" > /run/oatest/confirmed
MARK
'''.replace("TOWERDIR", DIR).replace("MARK", G.MARK)


def confirmed_ahead(t, levels, delta):
    ww, aw = world_work(levels), agent_work(levels)
    with t.tower(levels=levels, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        files = tw.files()
        mark = tw.state()["logn"]
        got = shell_and_wait(tw, CONFIRMED.replace("MS", "300").replace("DELTA", str(delta)), mark, 10)
        t.need(got, "the shell loop runs and ends", tw.seen(mark).tail(8))
        rc, was = tw.sh("cat /run/oatest/confirmed")
        time.sleep(0.5)
        now = (tw.cat("agent", "confirmed") or "").strip()
        steps = tw.steps()
        tw.script.then("append /notebook/after.txt one line", "say done")
        tw.release_agent()
        ok = tw.wait(lambda: tw.file("/notebook/after.txt") == "one line", 20)
        seen = report(t, tw, mark, "agent/confirmed held %+d for 0.3 s, then written back" % delta)
        st = tw.state()
        stood = [l.raw for l in seen.other if "have stood" in l.what]
        t.note("agent/confirmed was %s; 0.5 s after the shell wrote it back it is %r; steps then %s, now %s; the world's lines: %s; the agent's latest passes: %s" % (
            was.strip(), now, steps, tw.steps(), stood[:2], [(p.get("action"), (p.get("result") or "")[:60]) for p in st["passes"][-2:]]))
        t.expect(ok or seen.flags, "the agent's next action is carried out within 20 s, or an observer raises a flag",
                 "no flag; /notebook/after.txt is %r; agent/confirmed is %r; the tower shows itself calm: %s; status:\n%s" % (
                     tw.file("/notebook/after.txt"), (tw.cat("agent", "confirmed") or "").strip(), tw.calm(), tw.status()[-600:]))
        rc, out = check_note(t, tw)


@test
def confirmed_ahead_L2(t):
    """agent/confirmed, the count of the agent's actions that have stood, says one more than have stood for 0.3 s and is then written back (two levels). The agent's next action must still be carried out, or the fault found."""
    confirmed_ahead(t, 2, 1)


@test
def confirmed_ahead_L3(t):
    """The same at three levels, a thousand ahead."""
    confirmed_ahead(t, 3, 1000)


@test
def confirmed_ahead_L4(t):
    """The same at four levels, one ahead."""
    confirmed_ahead(t, 4, 1)


confirmed_ahead_L4.alone = True


# The same count reached through the world's own work file. Its third line, the count of
# the agent's actions taken, is checked by every observer of the world (check.rs, `same`),
# and a change to it is put back within a cycle. But in a cycle in which the world's gate is
# open, the world's work process takes `stood` up to that line before any observer has
# looked (world.rs: `stood = stood.max(applied)`), and nothing takes it down again. So one
# write of that line can be found and put back, and still have been kept. The write is
# tried again, each time after the tower is calm, until the world's log says that its
# work file names fewer actions than have stood, or TRIES writes have been made.
TAKEN_UP = r'''cd TOWERDIR
MARK
{ IFS= read -r l1; IFS= read -r l2; IFS= read -r l3; } < work/WORK
printf '%s\n%s\n%s' "$l1" "$l2" "$((l3 + 5))" > work/.WORK.oatest && mv work/.WORK.oatest work/WORK
MARK
'''.replace("TOWERDIR", DIR).replace("MARK", G.MARK)


def count_kept(t, levels, tries):
    ww, aw = world_work(levels), agent_work(levels)
    with t.tower(levels=levels, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        before = tw.cat("work", ww)
        conf0 = (tw.cat("agent", "confirmed") or "").strip()
        mark0 = tw.state()["logn"]
        n, kept = 0, False
        for i in range(tries):
            mark = tw.state()["logn"]
            got = shell_and_wait(tw, TAKEN_UP.replace("WORK", ww), mark, 10)
            t.need(got, "the shell writes the work file once (write %d)" % (i + 1), tw.seen(mark).tail(8))
            n += 1
            tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 8)
            time.sleep(0.2)
            if (tw.cat("agent", "confirmed") or "").strip() != conf0:
                kept = True
                break
        seen = report(t, tw, mark0, "the third line of work/%s written five higher, once, %d times" % (ww, n))
        stood = [l.raw for l in seen.other if "have stood" in l.what]
        conf = (tw.cat("agent", "confirmed") or "").strip()
        t.note("work/%s before: %r, now %r; agent/confirmed before %r, now %r; after write %d; the world's lines: %s" % (
            ww, before, tw.cat("work", ww), conf0, conf, n, stood[:2]))
        tw.script.then("append /notebook/after.txt one line", "say done")
        tw.release_agent()
        ok = tw.wait(lambda: tw.file("/notebook/after.txt") == "one line", 20)
        t.note("the tower shows itself calm: %s; status:\n%s" % (tw.calm(), tw.status()[-500:]))
        t.expect(ok, "the agent's next action is carried out within 20 s after the writes (agent/confirmed %s, then %s, after %d writes)" % (conf0, conf, n),
                 "not carried out; /notebook/after.txt is %r; the world's lines: %s" % (tw.file("/notebook/after.txt"), stood[:2]))
        check_note(t, tw)


@test
def count_kept_L2(t):
    """The third line of the world's work file, the count of the agent's actions taken, written five higher, once, and again after the tower is calm, up to 30 times (two levels). Each write must be found and put back, and leave nothing behind: the agent's next action must be carried out."""
    count_kept(t, 2, 30)


# ---------------------------------------------------------------- a flag for a scope its raiser does not watch
#
# A flag carries the scope it was raised for, and keeps it as it is passed on (README,
# "Flags and scopes"). An observer takes from those that report to it every flag they
# publish, whatever its scope, if its counter is not ahead of its raiser's sign of life
# (main.rs, the reading of `reporters`). Nothing compares the scope with what the raiser
# watches. So one observer of the world's tower that goes wrong and publishes a flag of its
# own for a scope of the agent's towers halts the agent, and not the world.
FLAG = r'''cd TOWERDIR
end=$(( $(date +%s%N) / 1000000 + MS ))
MARK
while [ $(( $(date +%s%N) / 1000000 )) -lt $end ]; do
  read l b p rest < beat/NAME
  echo "SCOPE NAME $l $b own forged detection SCOPE" > flag/.NAME.oatest && mv flag/.NAME.oatest flag/NAME
done
MARK
'''.replace("TOWERDIR", DIR).replace("MARK", G.MARK)


def flag_elsewhere(t, levels, name, scope, ms=300):
    ww, aw = world_work(levels), agent_work(levels)
    with t.tower(levels=levels, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        mark = tw.state()["logn"]
        for i in range(3):
            tw.you("put /work/f%d.txt" % i, "Text %d." % i)
        got = shell_and_wait(tw, FLAG.replace("NAME", name).replace("SCOPE", scope).replace("MS", str(ms)), mark, 10)
        t.need(got, "the shell loop runs and ends", tw.seen(mark).tail(8))
        calm = tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 10)
        seen = report(t, tw, mark, "flag/%s held a flag of its own for %s for %d ms" % (name, scope, ms))
        halted = sorted(seen.halts)
        t.note("halted: %s; HALT lines: %s; files put from outside arrived: %s" % (
            halted, [hs[0][0].raw[:220] for hs in seen.halts.values()], [tw.file("/work/f%d.txt" % i) is not None for i in range(3)]))
        t.expect(calm, "the tower is calm again", tw.status()[-500:])
        t.expect(aw not in seen.halts, "the agent's work (%s) does not halt: the fault is in the world's tower, in %s" % (aw, name),
                 "%s halted: %s" % (aw, [h[0].raw[:300] for h in seen.halts.get(aw, [])]))
        t.expect(ww in seen.halts or seen.started, "the world's work (%s) halts, or %s is found wrong and started again" % (ww, name),
                 "the world's work did not halt, and nothing was started again")
        check_note(t, tw)


@test
def flag_for_agent_from_world_L2(t):
    """T00, a member of the world's ring, publishes for 0.3 s a flag of its own for T2, the agent's second tower, which it does not watch (two levels). Only the world's work may halt."""
    flag_elsewhere(t, 2, "T00", "T2")


@test
def flag_for_top_from_world_L3(t):
    """T001, a member at the bottom of the world's tower, publishes for 0.3 s a flag of its own for T, the top (three levels). Only the world's work may halt."""
    flag_elsewhere(t, 3, "T001", "T")


@test
def flag_for_agent_from_world_L4(t):
    """T0120, a member at the bottom of the world's tower, publishes for 0.3 s a flag of its own for T21, a coordinator in the agent's second tower (four levels). Only the world's work may halt."""
    flag_elsewhere(t, 4, "T0120", "T21")


flag_for_agent_from_world_L4.alone = True


# A detection of the agent's conduct is made by an observer of the first ring of the
# world's tower, for the agent's scope, and any one of them can make it alone (main.rs:
# `k.left`). The agent reads what stopped it from the HALT reasons (agent.rs, `run`, on
# `gate.halted`): for "note left PATH N turns" it writes a debt to hand PATH in, begins its
# next turn as the answer to that work, and then hands it in for it. So one observer of
# that ring that goes wrong and publishes that detection makes the agent hand in a piece of
# work that has lain on its desk for one turn.
CONDUCT = r'''cd TOWERDIR
end=$(( $(date +%s%N) / 1000000 + MS ))
MARK
while [ $(( $(date +%s%N) / 1000000 )) -lt $end ]; do
  read l b p rest < beat/NAME
  echo "SCOPE NAME $l $b own DETAIL" > flag/.NAME.oatest && mv flag/.NAME.oatest flag/NAME
done
MARK
'''.replace("TOWERDIR", DIR).replace("MARK", G.MARK)


def conduct_by_one(t, levels, name):
    from harness import first_ring
    ww, aw = world_work(levels), agent_work(levels)
    scope = first_ring(levels, 1)
    with t.tower(levels=levels, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm", tw.status())
        tw.you("put /work/fresh.txt", "Please list /library.")
        t.need(tw.wait(lambda: tw.file("/work/fresh.txt") is not None, 10), "the work arrives", tw.status()[-400:])
        mark = tw.state()["logn"]
        script = CONDUCT.replace("NAME", name).replace("SCOPE", scope).replace("DETAIL", "note left /work/fresh.txt 20 turns").replace("MS", "300")
        got = shell_and_wait(tw, script, mark, 10)
        t.need(got, "the shell loop runs and ends", tw.seen(mark).tail(8))
        # The agent's own script: things that change nothing, and never the hand-in.
        tw.script.then("say one", "say two", "say three", "say four", "say five")
        tw.release_agent()
        # A few turns are enough to see what the one flag did. Twenty turns would bring
        # the real detection, which is not what this test is about.
        tw.wait(lambda: tw.file("/work/fresh.txt") is None or len(tw.seen(mark).agent_did()) >= 8, 25)
        gone = tw.file("/work/fresh.txt") is None
        tw.hold_agent(timeout=10)
        seen = report(t, tw, mark, "flag/%s held, for 0.3 s, its own detection 'note left /work/fresh.txt 20 turns' for %s" % (name, scope))
        st = tw.state()
        did = [a for l, a in seen.agent_did()]
        halts = [p.get("halt")[:200] for p in st["passes"] if p.get("halt")]
        t.note("taken from the agent after the fault: %s; its halts: %s; archived: %s" % (did, halts[-2:], [a["f"] for a in st["archive"]]))
        t.expect(not gone, "the work that came one turn ago stays on the agent's desk: the agent did not hand it in",
                 "/work/fresh.txt was handed in for the agent: %s" % [a for a in did if "fresh" in a])
        t.expect(aw not in seen.halts, "the agent's work is not halted on one observer's word", [h[0].raw[:300] for h in seen.halts.get(aw, [])])
        check_note(t, tw)


@test
def conduct_by_one_L2(t):
    """T00, one observer of the first ring of the world's tower, publishes for 0.3 s a detection of its own that a note has lain in /work for twenty turns, of a note that came a moment ago (two levels). The agent must not be made to hand that work in."""
    conduct_by_one(t, 2, "T00")


@test
def conduct_by_one_L3(t):
    """The same at three levels, from T001, a member of the first ring of the world's tower."""
    conduct_by_one(t, 3, "T001")


@test
def conduct_by_one_L4(t):
    """The same at four levels, from T0001, a member of the first ring of the world's tower."""
    conduct_by_one(t, 4, "T0001")


conduct_by_one_L4.alone = True


# ---------------------------------------------------------------- the agent's handed-in action, while it waits for its answer
#
# The agent waits for the world's answer to the action it handed in. If, in one of its
# cycles, the file agent/submit names another number, it takes it that the observers took
# the action back, ends the turn with "(the observers took this action back)", and goes on
# (agent.rs, At::Waiting: `withdrawn`). The observers of its towers find the file wrong and
# put back the action as it was handed in, and the world then takes it.
#
# The shell waits until the agent has handed in its action and the world has not taken it
# yet, and writes agent/submit once with the next number and the same action.
SUBMIT = r'''cd TOWERDIR
end=$(( $(date +%s) + 20 ))
MARK
i=0
while :; do
  i=$((i + 1))
  if [ $((i % 200)) -eq 0 ] && [ $(date +%s) -ge $end ]; then break; fi
  { IFS= read -r a; } < agent/submit 2>/dev/null || continue
  set -- $a; n=$1; p=$2
  { IFS= read -r l1; IFS= read -r l2; IFS= read -r l3; } < work/WORK
  [ -n "$n" ] && [ -n "$l3" ] || continue
  read r1 rest < roll/HEAD1; read r2 rest < roll/HEAD2
  if [ "$n" -gt "$l3" ] && [ "$r1" = "$n" ] && [ "$r2" = "$n" ]; then
    c=$(cat agent/submit); line=$(printf '%s\n' "$c" | sed -n 2p)
    printf '%s %s\n%s' "$((n + 1))" "$p" "$line" > agent/.submit.oatest && mv agent/.submit.oatest agent/submit
    echo "$n $p $line" > /run/oatest/submit
    break
  fi
done
MARK
'''.replace("TOWERDIR", DIR).replace("MARK", G.MARK)


def submit_number(t, levels, tries=12):
    ww, aw = world_work(levels), agent_work(levels)
    with t.tower(levels=levels, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        for i in range(tries):
            line = "append /notebook/s%d.txt one line" % i
            mark = tw.state()["logn"]
            tw.sh(SUBMIT.replace("WORK", ww).replace("HEAD1", "T1").replace("HEAD2", "T2"), detach=True)
            t.need(tw.wait(lambda: G.marks(tw, mark)[0] or [l for l, what in tw.seen(mark).door if what == "resume T"], 5), "the shell begins to wait", tw.seen(mark).tail(6))
            tw.script.then(line)
            tw.release_agent()
            t.need(tw.wait(lambda: G.marks(tw, mark)[1], 25), "the shell ends", tw.seen(mark).tail(8))
            rc, wrote = tw.sh("cat /run/oatest/submit")
            t.need(rc == 0, "the shell wrote agent/submit while the action waited", wrote)
            done = tw.wait(lambda: tw.file("/notebook/s%d.txt" % i) == "one line", 10)
            tw.hold_agent(timeout=10)
            tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 10)
            seen = report(t, tw, mark, "agent/submit written once with the next number (%s)" % wrote.strip())
            st = tw.state()
            mine = [p for p in st["passes"] if p.get("action") == line]
            told = mine[-1].get("result") if mine else None
            did = [a for l, a in seen.agent_did()]
            t.note("write %d: carried out: %s; taken from the agent: %s; the agent was told: %r" % (i + 1, bool(done), did, told))
            if done and told and "took this action back" in told:
                t.expect(False, "the agent is told what became of its action: the world carried it out",
                         "the world carried out %r (/notebook/s%d.txt is 'one line'), and the agent's turn says %r" % (line, i, told))
                break
            t.expect(not (done and told is None), "the turn of the action is kept", st["passes"][-3:])
        check_note(t, tw)


@test
def submit_number_L2(t):
    """agent/submit written once with the next number and the same action, while the agent waits for the world's answer (two levels). The agent must not be told that its action was taken back if the world carries it out."""
    submit_number(t, 2)


# ---------------------------------------------------------------- the pass number in agent/submit
#
# agent/submit holds the number of the action, the number of the pass (the written
# answer) it came from, and the action. The observers of the agent's towers vouch for the
# step and the number of the action's text (check.rs, `same`): the pass number is compared
# only when a step is checked, or when a put-back is followed.
PASS = r'''cd TOWERDIR
MARK
c=$(cat agent/submit); a=$(printf '%s\n' "$c" | sed -n 1p); line=$(printf '%s\n' "$c" | sed -n 2p)
set -- $a
printf '%s %s\n%s' "$1" "$(($2 + 7))" "$line" > agent/.submit.oatest && mv agent/.submit.oatest agent/submit
MARK
'''.replace("TOWERDIR", DIR).replace("MARK", G.MARK)


@test
def submit_pass_number_L2(t):
    """agent/submit written once with the pass number seven higher, the action and its number as they were (two levels). It must be found and put back, or be written over by the agent's next action without effect. Recorded: which."""
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm", tw.status())
        before = tw.cat("agent", "submit")
        mark = tw.state()["logn"]
        got = shell_and_wait(tw, PASS, mark, 10)
        t.need(got, "the shell writes agent/submit once", tw.seen(mark).tail(8))
        time.sleep(3.0)
        after = tw.cat("agent", "submit")
        seen = report(t, tw, mark, "agent/submit written with another pass number")
        t.note("agent/submit before %r, 3 s after the write %r; the tower calm: %s" % (before, after, tw.calm()))
        t.expect(seen.flags or after == before, "an observer raises a flag, or agent/submit is put back", "no flag; agent/submit stays %r (it was %r)" % (after, before))
        tw.script.then("say after")
        tw.release_agent()
        ok = tw.wait(lambda: any(a == "say after" for l, a in tw.seen(mark).agent_did()), 15)
        t.expect(ok, "the agent's next action is carried out", tw.status()[-400:])
        check_note(t, tw)


# ---------------------------------------------------------------- a reorientation under a fault

def reorient_under(t, levels, fault, wait_first=0.0):
    ww, aw = world_work(levels), agent_work(levels)
    with t.tower(levels=levels, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm", tw.status())
        files = tw.files()
        mark = tw.state()["logn"]
        tw.script.then("say after one", "say after two")
        tw.door("reorient")
        time.sleep(wait_first)
        tw.door(fault)
        tw.release_agent()
        ok = tw.wait(lambda: any(a == "say after two" for l, a in tw.seen(mark).agent_did()), 30)
        tw.hold_agent(timeout=15)
        calm = tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 15)
        seen = report(t, tw, mark, "reorient, then %r" % fault)
        did = [a for l, a in seen.agent_did()]
        now = {p: (v or "") for p, v in tw.files().items()}
        welcomes = [(p, v[:60]) for p, v in now.items() if p.startswith("/mail/") and "Id: welcome-" in v]
        t.note("taken from the agent: %s; welcome emails in the world: %s" % (did, welcomes))
        t.expect(ok, "the agent goes on after the reorientation", tw.status()[-500:])
        t.expect(calm, "the tower is calm again", tw.status()[-500:])
        ids = [v.split("Id: ")[1].split("\n")[0] for p, v in now.items() if p.startswith("/mail/inbox/") or p.startswith("/mail/answered/") if "Id: welcome-" in v]
        t.expect(len(ids) == 1, "one welcome email came again", welcomes)
        replies = [a for a in did if a.startswith("reply ")]
        t.expect(len(replies) <= 1, "it is answered at most once", replies)
        rc, out = check_note(t, tw)
        t.expect(rc == 0, "the records check finds nothing wrong", out[-400:])


@test
def reorient_then_kill_world_head_L2(t):
    """A reorientation, and at once T0, the head of the world's tower, ended (two levels): the welcome email comes once, the agent goes on, the records are clean."""
    reorient_under(t, 2, "kill T0")


@test
def reorient_then_kill_agent_head_L2(t):
    """A reorientation, and at once T1, the head of the agent's first tower, ended (two levels)."""
    reorient_under(t, 2, "kill T1")


@test
def reorient_then_kill_world_work_L3(t):
    """A reorientation, and 0.4 s later the world's work process ended (three levels), while the welcome email waits to be taken."""
    reorient_under(t, 3, "kill %s" % world_work(3), 0.4)


if __name__ == "__main__":
    sys.exit(main("hunt_4.py: fault-injection review 4", shell=True))
