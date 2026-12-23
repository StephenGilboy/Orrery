### D-57 The gate builds its own container [ENGINEERING 2026-12-23]

`check.sh` builds the image from `development/gate/Dockerfile` and runs the gate in it. The base image is pinned by digest and its packages come from a dated snapshot of the distribution, so the same commit gives the same tools. The CI workflow names no image and only calls `check.sh`. When the environment has a proxy and a CA certificate, `check.sh` passes them in, for the build and the run, and keeps them out of the image. It mounts the checkout and, for a linked worktree, the common git folder.

*Why:* The image holds Rust, Python, git and later a graphics driver, so no published image will do. An image of our own has no digest until it is published, and the CI token may only read. A graphics driver that moves would change every stored image. With one place that names the image there is nothing to compare. Tried in an agent's container on Dec 23, 2026: the build works only with the proxy and the certificate passed in, and git works in a worktree only with the common folder mounted.

*Way back:* Publish the image to a registry and pin it by digest, once building it costs too much time in CI.
