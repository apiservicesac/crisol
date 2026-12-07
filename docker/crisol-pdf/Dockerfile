# The crisol-pdf service: Chromium without a window, which Crisol drives over
# the DevTools protocol (port 9222) to print reports (docs/13-reports.md).
# Headers and footers only use installed fonts, so the fonts of the document
# layouts are installed here; keep the service off the Internet.
FROM chromedp/headless-shell:159.0.8154.59
RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        fonts-lato fonts-roboto fonts-open-sans fonts-montserrat fonts-dejavu-core \
    && rm -rf /var/lib/apt/lists/*
