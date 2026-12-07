# The Rust toolchain the Makefile and the CI run in: the official Rust image
# with Paper Muncher, the PDF engine of reports (docs/13-reports.md), so the
# tests print real PDFs. Paper Muncher's Debian package comes from its GitHub
# release, checked against its SHA-256, and installs in /opt/paper-muncher.
ARG RUST_BASE_IMAGE=rust:1-slim-bookworm
FROM ${RUST_BASE_IMAGE}
ARG PAPER_MUNCHER_VERSION=0.10.0
ARG PAPER_MUNCHER_SHA256=e331512adcef38320f0f93bc25a067b6658abd465b2ef4d8a091fcdec1b8b36b
ADD --checksum=sha256:${PAPER_MUNCHER_SHA256} \
    https://github.com/odoo/paper-muncher/releases/download/v${PAPER_MUNCHER_VERSION}/paper-muncher_v${PAPER_MUNCHER_VERSION}_bookworm_amd64.deb \
    /tmp/paper-muncher.deb
RUN apt-get update \
    && apt-get install -y --no-install-recommends /tmp/paper-muncher.deb \
    && rm -rf /var/lib/apt/lists/* /tmp/paper-muncher.deb
ENV PATH=${PATH}:/opt/paper-muncher/bin
