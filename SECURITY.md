# Security policy

## Reporting a vulnerability

Please report vulnerabilities privately, never in a public issue, pull request or discussion.

Use GitHub's private vulnerability reporting: on the repository's **Security** tab, choose **Report a vulnerability**. Only the maintainers see the report, and we can discuss it, prepare the fix and publish an advisory there.

Include what you can:

- the version or commit, and how Crisol was run (`crisol serve` options, reverse proxy, installed modules);
- the steps to reproduce it, a proof of concept if you have one, and what an attacker gains;
- whether it is already known to anyone else.

We answer within five working days, keep you informed while we work on it, and credit you in the advisory unless you ask us not to. Please give us a reasonable time to release a fix before you disclose the issue.

## Supported versions

Crisol has not had a stable release yet: fixes go to `main`. Once releases start, this page will list the ones that receive security fixes.

## Scope

In scope: the `crisol` binary and its modules in this repository, the web client in `web/`, and the way they use Paper Muncher, PostgreSQL and outgoing connections. Out of scope: vulnerabilities of a dependency with no path from Crisol (report them upstream), and deployments that run with `--insecure-cookie` or `--allow-private-egress` on a public network, or expose the development server, against the advice of the README.
