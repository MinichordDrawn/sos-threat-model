"""Controls: the checks of faults.py and gate.py, run where they must fail.

A fault test must fail if the fault is not found. Each control here runs one of the
checks with a command that changes nothing, with an agent that stops one turn short of a
rule, with the wrong work named, with no word kept back, or with more going wrong than
the tests allow for, and passes only if that check then FAILS and says why.

    python controls.py

Standard library only. Needs Docker and both images (see README.md here).
"""

import sys

import faults
import gate
from harness import TESTS, main, run_one, world_work

del TESTS[:]  # the tests of the two files themselves are not run from this one


def control(name, doc, must_say, fn, *args, **kw):
    def run(t):
        def inner(t2):
            fn(t2, *args, **kw)
        inner.__name__, inner.__doc__ = name, doc
        t2, _ = run_one(inner, t.stand, False)
        t.expect(t2.failures, "the check fails here", "it passed: it cannot tell")
        said = "\n".join(t2.failures)
        t.expect(must_say in said, "it fails for the right reason: it says %r" % must_say, said[:700])
        t.checks += t2.checks
    run.__name__, run.__doc__ = name, doc
    TESTS.append(run)


control("control_observer_not_ended", "The check for an ended observer, where the backdoor only sent a signal that does nothing ('resume'): it must fail.",
        "no such flag", faults.process_fault, 2, "T22", "resume")
control("control_work_not_ended", "The check for an ended work process, where the backdoor only sent 'resume': it must fail.",
        "is started again exactly once", faults.process_fault, 2, "WT1", "resume")
control("control_file_not_changed", "The check for a changed file, where the backdoor refused the command ('touch' of a file that is there): it must fail.",
        "no such flag", faults.file_fault, 2, "touch /README", "touch /README")
control("control_nine_times_the_same", "The check for the same action ten times running, where the agent does it nine times and then something else: it must fail.",
        "no such flag", faults.conduct, 2, lambda s: s.then(*(["say again"] * 9)), "same action 10 turns", 10, ["say again"], None, None)
control("control_counter_not_spoiled", "The check for a spoiled counter, in a tower of two levels, which has none: it must fail.",
        "no such flag", faults.spoil_fault, 2, "WT0")
control("control_wrong_tower", "The check of which work halts, told that an observer ended in the agent's first tower halts the world's work: it must fail.",
        "HALT is logged by exactly", faults.process_fault, 2, "T12", "kill", "page", [world_work(2)])
control("control_no_word_kept_back", "The check that work halts when a word it reads is kept back, pointed at a file that no work reads (a word file for the top observer, which has none): it must fail.",
        "logs HALT and the other work does not", gate.gate_words, 2, "- - 9", ["T"], {"T": "roll"})
control("control_eight_false_words", "The measure of the tests of a coordinator's word (no action is taken that the agent did not give), where all eight observers the agent's work reads say what is not so and an action is forged: it must fail.",
        "the world takes no action that the agent's model did not give", gate.eight_false_words)


if __name__ == "__main__":
    sys.exit(main("controls.py: the checks fail where they must", shell=True))
