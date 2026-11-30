# The tower in a container. The binary is built outside, for Linux, with no dependencies:
#   cargo build --release --target x86_64-unknown-linux-musl      (in tower/)
# The image is built from the folder above this one, so that it can take the files the
# world begins with and the files of the shelf:
#   python collect_docs.py
#   docker build -f tower/Dockerfile -t sos-tower .
# The tower runs as the container's first process. No init process is put in front of it.
#
# The image begins from nothing. It holds the tower's one program and the files below, and
# no shell and no other program: nothing can be run in the container but the tower.
FROM scratch
COPY --chmod=755 tower/target/x86_64-unknown-linux-musl/release/tower /usr/local/bin/tower
# The files the world begins with: the README and the library.
COPY seed/ /usr/share/tower/seed/
COPY library/ /usr/share/tower/seed/library/
# The shelf: folders that can be read and that nothing in the world changes.
COPY wikipedia/ /usr/share/tower/shelf/wikipedia/
# What the agent can read about what it is: the model's documents, its Lean files and the
# tower's own source, collected by collect_docs.py.
COPY docs/ /usr/share/tower/shelf/docs/
# The place where the tower's folder is put, in memory, when the container is run. There is
# no program in the image to make a folder with, so it is made here.
WORKDIR /run/tower
WORKDIR /
ENV TOWER_DIR=/run/tower TOWER_LEVELS=2 TOWER_MS=33 \
    TOWER_SEED=/usr/share/tower/seed TOWER_SHELF=/usr/share/tower/shelf \
    TOWER_MODEL_AT=sos-model:11434 TOWER_MODEL=qwen3:30b
ENTRYPOINT ["/usr/local/bin/tower", "run"]
