"""Targeted review 1: the change that judges numbered names in the tower's own folder only
by what is known exactly (`strays`, `Files::life`, `restart` and `grown` in main.rs, and
`tidied` in agent.rs).

Each test puts one fault in a tower that is up and calm, or lets it run, and fails while
the program handles it wrongly. Faults in the tower's own folder are played as gate.py and
the hunts play them: by a shell in the second image, `oatest-tower-shell`, between two
"door resume T" marks.

The tests that fail on the program as it stood (28 November 2026):

  claims_run_from_two_above_L2
                     a run of claims of T01 that begins two above its life: the look takes
                     away one claim at a time, one a look, and "folder changed" halts both
                     works for as long as the run lasts
  full_of_claims_from_two_above_L2
                     the same run, filling the folder: review 10's finding 4 one step on
  full_of_lives_after_L2
                     review 10's own fill: the folder is emptied now, but two observers
                     start T01 again at once, one count stops at a gap the other made, and
                     T00 starts T01 again every third of a second for as long as the test
                     looks; the world's work stays halted
  beat_held_high_L2, beat_held_low_L2
                     T01's sign of life held at a wrong life number for 1.5 s: the look takes
                     its claims away as "long past" (or the newest as having "no life
                     before it"), lives are counted again from nothing, and T01 is started
                     again over and over until its count is back where it was
  archive_pushed_out_by_planted_copies_L2
                     160 small files under archive/ with step numbers far ahead: the look
                     takes the agent's real handed-in copies away as "older than the copies
                     that are kept", with no flag
  planted_pass_moves_reminders_L2
                     one planted agent/pass.N with a large N: before the agent takes it away,
                     Corporate reads it as the agent's turn, sends a reminder and moves the
                     next one to turn N and more, for good

  planted_record_old_L2
                     rec/T01.old planted where nothing was set aside: found and taken away,
                     and a second later the member that took it away finds its own removal
                     as "taken away ... what it held is lost": "folder changed" again

    python target_1.py --list
    python target_1.py -k beat -v

Standard library only. Needs Docker, the image oatest-tower, and oatest-tower-shell.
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


def folder_found(seen):
    flags = [f for f in seen.flags if f[3] == "folder changed"]
    took = [l.raw for l in seen.lines if l.what.startswith("took ") and "away from the tower's folder" in l.what]
    return flags, took


def claims(tw, name):
    rc, out = tw.sh("ls %s/life" % DIR)
    return sorted(int(m.group(1)) for m in re.finditer(r"^%s\.(\d+)$" % re.escape(name), out, re.M))


def life_of(tw, name):
    return {o["n"]: o["life"] for o in tw.state()["observers"]}.get(name)


def held_for(kind, name, text, ms):
    """A shell that holds a file of the tower's at a wrong value for MS milliseconds."""
    return r'''cd %s
%s
end=$(( %s + %d ))
while [ %s -lt $end ]; do i=0; while [ $i -lt 20 ]; do printf '%s' > %s/.%s.oatest && mv -f %s/.%s.oatest %s/%s; i=$((i+1)); done; done
%s
''' % (DIR, G.MARK, G.NOW, ms, G.NOW, text, kind, name, kind, name, kind, name, G.MARK)


def passes(tw):
    rc, out = tw.sh("ls %s/agent" % DIR)
    return sorted(int(m.group(1)) for m in re.finditer(r"^pass\.(\d+)$", out, re.M))


def archive_names(tw):
    rc, out = tw.sh("ls %s/archive" % DIR)
    return sorted(n for n in out.split() if not n.startswith("."))


def hand_in(t, tw):
    tw.script.then("write /notebook/n1.txt Kept for review.", "archive /notebook/n1.txt", "write /notebook/n2.txt Kept too.", "archive /notebook/n2.txt")
    tw.release_agent()
    t.need(tw.wait(lambda: len(archive_names(tw)) >= 2, 30), "two files of the notebook are archived", tw.status())


# ---------------------------------------------------------------- 1. a run of claims two above a life
#
# `strays` (main.rs 579-585) finds a claim not the tower's only when it is more than one
# above the life the process says it lives, and the claim just below it is not there. A
# run life/T01.(L+2), (L+3), ... has a claim below every one but the first. So at each look
# only the lowest is found and taken away, and the next is then the lowest. The three
# members of the top observer look about three times a second between them. Every look
# raises "folder changed", a flag for the top scope, and both works halt, until the run is
# gone. T01 itself is not disturbed: it counts its lives from its own (main.rs 1014), and
# L+1 is not there.
RUN_TWO_ABOVE = r'''cd %s
L=$(cut -d' ' -f1 beat/T01)
%s
i=$((L+2)); n=0; while [ $n -lt COUNT ] && printf 'x' > life/T01.$i 2>/dev/null; do i=$((i+1)); n=$((n+1)); done; echo "made $n from $((L+2)), life $L"
%s
''' % (DIR, G.MARK, G.MARK)


@test
def claims_run_from_two_above_L2(t):
    """600 small files named as lives of T01 from two above its life upward, life/T01.(L+2) to (L+601), made once (two levels). What is not the tower's must be found and taken away together: none of them may stand 20 s later, and the works may not stay halted."""
    ww, aw = world_work(2), agent_work(2)
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        before = claims(tw, "T01")
        mark = tw.state()["logn"]
        rc, out = tw.sh(RUN_TWO_ABOVE.replace("COUNT", "600"), timeout=60)
        t.note("claims of T01 before: %s; the shell: %r" % (before, out.strip()[-60:]))
        time.sleep(20.0)
        left = [k for k in claims(tw, "T01") if k not in before]
        seen = tw.seen(mark)
        flags, took = folder_found(seen)
        halts = {w: len(hs) for w, hs in seen.halts.items()}
        open_ = seen.open_halts()
        t.note("20 s later: %d of the 600 still stand; 'folder changed' %d times; taken-away lines %d, e.g. %s" % (len(left), len(flags), len(took), took[:3]))
        t.note("HALT lines: %s; still halted: %s" % (halts, open_))
        t.note("T01's life now %s (it was %s)" % (life_of(tw, "T01"), before[-1:]))
        # The tower keeps the newest three claims of a name, whoever wrote them, and the
        # process is started again once for the claim that stands above its life.
        t.expect(len(left) <= 3, "all but the newest few of the planted claims are taken away within 20 s", "%d still stand, %s .. %s" % (len(left), left[:1], left[-1:]))
        t.expect(not open_, "no work is still halted 20 s later", open_)
        again = [x for x in seen.started if x[2] == "T01"]
        t.expect(len(again) <= 3, "T01 is started again once or twice for it, and no more", [x[0].raw for x in again][:5])
        t.expect(len(flags) <= 6, "the fault is a detection once or a few times, not at every look", "%d detections" % len(flags))


# The same run, filling the folder to the last block: review 10's finding 4, one step on.
@test
def full_of_claims_from_two_above_L2(t):
    """The tower's folder filled to the last block, once, with small files named as lives of T01 from two above its life upward, with no gap among them (two levels). The tower must find them, make room, and both pieces of work go on within 100 s."""
    ww, aw = world_work(2), agent_work(2)
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        mark = tw.state()["logn"]
        rc, out = tw.sh(RUN_TWO_ABOVE.replace("COUNT", "40000"), timeout=240)
        rc, df1 = tw.sh("df -k %s | tail -1" % DIR)
        t.note("the shell: %r; the folder after: %r" % (out.strip()[-60:], " ".join(df1.split())))
        time.sleep(100.0)
        t.note("the container 100 s later (running, exit code): %r" % tw.running())
        rc, df2 = tw.sh("df -k %s | tail -1; ls %s/life | wc -l" % (DIR, DIR))
        t.note("the folder now: %r" % " ".join(df2.split()))
        try:
            seen = tw.seen(mark)
            flags, took = folder_found(seen)
            t.note("'folder changed': %d; taken-away lines: %d; HALT lines: %s; still halted: %s" % (len(flags), len(took), {w: len(h) for w, h in seen.halts.items()}, seen.open_halts()))
        except Exception as e:
            t.note("the log could not be read: %s" % e)
        try:
            steps = tw.steps()
        except Exception as e:
            t.expect(False, "the page's process answers 100 s after the fault", e)
            return
        tw.you("put /work/after.txt", "Text after the fault.")
        tw.script.then("say after the fault")
        tw.release_agent()
        moved = tw.wait(lambda: (lambda s: s[ww] > steps[ww] and s[aw] > steps[aw])(tw.steps()), 20)
        t.expect(moved, "both pieces of work take a step within 20 s, 100 s after the fault", tw.status()[-600:])


# Review 10's finding 4 as it was played there: lives of T01 that follow its last one, with
# no gap, to the last block. Now `restart` takes away the claims below the last it makes
# (main.rs 1212-1219), so the folder is emptied. But two observers that start T01 again at
# the same moment count its lives from nothing through sixteen thousand claims (main.rs
# 1004-1016) while the other takes them away, and a count that meets a gap stops there.
# Measured: whether T01 runs again, and how often it is started again after the first.
FILL_AFTER = r'''cd %s
L=$(cut -d' ' -f1 beat/T01)
%s
i=$((L+1)); n=0; while [ $n -lt 40000 ] && printf 'x' > life/T01.$i 2>/dev/null; do i=$((i+1)); n=$((n+1)); done; echo "made $n from $((L+1))"
%s
''' % (DIR, G.MARK, G.MARK)


@test
def full_of_lives_after_L2(t):
    """Review 10's fill: the tower's folder filled to the last block, once, with lives of T01 that follow its own, with no gap (two levels). 100 s later T01 must be running, started again a few times at most, and both pieces of work must go on."""
    ww, aw = world_work(2), agent_work(2)
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        mark = tw.state()["logn"]
        rc, out = tw.sh(FILL_AFTER, timeout=240)
        t.note("the shell: %r" % out.strip()[-60:])
        time.sleep(100.0)
        rc, d = tw.sh("cd %s; df -k . | tail -1; echo beat $(cat beat/T01); echo claims $(ls life | grep '^T01\\.' | sort -t. -k2 -n | tr '\\n' ' '); for p in /proc/[0-9]*; do c=$(tr '\\0' ' ' < $p/cmdline 2>/dev/null); case \"$c\" in *'observer T01 '*) echo proc ${p#/proc/} $c;; esac; done" % DIR)
        t.note("now: %s" % " | ".join(x.strip() for x in d.strip().splitlines()))
        seen = tw.seen(mark)
        started = [s for s in seen.started if s[2] == "T01"]
        by = {}
        for s in started:
            by[s[1]] = by.get(s[1], 0) + 1
        flags, took = folder_found(seen)
        t.note("T01 started again %d times, by %s; the first: %s; the last: %s" % (len(started), by, [(s[0].t, s[1], s[3]) for s in started[:6]], [(s[0].t, s[1], s[3]) for s in started[-3:]]))
        t.note("'folder changed': %d; taken-away lines: %s" % (len(flags), took[:4]))
        t.note("flags: %s; still halted: %s" % (flags_text(seen)[:8], seen.open_halts()))
        late = [s for s in started if s[0].t > started[0][0].t + 10] if started else []
        t.expect(not late, "T01 is not started again more than 10 s after the first start", "%d times, the last %s" % (len(late), late[-1][0].raw if late else None))
        steps = tw.steps()
        tw.you("put /work/after.txt", "Text after the fault.")
        tw.script.then("say after the fault")
        tw.release_agent()
        moved = tw.wait(lambda: (lambda s: s[ww] > steps[ww] and s[aw] > steps[aw])(tw.steps()), 20)
        t.expect(moved, "both pieces of work take a step after the fault", tw.status()[-500:])


# ---------------------------------------------------------------- 2. a sign of life that is wrong for a moment
#
# `strays` judges the claims of a name by the first number in beat/NAME (main.rs 573-584),
# a file one write changes. Held at a high number, every claim below it is "a claim of a
# life long past" and is taken away with no flag. The next `restart` counts lives from
# nothing (main.rs 1004-1013, 1205): it claims life 1 and starts T01 there. Every watcher
# that knew T01 at life L still counts from L (main.rs 1172), so the new life is not the
# latest it knows, and it finds T01 silent and starts it again, a life at a time, until the
# count is back at L. Each start is a "silent" flag and a halt of the world's work. Held at
# a low number, the newest claims have "no life before it" (main.rs 582): "folder changed",
# a flag for the top scope, which halts the agent's work too, and the claim of the life T01
# is living is taken away, with the same climb after.
def beat_held(t, text):
    ww, aw = world_work(2), agent_work(2)
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm", tw.status())
        # Some ordinary faults before, each found and put right: T01 lives a later life.
        for i in range(14):
            m = tw.state()["logn"]
            tw.door("kill T01")
            t.need(tw.wait(lambda: any(s[2] == "T01" for s in tw.seen(m).started), 10), "T01 is started again after kill %d" % (i + 1), tw.seen(m).tail(6))
            t.need(tw.wait(tw.calm, 15), "the tower is calm after kill %d" % (i + 1), tw.status())
        L = life_of(tw, "T01")
        before = claims(tw, "T01")
        t.note("T01 lives life %s; its claims: %s" % (L, before))
        mark = tw.state()["logn"]
        rc, out = tw.sh(held_for("beat", "T01", text, 1500), timeout=60)
        t.need(tw.wait(tw.calm, 40, 0.5), "the tower is calm again after the fault", tw.status())
        time.sleep(2.0)
        seen = tw.seen(mark)
        started = [s for s in seen.started if s[2] == "T01"]
        flags, took = folder_found(seen)
        t01_took = [x for x in took if "life/T01." in x]
        scopes = sorted({f[2] for f in seen.flags})
        halts = {w: len(hs) for w, hs in seen.halts.items()}
        last = seen.lines[-1].t if seen.lines else 0
        t.note("beat/T01 held at %r for 1.5 s" % text)
        t.note("T01 started again %d times: %s" % (len(started), [(s[0].t, s[3], s[4]) for s in started][:20]))
        t.note("claims of T01 taken away: %d, e.g. %s" % (len(t01_took), t01_took[:4]))
        t.note("'folder changed': %d; scopes flagged: %s; HALT lines: %s" % (len(flags), scopes, halts))
        t.note("T01 now lives life %s, claims %s" % (life_of(tw, "T01"), claims(tw, "T01")))
        m1, m2 = G.marks(tw, mark)
        # While the shell holds the file, every new life's sign of life is written over, and
        # T01 is started again about every grace time (ten cycles): that is the fault. Once
        # the shell has stopped, one more start at most is the repair.
        late = [s for s in started if m2 is not None and s[0].t > m2 + 0.7]
        if started:
            t.note("the shell held the file from %s to %s; T01 started from %.2f to %.2f; after the hold ended: %d starts, lives %s" % (m1, m2, started[0][0].t, started[-1][0].t, len(late), [s[3] for s in late][:20]))
        t.expect(len(late) <= 1, "once the file is no longer held, T01 is started again once at most", "%d times, lives %s" % (len(late), [s[3] for s in late][:20]))
        t.expect(all(s[3] > L for s in started), "every new life of T01 goes on from the life it was at (%s)" % L, sorted({s[3] for s in started}))
        t.expect(not seen.halts.get(aw) and "T" not in scopes, "the agent's work does not halt for a fault in the world's tower: no flag for the top scope", (halts, scopes))


@test
def beat_held_high_L2(t):
    """T01, a member at the bottom of the world's tower, is ended 14 times and started again each time, so that it lives life 15 (two levels). Then its sign of life, beat/T01, is held at '999999 1 1' for 1.5 s with a shell. Once the shell stops, T01 may be started again once at most, every new life must go on from 15, and only the world's work may halt."""
    beat_held(t, "999999 1 1")


@test
def beat_held_low_L2(t):
    """The same, with beat/T01 held at '1 1 1', a life long behind the one it lives."""
    beat_held(t, "1 1 1")


# ---------------------------------------------------------------- 3. the archive pushed out by planted copies
#
# `strays` keeps the copies of the 160 newest steps that have copies, counted over every
# name in archive/ (main.rs 599-614). A copy of a step older than those is the tower's own
# and of no more use, and is taken away with no flag. The count takes in names that are not
# the tower's: copies of steps the world never took. 160 of them with numbers far ahead
# make every real copy "older than the copies that are kept". The planted ones are taken
# away too, as "a copy of a step that did not stand", also with no flag. The real copies
# are the agent's handed-in work, which has left the world: nothing brings them back.
PLANT_COPIES = r'''cd %s
%s
i=0; while [ $i -lt 160 ]; do printf 'x' > archive/.c.oatest && mv -f archive/.c.oatest archive/$((900000+i))-planted.txt; i=$((i+1)); done
%s
''' % (DIR, G.MARK, G.MARK)


@test
def archive_pushed_out_by_planted_copies_L2(t):
    """Two files archived by the agent (two levels). Then 160 small files made in archive/ under names of copies of steps 900000 to 900159, far ahead of the world. The agent's real copies must still be there afterwards, and what was planted must be found."""
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm", tw.status())
        hand_in(t, tw)
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm before the fault", tw.status())
        had = archive_names(tw)
        mark = tw.state()["logn"]
        rc, out = tw.sh(PLANT_COPIES, timeout=60)
        time.sleep(4.0)
        now = archive_names(tw)
        seen = tw.seen(mark)
        flags, took = folder_found(seen)
        gone = [x for x in had if x not in now]
        planted_left = [x for x in now if x.endswith("-planted.txt")]
        served = {x: tw.get("/archived?f=" + x)[0] for x in had}
        t.note("copies before: %s; now: %d names, %d planted still there" % (had, len(now), len(planted_left)))
        t.note("taken-away lines: %s" % [x for x in took if "-planted" not in x][:4])
        t.note("'folder changed': %d; flags: %s" % (len(flags), flags_text(seen)[:6]))
        t.note("/archived for the real copies now answers: %s" % served)
        t.expect(had and not gone, "every real copy in archive/ is still there", "gone: %s" % gone)
        # A copy of a step the world has not taken is what the world's own work leaves when
        # a step of its own is put back, so it is taken away with a line in the log and no
        # flag. What must hold is that the planted copies go.
        t.expect(not planted_left, "every planted copy is taken away", planted_left[:4])


# ---------------------------------------------------------------- 4. a planted pass far ahead
#
# The look no longer judges the agent's passes by number (main.rs 489-490). The agent's
# own process takes away a pass above the one it is at, but only when its count next moves
# (agent.rs 1152-1167): not while it waits for the model or for the world, and not while it
# is halted. Until then the highest pass number in agent/ is read by others as the agent's
# turn (`agent::latest`, agent.rs 429). Corporate's reminder reads it every 400 ms
# (corporate.rs 76, 150-167): the turn has come, a reminder is sent, and the next is set
# at that turn and 44 to 88 more, in outside/remind. The planted pass is gone a moment
# later, and the agent's turns never reach that number.
@test
def planted_pass_moves_reminders_L2(t):
    """One file agent/pass.1000000000 made while the agent waits for the model (two levels). The agent must take it away, and nothing of the tower's may be set by it: Corporate's turn for its next reminder must stay near the agent's own turns."""
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm", tw.status())
        time.sleep(1.0)
        r0 = (tw.cat("outside", "remind") or "").strip()
        p0 = passes(tw)[-1]
        mark = tw.state()["logn"]
        tw.sh("cd %s\n%s\nprintf x > agent/.p.oatest && mv -f agent/.p.oatest agent/pass.1000000000\n%s\n" % (DIR, G.MARK, G.MARK))
        time.sleep(2.0)
        r1 = (tw.cat("outside", "remind") or "").strip()
        tw.script.then("say after the planted pass", "say and once more")
        tw.release_agent()
        gone = tw.wait(lambda: 1000000000 not in passes(tw), 30, 0.5)
        time.sleep(2.0)
        r2 = (tw.cat("outside", "remind") or "").strip()
        seen = tw.seen(mark)
        flags, took = folder_found(seen)
        tidy = [l.raw for l in seen.lines if "passes away that had a higher number" in l.what]
        mail = [l.raw for l in seen.lines if "reminder" in l.what or "mail A" in l.what][:3]
        t.note("agent at pass %d; outside/remind before %r, 2 s after the plant %r, after the agent took it away %r" % (p0, r0, r1, r2))
        t.note("the agent took it away: %s; its line: %s" % (bool(gone), tidy[:1]))
        t.note("'folder changed': %d; lines about a reminder: %s" % (len(flags), mail))
        t.expect(gone, "the planted pass is taken away", passes(tw)[-3:])
        t.expect(r2.isdigit() and int(r2) < p0 + 1000, "the next reminder is still due near the agent's own turns (it is at %d)" % p0, r2)


# ---------------------------------------------------------------- 5. a record's other name planted
#
# New in `grown` (main.rs 667-669): a file under a record's `.old` name that appears with
# nothing set aside is named and taken away. It is found and taken away. But `grown` has
# already written it into what the member holds (main.rs 672-677), so the member's next look
# finds the file it took away itself gone, and says so as a loss.
@test
def planted_record_old_L2(t):
    """rec/T01.old made once, 100 KB, where T01's record has not been set aside (two levels). It must be found and taken away, and T01's own record must stay."""
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm", tw.status())
        time.sleep(2.5)
        rc, out = tw.sh("ls -l %s/rec | grep T01" % DIR)
        t.note("rec before: %s" % " | ".join(" ".join(l.split()[4:]) for l in out.strip().splitlines()))
        mark = tw.state()["logn"]
        tw.sh("cd %s\n%s\nhead -c 100000 /dev/zero | tr '\\0' 'a' > rec/.T01.oatest && mv -f rec/.T01.oatest rec/T01.old\n%s\n" % (DIR, G.MARK, G.MARK))
        time.sleep(4.0)
        rc, out = tw.sh("ls -l %s/rec | grep T01" % DIR)
        seen = tw.seen(mark)
        found = [l.raw for l in seen.lines if l.what.startswith("found in the tower's folder")]
        flags, took = folder_found(seen)
        t.note("rec after: %s" % " | ".join(" ".join(l.split()[4:]) for l in out.strip().splitlines()))
        t.note("found: %s; 'folder changed': %d" % (found[:3], len(flags)))
        t.expect("T01.old" not in out, "rec/T01.old is taken away", out)
        t.expect(re.search(r"\sT01$", out, re.M), "T01's own record stays", out)
        t.expect(found and flags, "it is found ('folder changed')", found)
        # The member that took it away holds it as the file that stood there (main.rs
        # 672-677 keep what was read, 1375-1377 take it away after). At its next look the
        # file it took away itself is "taken away ... what it held is lost": a second
        # detection, a second time "folder changed", for nothing of the tower's.
        lost = [l for l in found if "rec/T01.old was taken away" in l]
        t.expect(not lost, "once it is taken away, nothing more is found: nothing of the tower's was lost", lost[:2])


if __name__ == "__main__":
    sys.exit(main("target_1.py: targeted review 1", shell=True))
