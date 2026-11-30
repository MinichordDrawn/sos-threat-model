"""Targeted review 2, made by reading only: what it suspected of the rule for claims of
lives, the count of lives, the latest pass and the agent's look for passes that are not
its own. The reviewer ran nothing. These tests were written from its cases.

  planted_claim_below_L2      one claim of T01 planted below its real ones: the real ones
                              were judged against it and taken away, and T01's life went back
  planted_claims_far_above_L2 three claims planted far above: the real ones were taken away
                              as old, T01 ended itself and was started at the planted number
  number_too_long_L2          a claim and a key with a number of twenty digits, which is no
                              number the tower counts with: never judged
  planted_pass_while_halted_L2  a pass that is not the agent's, put there while the agent's
                              work is halted: it stood for as long as the halt
  submit_held_wrong_L2        the action handed in held at a pass above every pass there is:
                              the latest pass was read as none

    python target_2.py --list
    python target_2.py -k planted -v

Standard library only. Needs Docker, the image oatest-tower, and oatest-tower-shell.
"""

import re
import sys
import time

import gate as G
from harness import DIR, TESTS, agent_work, main, test, world_work

del TESTS[:]  # gate.py's own tests are not run from this file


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


def passes(tw):
    rc, out = tw.sh("ls %s/agent" % DIR)
    return sorted(int(m.group(1)) for m in re.finditer(r"^pass\.(\d+)$", out, re.M))


def kill_and_wait(t, tw, name, times):
    """Ends an observer at the backdoor, `times` times, each after the one before is repaired."""
    for i in range(times):
        mark = tw.state()["logn"]
        tw.door("kill %s" % name)
        t.need(tw.wait(lambda: any(x[2] == name for x in tw.seen(mark).started), 10), "%s is started again after kill %d" % (name, i + 1), tw.status()[-300:])
        t.need(tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 10), "the tower is calm again after kill %d" % (i + 1), tw.status()[-300:])


def held_for(kind, name, text, ms):
    """A shell that holds a file of the tower's at a wrong value for MS milliseconds."""
    return r'''cd %s
%s
end=$(( %s + %d ))
while [ %s -lt $end ]; do i=0; while [ $i -lt 20 ]; do printf '%s' > %s/.%s.oatest && mv -f %s/.%s.oatest %s/%s; i=$((i+1)); done; done
%s
''' % (DIR, G.MARK, G.NOW, ms, G.NOW, text, kind, name, kind, name, kind, name, G.MARK)


# ---------------------------------------------------------------- claims of lives

@test
def planted_claim_below_L2(t):
    """T01 is ended three times and started again each time, so that it lives life 4 and its claims are life/T01.3 and T01.4. Then life/T01.1 is written, once (two levels). The planted claim is below the life that runs: it must go with no flag, the real claims must stay, and T01 must not be started again or have its life go back."""
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm", tw.status())
        kill_and_wait(t, tw, "T01", 3)
        before = claims(tw, "T01")
        life = life_of(tw, "T01")
        t.note("T01 lives life %s, its claims: %s" % (life, before))
        mark = tw.state()["logn"]
        rc, out = tw.sh("cd %s && printf x > life/T01.1 && echo made" % DIR)
        t.need(rc == 0 and "made" in out, "the claim is planted", out)
        time.sleep(4.0)
        seen = tw.seen(mark)
        flags, took = folder_found(seen)
        now = claims(tw, "T01")
        t.note("4 s later: claims %s; taken away: %s; flags: %s; started again: %s" % (now, took[:4], flags_text(seen)[:4], [x[0].raw for x in seen.started][:3]))
        t.expect(1 not in now, "the planted claim is taken away", now)
        t.expect(all(k in now for k in before), "T01's own claims are still there", (before, now))
        t.expect(not flags, "no 'folder changed' is raised: what was planted is below the life that runs, and of no use", flags_text(seen)[:4])
        t.expect(not seen.started, "nothing is started again", [x[0].raw for x in seen.started][:3])
        t.eq(life_of(tw, "T01"), life, "the life T01 lives")
        t.expect(not seen.halts, "no work halts", sorted(seen.halts))


@test
def planted_claims_far_above_L2(t):
    """Three claims of T01 written at once far above its life: life/T01.1000, 1001 and 1002 (two levels). They do not follow on from the life that runs: they must be found and taken away, T01's own claims must stay, and T01 must not end itself or be started again."""
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm", tw.status())
        kill_and_wait(t, tw, "T01", 2)
        before = claims(tw, "T01")
        life = life_of(tw, "T01")
        mark = tw.state()["logn"]
        rc, out = tw.sh("cd %s/life && printf x > T01.1000 && printf x > T01.1001 && printf x > T01.1002 && echo made" % DIR)
        t.need(rc == 0 and "made" in out, "the claims are planted", out)
        gone = tw.wait(lambda: not [k for k in claims(tw, "T01") if k >= 1000], 5)
        time.sleep(2.0)
        seen = tw.seen(mark)
        flags, took = folder_found(seen)
        now = claims(tw, "T01")
        t.note("claims before %s, now %s; taken away: %s; flags: %s; started again: %s" % (before, now, took[:4], flags_text(seen)[:4], [x[0].raw for x in seen.started][:3]))
        t.expect(gone, "the three planted claims are taken away within five seconds", now)
        t.expect(flags, "'folder changed' is raised for them", flags_text(seen)[:4])
        t.expect(all(k in now for k in before), "T01's own claims are still there", (before, now))
        t.expect(not seen.started, "nothing is started again", [x[0].raw for x in seen.started][:3])
        t.eq(life_of(tw, "T01"), life, "the life T01 lives")
        t.expect(tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 10), "the tower is calm again and no work is halted", tw.status())


@test
def number_too_long_L2(t):
    """A claim of a life and a key in once/ whose numbers have twenty digits, more than any number the tower counts with: life/T01.18446744073709551615 and once/WT0.99999999999999999999 (two levels). The tower writes no file of such a name: both must be found and taken away, and nothing started again."""
    ww = world_work(2)
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm", tw.status())
        life = life_of(tw, "T01")
        mark = tw.state()["logn"]
        rc, out = tw.sh("cd %s && printf x > life/T01.18446744073709551615 && printf x > once/%s.99999999999999999999 && echo made" % (DIR, ww))
        t.need(rc == 0 and "made" in out, "the two files are made", out)
        left = lambda: tw.sh("cd %s && ls life once | grep -c -E '18446744073709551615|99999999999999999999'" % DIR)[1].strip()
        t.expect(tw.wait(lambda: left() == "0", 5), "both are taken away within five seconds", left())
        seen = tw.seen(mark)
        flags, took = folder_found(seen)
        t.note("taken away: %s; flags: %s" % (took[:4], flags_text(seen)[:4]))
        t.expect(flags, "'folder changed' is raised for them", flags_text(seen)[:4])
        t.expect(not seen.started, "nothing is started again", [x[0].raw for x in seen.started][:3])
        t.eq(life_of(tw, "T01"), life, "the life T01 lives")
        t.expect(tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 10), "the tower is calm again and no work is halted", tw.status())


# ---------------------------------------------------------------- the agent's passes

# A flag of T1's own, for its own scope, kept in its flag file for four seconds. T1 writes
# its file again every cycle, and the shell writes the flag back at once. Everything
# beneath T1 is stopped for as long, and the agent's work is halted.
HELD_FLAG = r"""cd TOWERDIR
MARK
perl -e '
  my $end = time + 4;
  while (time < $end) {
    my ($l, $c) = (1, 1);
    if (open(my $b, "<", "beat/T1")) { my $x = <$b>; close $b; my @w = split(" ", $x // ""); $l = $w[0] if defined $w[0]; $c = $w[1] if defined $w[1]; }
    if (open(my $f, ">", "flag/.T1.oatest")) { print $f "T1 T1 $l $c own silent T10\n"; close $f; rename("flag/.T1.oatest", "flag/T1"); }
  }
'
MARK
""".replace("TOWERDIR", DIR).replace("MARK", G.MARK)


@test
def planted_pass_while_halted_L2(t):
    """A flag of its own for its own scope is held in the flag file of T1, the head of the agent's first tower, for four seconds, so that the agent's work is halted for that long (two levels). During the halt a pass with a far higher number than the agent's is put in its folder. The agent's process must take it away while it is still halted."""
    aw = agent_work(2)
    with t.tower(levels=2, shell=True) as tw:
        tw.hold_agent()
        t.need(tw.wait(tw.calm, 10), "the tower is calm", tw.status())
        mark = tw.state()["logn"]
        tw.sh(HELD_FLAG, detach=True)
        halted = tw.wait(lambda: aw in tw.seen(mark).open_halts(), 3)
        t.need(halted, "the agent's work is halted while the flag is held", tw.status()[-300:])
        own = passes(tw)
        rc, out = tw.sh("cd %s && printf x > agent/pass.1000000000 && echo made" % DIR)
        t.need(rc == 0 and "made" in out, "the pass is planted", out)
        gone = tw.wait(lambda: 1000000000 not in passes(tw), 1.5)
        still = aw in tw.seen(mark).open_halts()
        t.note("the agent's passes before: %s; the planted one gone within 1.5 s: %s; still halted then: %s" % (own, gone, still))
        t.expect(gone, "the planted pass is taken away within a second and a half", passes(tw)[-3:])
        t.expect(still, "and the agent's work was still halted when it went (the test is of the halted case)", "the halt had ended")
        t.expect(all(p in passes(tw) for p in own), "the agent's own passes are still there", (own, passes(tw)))
        t.expect(tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 15), "the tower is calm again after the hold", tw.status())


@test
def submit_held_wrong_L2(t):
    """The agent takes some turns. Then agent/submit, the action handed in, is held for a second and a half at a pass far above every pass there is (two levels). The agent's observers find it and put it back. Meanwhile the latest pass must not be read as none: the page must go on showing the agent's turns."""
    with t.tower(levels=2, shell=True) as tw:
        tw.script.then("say one", "say two", "say three", "say four", "say five", "say six")
        t.need(tw.wait(lambda: len(passes(tw)) >= 5, 30), "the agent has taken five turns", tw.status())
        tw.hold_agent(timeout=15)
        t.need(tw.wait(tw.calm, 10), "the tower is calm", tw.status())
        own = passes(tw)
        shown = len(tw.state()["passes"])
        t.need(shown > 0, "the page shows the agent's turns before the fault", shown)
        mark = tw.state()["logn"]
        tw.sh(held_for("agent", "submit", "999999 999999\\nsay planted", 1500), detach=True)
        seen_counts = []
        for i in range(8):
            time.sleep(0.15)
            try:
                seen_counts.append(len(tw.state()["passes"]))
            except Exception as e:
                seen_counts.append(-1)
        t.note("turns the page showed while the hand-in was held wrong: %s (before: %d)" % (seen_counts, shown))
        t.expect(min(seen_counts) > 0, "the page shows the agent's turns all through the hold", seen_counts)
        t.expect(tw.wait(lambda: tw.calm() and not tw.seen(mark).open_halts(), 15), "the tower is calm again after the hold", tw.status())
        t.expect(all(p in passes(tw) for p in own), "the agent's own passes are still there", (own, passes(tw)))


if __name__ == "__main__":
    sys.exit(main("target_2.py: targeted review 2", shell=True))
