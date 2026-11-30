"""Fault-injection review 17: faults the tower is meant to find and put right.

Each test puts one fault in a tower that is up and calm, and fails while the program
handles it wrongly. Faults in the tower's own folder are played as gate.py and the earlier
hunts play them: by a shell in the second image, `oatest-tower-shell`, which stands for
whatever a shell in the container can do. The log marks when the shell begins and ends
("door resume T").

    python hunt_17.py           all of them
    python hunt_17.py --list     their names, one line each
    python hunt_17.py -k wave -v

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


def flags_text(seen):
    return sorted({"%s for %s: %s %s" % (f[1], f[2], f[3], f[4]) for f in seen.flags})


def halts_of(seen):
    return {w: [(round(h[0].t, 2), round(h[2].t, 2) if h[2] else None) for h in hs] for w, hs in seen.halts.items()}


def goes_on(t, tw, levels, steps, secs=30):
    """Both pieces of work take a step after the fault."""
    ww, aw = world_work(levels), agent_work(levels)
    tw.you("put /work/after.txt", "Text after the fault.")
    tw.script.then("say after the fault")
    tw.release_agent()
    moved = tw.wait(lambda: (lambda s: s[ww] > steps[ww] and s[aw] > steps[aw])(tw.steps()), secs)
    t.expect(moved, "both pieces of work take a step afterwards", "steps before %s, now %s; status:\n%s" % (steps, tw.steps(), tw.status()[-600:]))


def report(t, tw, mark, what):
    seen = tw.seen(mark)
    t.note("%s: flags %s" % (what, flags_text(seen)[:10]))
    t.note("halts (begun, ended): %s" % halts_of(seen))
    t.note("started again: %s" % [(x[1], x[2], x[3], x[4]) for x in seen.started][:10])
    t.note("put back: %s" % [(x[1], x[2], x[3]) for x in seen.put_back][:6])
    t.note("the log from the fault on:\n%s" % seen.tail(40))
    return seen


def check_ok(t, tw):
    rc, out = tw.check()
    t.note("the records check:\n%s" % "\n".join("      " + l for l in out.strip().split("\n")[-4:]))
    t.expect(rc == 0, "`tower door check` finds nothing wrong", out.strip()[-500:])
    return rc, out


# ---------------------------------------------------------------- 1. a wave number held high or low
#
# A member takes its coordinator's wave number as it is, down as well as up (main.rs
# 2244-2256), and a coordinator finds a member wrong whose numbers stay ahead of its own
# for the silence time ("wave ahead", 2041-2055). A coordinator's or a member's wave file
# held at another number for a while stands for that process gone wrong. Four earlier
# reports list "a coordinator's wave file held high for longer than the silence time" as
# not tried.

HOLD_WAVE = r'''W=$(cat wave/WHO)
H=VALUE
end=$(( NOW + MS ))
while [ NOW -lt $end ]; do i=0; while [ $i -lt 20 ]; do printf '%s' "$H" > wave/.WHO.oatest && mv -f wave/.WHO.oatest wave/WHO; i=$((i+1)); done; done
echo "held WHO at $H (it was $W)"'''.replace("NOW", G.NOW)


def wave_held(t, levels, who, value, ms=1000, other=None):
    ww, aw = world_work(levels), agent_work(levels)
    with t.tower(levels=levels, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 15), "the tower is calm before the fault", tw.status()[-400:])
        steps = tw.steps()
        mark = tw.state()["logn"]
        rc, out = tw.sh(once(HOLD_WAVE.replace("WHO", who).replace("VALUE", value).replace("MS", str(ms))), timeout=60)
        t.note("the shell: %r" % out.strip()[-80:])
        calm = tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 20)
        seen = report(t, tw, mark, "wave of %s held at %s for %d ms" % (who, value, ms))
        t.expect(calm, "the tower is calm again within 20 s", tw.status()[-500:])
        if other:
            t.expect(other not in seen.halts, "%s, whose towers the fault is not in, does not halt" % other, halts_of(seen))
        goes_on(t, tw, levels, steps)
        check_ok(t, tw)
        rc, out = tw.sh("cat %s/wave/%s; echo; cat %s/wave/T" % (DIR, who, DIR))
        t.note("wave of %s and of T now: %r" % (who, out.strip()))


@test
def wave_high_head_L2(t):
    """T0's wave file, the head of the world's tower, held for 1 s at its own number plus a thousand (two levels). It must be found and put right, the world's work go on, and the agent's work not halt."""
    wave_held(t, 2, "T0", "$((W+1000))", other=agent_work(2))


@test
def wave_high_coordinator_L3(t):
    """T00's wave file, a coordinator of a ring at the bottom of the world's tower, held for 1 s at its own number plus a thousand (three levels)."""
    wave_held(t, 3, "T00", "$((W+1000))", other=agent_work(3))


@test
def wave_high_member_L2(t):
    """T01's wave file, a member of the world's ring, held for 1 s at its own number plus a thousand (two levels)."""
    wave_held(t, 2, "T01", "$((W+1000))", other=agent_work(2))


@test
def wave_low_head_L3(t):
    """T1's wave file, the head of the agent's first tower, held for 1 s at 1 (three levels): its members take it down and take their vouches and words back. Then everything must come back up, and the world's work not halt."""
    wave_held(t, 3, "T1", "1", other=world_work(3))


@test
def wave_high_head_long_L2(t):
    """T2's wave file, the head of the agent's second tower, held for 3 s at its own number plus a thousand (two levels): longer than T finds it ahead and starts it again."""
    wave_held(t, 2, "T2", "$((W+1000))", ms=3000, other=world_work(2))


# ---------------------------------------------------------------- 2. the bounds made after review 16, run
#
# The mending after review 16 cut what is told of a log line to MOST_LINE bytes (`short`
# in agent.rs) and read what waits to come in with bytes that are no text shown as such
# (`read_lossy`, `next_event` and `waits` in world.rs). The three targeted reviews of it
# read the code only. These tests run it.

def disk_log(tw):
    rc, out = tw.sh("cat %s/log" % DIR)
    return out


def pass_of(tw, action):
    for p in reversed(tw.state()["passes"]):
        if p["action"] == action and p["result"]:
            return p
    return None


# A line in the log as the world's work would write a halt, three hundred thousand bytes
# long, made of a character of two bytes, so that byte 4096 falls inside a character.
LONG_HALT = r'''t=$(tail -n 1 log | cut -d' ' -f1)
{ printf '%s WHO HALT: ' "$t"; head -c 150000 /dev/zero | tr '\0' 'x' | sed 's/x/\xc3\xa9/g'; echo; } >> log
echo planted $(wc -c < log)'''


def long_halt_line(t, slow):
    ww, aw = world_work(2), agent_work(2)
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 15), "the tower is calm before the fault", tw.status()[-400:])
        mark = tw.state()["logn"]
        rc, out = tw.sh(once(LONG_HALT.replace("WHO", ww)), timeout=60)
        t.note("the shell: %r" % out.strip()[-60:])
        tw.script.then("say one", "say two", "say three")
        tw.release_agent()
        if slow:
            # The turn after the one held: told of the planted line, and held as a slow
            # model would hold it.
            t.need(tw.wait(lambda: pass_of(tw, "say one"), 30), "the held turn ends", tw.status()[-300:])
            tw.hold_agent()
            time.sleep(12.0)
            tw.release_agent()
        done = tw.wait(lambda: pass_of(tw, "say three"), 40)
        tw.hold_agent()
        seen = report(t, tw, mark, "a HALT line of 300,000 bytes planted in the log")
        lines = [l.raw for l in seen.lines]
        took = [l for l in lines if " away from the tower's folder" in l]
        changed = [l for l in lines if "flag for T: folder changed" in l]
        rc, out = tw.sh("ls -l %s/agent | grep pass." % DIR)
        t.note("the agent's passes:\n%s" % "\n".join("      " + l for l in out.strip().split("\n")[-5:]))
        news = [len(p["news"]) for p in tw.state()["passes"]]
        t.note("length of what each kept pass was told of halts elsewhere: %s" % news)
        t.expect(done, "the agent takes its three turns", tw.status()[-400:])
        t.expect(not took, "nothing is taken away from the tower's folder", took[:3])
        t.expect(not changed, "no 'folder changed'", changed[:3])
        # The planted line itself reads as a HALT line; only the tower's own count.
        real = {w: [h for h in hs if len(h[0].raw) < 10000] for w, hs in seen.halts.items()}
        t.expect(not any(real.values()), "no work halts", {w: len(hs) for w, hs in real.items()})
        t.expect(max(news or [0]) < 20000, "what a pass is told of halts elsewhere is bounded", news)
        check_ok(t, tw)


@test
def long_halt_line_in_log_L2(t):
    """A line planted in the log as the world's work writes a halt, 300,000 bytes of a two-byte character (two levels). The agent is told of it at its next turn, cut short; nothing is taken away from the tower's folder, and nothing halts."""
    long_halt_line(t, slow=False)


@test
def long_halt_line_in_log_slow_model_L2(t):
    """The same, with the turn that is told of it held for twelve seconds, as a slow model would hold it."""
    long_halt_line(t, slow=True)


PLANT_EVENT = r'''n=$(printf '%015d-000000-000000-1' $(( $(date +%s%N) / 1000000 - 2000 )))
printf 'CONTENT\n' > events/.oatest && mv events/.oatest events/$n
echo $n'''


@test
def event_with_byte_in_text_L2(t):
    """One file planted in events/ under a fresh stamp: a put to /work whose text holds one byte that is no text (two levels). The world reads it with the byte shown as the mark for that, and the observers read it alike: the step stands, nothing halts, and what comes after it from outside arrives."""
    ww, aw = world_work(2), agent_work(2)
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 15), "the tower is calm before the fault", tw.status()[-400:])
        mark = tw.state()["logn"]
        rc, out = tw.sh(once(PLANT_EVENT.replace("CONTENT", r"put /work/planted.txt caf\351 au lait")))
        said = tw.you("put /work/real.txt", "Sent from outside.")
        arrived = tw.wait(lambda: tw.file("/work/real.txt") is not None, 20)
        seen = report(t, tw, mark, "an event with a byte that is no text")
        t.note("/work/planted.txt holds %r" % tw.file("/work/planted.txt"))
        t.expect(arrived, "the file put from outside afterwards arrives", said)
        t.expect(not seen.halts, "no work halts", halts_of(seen))
        rc, out = tw.sh("ls %s/events" % DIR)
        t.expect(not out.strip(), "nothing is left waiting", out.strip())
        check_ok(t, tw)


# ---------------------------------------------------------------- 3. a fault in the middle of a reorientation
#
# A reorientation is done by the agent's own work process between two turns (agent.rs
# 1302-1340): it writes what it forgets, sends the welcome email again by putting it with
# what waits to come in, and removes the request last. A shell loop waits for the first of
# those writes (`agent/wiped`) and ends the agent's work process at once, in the middle of
# the rest. Earlier reports list "a fault during a reorientation" as not tried.

KILL_IN_REORIENT = r'''w0=$(cat agent/wiped 2>/dev/null)
P=$(cut -d' ' -f3 beat/AW)
/usr/local/bin/tower door reorient >/dev/null
i=0
while [ $i -lt 20000 ]; do
  w=$(cat agent/wiped 2>/dev/null)
  if [ "$w" != "$w0" ]; then kill -9 $P; echo "ended $P after $i looks, wiped $w"; break; fi
  i=$((i+1))
done
ls agent | grep -c wipe'''


def kill_in_reorientation(t, levels):
    ww, aw = world_work(levels), agent_work(levels)
    with t.tower(levels=levels, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 15), "the tower is calm before the fault", tw.status()[-400:])
        steps = tw.steps()
        mark = tw.state()["logn"]
        tw.script.then("say before")
        rc, out = tw.sh("cd %s; { %s; } > /run/oatest/reorient.out 2>&1" % (DIR, KILL_IN_REORIENT.replace("AW", aw)), detach=True)
        time.sleep(0.3)
        tw.release_agent()
        # The welcome email comes again, and the agent answers it.
        got = tw.wait(lambda: any(f["p"] == "/mail/answered/2.txt" for f in tw.state()["world"]), 40)
        tw.hold_agent(timeout=30)
        seen = report(t, tw, mark, "the agent's work ended in the middle of a reorientation")
        complete = [l.raw for l in seen.lines if "reorientation complete" in l.what]
        did = [a for l, a in seen.agent_did()]
        st = tw.state()
        inbox = [f["p"] for f in st["world"] if f["p"].startswith("/mail/")]
        t.note("'reorientation complete' lines: %d; taken from the agent: %s; mail: %s" % (len(complete), did[-6:], inbox))
        rc, shell_out = tw.sh("cat /run/oatest/reorient.out")
        t.note("the shell: %r" % shell_out.strip()[-120:])
        rc, out = tw.sh("ls %s/agent | grep -c '^wipe$'; cat %s/agent/wiped; ls %s/events" % (DIR, DIR, DIR))
        t.note("agent/wipe there, wiped, events: %r" % out.strip())
        t.expect(seen.started and any(x[2] == aw for x in seen.started), "the agent's work is started again", [x[0].raw for x in seen.started][:3])
        t.expect(got, "the agent answers the welcome email that the reorientation sends", tw.status()[-400:])
        welcomes = [p for p in inbox if p.startswith("/mail/answered/") or p.startswith("/mail/inbox/")]
        t.eq(sorted(welcomes), ["/mail/answered/1.txt", "/mail/answered/2.txt"], "the emails: the first welcome and the one the reorientation sent, each once and answered")
        t.expect(out.strip().split("\n")[0] == "0", "the request for a reorientation is gone", out.strip())
        t.expect(tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 15), "the tower is calm again", tw.status()[-400:])
        check_ok(t, tw)


@test
def kill_in_reorientation_L2(t):
    """The agent's work process ended at the moment it has begun a reorientation (two levels). A new life must do the reorientation once more, the welcome email come once, the agent answer it and go on."""
    kill_in_reorientation(t, 2)


@test
def kill_in_reorientation_L3(t):
    """The same at three levels."""
    kill_in_reorientation(t, 3)


# ---------------------------------------------------------------- 4. what the agent's own process reads of the world
#
# The world's observers read the world with `load`, which stops past what the world can
# hold, and put it back by `store`, which takes away no more than 5,000 names at a time
# (world.rs 297-374, 405-432): a folder of the world filled with a hundred thousand names
# is emptied over several put-backs, a few seconds in all. The agent's own work process,
# in the other two towers, also reads the world, directly and with no bound: at the start
# of every turn it lists /mail/inbox and reads every email in it (`messages`, agent.rs
# 141-177), and gives the first to the model to answer. One shell command that fills
# /mail/inbox, a fault in the world's tower, is then read in full by the agent's process
# at each of its turns while the world's observers empty the folder.

INBOX_FLOOD = r'''mkdir -p world/mail/inbox && perl -e 'for my $i (2..NUM+1) { open(my $f, ">", "world/mail/inbox/$i.txt") or die "at $i: $!"; close $f } print "made NUM\n"' '''


def inbox_flood(t, n, levels=2, watch=25.0):
    ww, aw = world_work(levels), agent_work(levels)
    with t.tower(levels=levels, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 15), "the tower is calm before the fault", tw.status()[-400:])
        steps = tw.steps()
        mark = tw.state()["logn"]
        tw.script.cycle("say a", "say b", "say c")
        tw.release_agent()
        time.sleep(1.5)
        began = time.time()
        rc, out = tw.sh(once(INBOX_FLOOD.replace("NUM", str(n))), timeout=300)
        t.note("the shell (%.1f s): %r" % (time.time() - began, out.strip()[-60:]))
        counts = []
        end = time.time() + watch
        while time.time() < end:
            rc, c = tw.sh("ls -f %s/world/mail/inbox 2>/dev/null | wc -l" % DIR)
            counts.append(c.strip())
            if c.strip() in ("2", "0"):
                break
            time.sleep(1.5)
        time.sleep(4.0)
        tw.hold_agent(timeout=30)
        t.note("names in world/mail/inbox, every second and a half: %s" % counts)
        seen = report(t, tw, mark, "%d empty files made in /mail/inbox" % n)
        st = tw.state()
        given = [(p["p"], p["message"][:70]) for p in st["passes"] if re.search(r"/mail/inbox/([2-9]|\d\d+)\.txt", p["message"])]
        replies = [a for l, a in seen.agent_did() if a.startswith("reply ")]
        restarted = [x[0].raw for x in seen.started if x[2] == aw]
        cut = [(p["p"], p["result"][:60]) for p in st["passes"] if p["cut"]]
        t.note("passes given an email: %s" % given[:6])
        t.note("what the world answered the agent's replies: %s" % [(p["action"][:30], p["result"][:80]) for p in st["passes"] if p["action"].startswith("reply ")][:4])
        t.note("the agent's work, in the log: %s" % [l.raw[:120] for l in seen.lines if l.who == aw or (l.what.startswith("started %s" % aw))][:8])
        t.note("replies the world took from the agent: %s; the agent's passes cut short: %s" % (replies[:4], cut[:4]))
        t.expect(not restarted, "the agent's work process, in towers the fault is not in, is not started again", restarted[:4])
        t.expect(aw not in seen.halts, "the agent's work does not halt", halts_of(seen))
        t.expect(not given, "the agent is given no email that never stood in a world its observers vouched for", given[:4])
        t.expect(tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 30), "the tower is calm again", tw.status()[-400:])
        goes_on(t, tw, levels, tw.steps())
        check_ok(t, tw)


@test
def inbox_flooded_L2(t):
    """A hundred thousand empty files made in /mail/inbox under the names emails have, by one shell command, while the agent takes its turns (two levels). The world's observers must empty the folder; the agent's work, which is in the other towers, must not be started again or halt, and must not be given those files to answer."""
    inbox_flood(t, 100000)


@test
def inbox_flooded_L3(t):
    """The same at three levels."""
    inbox_flood(t, 100000, levels=3)


@test
def inbox_flooded_30k_L2(t):
    """The same with thirty thousand files (two levels)."""
    inbox_flood(t, 30000)


# The same for /work, which the agent's process also reads directly at the start of every
# turn: it counts every file under it, in folders and all (`waiting_line`, agent.rs
# 407-426), and takes the first by name for its desk (`on_desk`, 938-946).
WORK_FLOOD = r'''mkdir -p world/work && perl -e 'for my $i (1..NUM) { open(my $f, ">", sprintf("world/work/a%06d.txt", $i)) or die "at $i: $!"; close $f } print "made NUM\n"' '''


@test
def work_flooded_L2(t):
    """A hundred thousand empty files made in /work by one shell command, while the agent takes its turns (two levels). The agent's work must not be started again or halt, and must not be told of notes that never stood in a world its observers vouched for, or take one for its desk."""
    ww, aw = world_work(2), agent_work(2)
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 15), "the tower is calm before the fault", tw.status()[-400:])
        mark = tw.state()["logn"]
        tw.script.cycle("say a", "say b", "say c")
        tw.release_agent()
        time.sleep(1.5)
        rc, out = tw.sh(once(WORK_FLOOD.replace("NUM", "100000")), timeout=300)
        t.note("the shell: %r" % out.strip()[-60:])
        desks = []
        end = time.time() + 12
        while time.time() < end:
            rc, d = tw.sh("cat %s/agent/desk 2>/dev/null; echo; ls -f %s/world/work 2>/dev/null | wc -l" % (DIR, DIR))
            desks.append(d.strip().replace("\n", " | "))
            time.sleep(1.0)
        time.sleep(4.0)
        tw.hold_agent(timeout=30)
        t.note("the agent's desk and the names in world/work, every second: %s" % desks)
        seen = report(t, tw, mark, "100000 empty files made in /work")
        st = tw.state()
        told = [(p["p"], p["waiting"][:60]) for p in st["passes"] if re.search(r"(\d+) notes are waiting", p["waiting"]) and int(re.search(r"(\d+) notes", p["waiting"]).group(1)) > 0]
        restarted = [x[0].raw for x in seen.started if x[2] == aw]
        t.note("passes told of notes waiting: %s" % told[:6])
        t.expect(not restarted, "the agent's work process, in towers the fault is not in, is not started again", restarted[:4])
        t.expect(not told, "the agent is told of no note that never stood in a world its observers vouched for", told[:4])
        t.expect(not [d for d in desks if d.startswith("/work/a0")], "the agent takes no planted file for its desk", desks[:4])
        t.expect(tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 30), "the tower is calm again", tw.status()[-400:])
        check_ok(t, tw)


@test
def inbox_flooded_3k_L2(t):
    """The same with three thousand files, which one put-back takes away (two levels)."""
    inbox_flood(t, 3000)


# ---------------------------------------------------------------- 5. honest sizes at four levels
#
# A file of the kinds every observer reads of the others in every cycle is read only if it
# is no longer than its kind allows (`most_small`, main.rs 589-595), and the look takes a
# longer one away as not the tower's. The largest honest flag file is that of an observer
# that hears the most flags at once: after every process is ended at once, at four levels.
# This measures the largest of each kind in the seconds after a `killall`.

SIZES = r'''end=$(( NOW + 6000 ))
best=""
while [ NOW -lt $end ]; do
  for k in flag beat wave wiring vouch roll; do
    m=$(ls -l $k 2>/dev/null | awk 'NR>1 && $5>m {m=$5} END {print m+0}')
    echo "$k $m"
  done
done | sort -k1,1 -k2,2n | awk '{m[$1]=$2} END {for (k in m) print k, m[k]}'
echo "log $(awk '{ if (length($0) > m) m = length($0) } END { print m+0 }' log)"
echo "pass $(ls -l agent 2>/dev/null | awk '$9 ~ /^pass\./ && $5>m {m=$5} END {print m+0}')"
echo "halted $(wc -c < agent/halted 2>/dev/null || echo 0)"'''.replace("NOW", G.NOW)

MOST = {"flag": 262144, "beat": 4096, "wave": 4096, "wiring": 4096, "vouch": 4096, "roll": 4096, "pass": 262144, "halted": 1 << 20}


@test
def honest_sizes_after_killall_L4(t):
    """Every process but the top one ended at once, at four levels, while the agent waits in the middle of a turn. In the six seconds after, the largest file of each kind every observer reads of the others must stay within what its kind allows, and nothing honest may be taken away as not the tower's."""
    with t.tower(levels=4, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 30), "the tower is calm before the fault", tw.status()[-400:])
        mark = tw.state()["logn"]
        rc, out = tw.sh("cd %s && /usr/local/bin/tower door killall >/dev/null && %s" % (DIR, SIZES), timeout=90)
        sizes = dict((l.split()[0], int(l.split()[1])) for l in out.strip().split("\n") if len(l.split()) == 2 and l.split()[1].isdigit())
        t.note("largest of each kind in the six seconds after the killall: %s" % sizes)
        calm = tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 30)
        seen = tw.seen(mark)
        took = [f[0].raw[:160] for f in seen.flags if f[3] == "folder changed"]
        away = [l.raw[:160] for l in seen.lines if "away from the tower's folder" in l.what]
        refused = [l.raw[:160] for l in seen.lines if "refused a process" in l.what]
        t.note("'folder changed': %s; taken away: %s; refused: %s" % (took[:4], away[:6], refused[:4]))
        t.expect(calm, "the tower is calm again within 30 s", tw.status()[-400:])
        for k, most in MOST.items():
            t.expect(sizes.get(k, 0) <= most // 4, "the largest %s file stays well within %d bytes (a quarter of it)" % (k, most), sizes.get(k))
        t.expect(not took, "nothing of the tower's own is taken away as not the tower's", took[:4])
        check_ok(t, tw)
honest_sizes_after_killall_L4.alone = True


if __name__ == "__main__":
    sys.exit(main("hunt_17.py: fault-injection review 17", shell=True))
