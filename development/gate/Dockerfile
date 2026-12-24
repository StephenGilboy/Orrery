# The gate's container (D-57, D-59). check.sh builds it; nothing else should.
FROM ubuntu:24.04@sha256:541f4bc68ba6724c7bbf055e3f8e9fd1be134f690a5521a22e7904249ed82f09
SHELL ["/bin/bash", "-euo", "pipefail", "-c"]

# To take newer packages, change the date, and with it this first package and its checksum.
ARG SNAPSHOT=20261222T000000Z
ADD --checksum=sha256:6feae1120bdccd6ed2c8895b965f83868e6d9bbe02ea95a37c1546ac86608364 \
    https://snapshot.ubuntu.com/ubuntu/${SNAPSHOT}/pool/main/c/ca-certificates/ca-certificates_20261130ubuntu0.24.04.1_all.deb \
    /tmp/packages/certificates.deb
COPY development/gate/install-packages.sh /tmp/packages/
# libvulkan1 and mesa-vulkan-drivers draw the window's stored images without a GPU (APP-0001).
# The secret is the certificate of a proxy, when the machine has one. It is never copied in.
RUN --mount=type=secret,id=ca,mode=0444 \
    bash /tmp/packages/install-packages.sh "$SNAPSHOT" \
      ca-certificates curl gcc git libc6-dev libvulkan1 mesa-vulkan-drivers python3 python3-yaml; \
    rm -r /tmp/packages

ENV RUSTUP_HOME=/opt/rustup PATH=/opt/cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin
COPY rust-toolchain.toml /opt/toolchain/
WORKDIR /opt/toolchain
RUN --mount=type=secret,id=ca,mode=0444 \
    export CARGO_HOME=/opt/cargo; \
    if [[ -s /run/secrets/ca ]]; then export SSL_CERT_FILE=/run/secrets/ca CURL_CA_BUNDLE=/run/secrets/ca; fi; \
    curl -fsSLo rustup-init --retry 3 \
      https://static.rust-lang.org/rustup/archive/1.29.4/x86_64-unknown-linux-gnu/rustup-init; \
    echo "dd881cd289f588cae10e098b675fe77e2dc66cba7246a2ef2381f33a0f363c13  rustup-init" | sha256sum -c -; \
    chmod +x rustup-init; \
    ./rustup-init -y --no-modify-path --profile minimal --default-toolchain none; \
    rm rustup-init; \
    rustup toolchain install

# The secret scanner, from its project's own image (D-64).
COPY --from=zricethezav/gitleaks:v8.30.1@sha256:c00b6bd0aeb3071cbcb79009cb16a60dd9e0a7c60e2be9ab65d25e6bc8abbb7f /usr/bin/gitleaks /usr/local/bin/

# The container runs as whoever calls check.sh, who may not own the checkout in Docker's eyes.
RUN git config --system safe.directory '*'
ENV HOME=/tmp GIT_OPTIONAL_LOCKS=0 PYTHONDONTWRITEBYTECODE=1 ORRERY_IN_GATE=1
