"""Collects into docs/ what the tower's agent can read about what it is: the plain texts
of docs-plain/ at the top, and under technical/ the model's documents, its Lean files, and
the tower's own source. Run once before the image is built:

    python collect_docs.py

It copies from the kit this example is part of, two folders up, and from tower/src here. The
folder docs/ becomes the read-only folder /docs of the agent's world.
"""
import os
import shutil
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.join(HERE, "..", "..")
OUT = os.path.join(HERE, "docs")

# (from, to) pairs. A folder is copied file by file, and only files with these endings.
ENDINGS = (".md", ".lean", ".rs", ".txt")
PAIRS = [
    (os.path.join(HERE, "docs-plain"), ""),
    (os.path.join(KIT, "sos-threat-model", "reference", "model.md"), "technical/model/the-model.md"),
    (os.path.join(KIT, "sos-threat-model", "reference", "eight-properties.md"), "technical/model/eight-properties.md"),
    (os.path.join(KIT, "lean-proof", "README.md"), "technical/model/lean-proof.md"),
    (os.path.join(KIT, "lean-proof", "statements.md"), "technical/model/lean-statements.md"),
    (os.path.join(KIT, "lean-proof", "method.md"), "technical/model/lean-method.md"),
    (os.path.join(KIT, "lean-proof", "living-things.md"), "technical/model/living-things.md"),
    (os.path.join(KIT, "model-check", "README.md"), "technical/model/model-check.md"),
    (os.path.join(KIT, "model-check", "model-spec.md"), "technical/model/model-spec.md"),
    (os.path.join(KIT, "model-check", "least-ring", "model-spec-scope.md"), "technical/model/model-spec-scope.md"),
    (os.path.join(KIT, "model-check", "join", "model-spec-join.md"), "technical/model/model-spec-join.md"),
    (os.path.join(KIT, "lean-proof", "SelfObserving.lean"), "technical/lean/SelfObserving.lean"),
    (os.path.join(KIT, "lean-proof", "SelfObserving"), "technical/lean"),
    (os.path.join(HERE, "tower", "src"), "technical/tower"),
]


def main():
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    if os.path.isdir(OUT):
        shutil.rmtree(OUT)
    n = size = 0
    for src, to in PAIRS:
        if os.path.isdir(src):
            files = [(os.path.join(src, f), (to + "/" + f).lstrip("/")) for f in sorted(os.listdir(src)) if f.endswith(ENDINGS)]
        else:
            files = [(src, to)]
        for a, b in files:
            if not os.path.isfile(a):
                sys.exit("missing: " + a)
            text = open(a, encoding="utf-8").read().replace("\r\n", "\n")
            path = os.path.join(OUT, *b.split("/"))
            os.makedirs(os.path.dirname(path), exist_ok=True)
            open(path, "w", encoding="utf-8", newline="\n").write(text)
            n += 1
            size += len(text.encode("utf-8"))
    print(f"{n} files, {size / 1000:.0f} kB, in docs/")


if __name__ == "__main__":
    main()
