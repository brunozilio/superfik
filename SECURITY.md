# Security policy

## Reporting a vulnerability

Please **do not open a public issue** for a security problem. Report it
privately through GitHub:
[**Report a vulnerability**](https://github.com/brunozilio/superfik/security/advisories/new)
(the repository's *Security* tab → *Advisories* → *Report a vulnerability*).

Include what you found, how to reproduce it, the version (or commit) and the
platform, and what an attacker could do with it. You will get an answer
within a few days; once a fix ships, the advisory is published with credit to
you, unless you prefer otherwise.

## Supported versions

Security fixes go into the latest release. The desktop app and
`superfik-server` update to it (the app by itself; a server by running the
installer again), so please reproduce on the latest release before
reporting.

## Scope

In scope: the desktop app, `superfik-server` and its installer, the release
and update pipeline (signatures, manifests), and anything in this repository.

Especially interesting:

- a member of a server reaching another member's runs, sessions, secrets or
  the server's own data;
- an agent escaping its permission mode or its isolated runner user;
- a web page, webhook or channel message making the server or the app act;
- an update or server archive accepted without a valid signature.

Out of scope: vulnerabilities in model providers or other third-party
services, and attacks that need an already compromised machine or a
malicious server operator.
