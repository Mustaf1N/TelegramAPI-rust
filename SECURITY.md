# Security policy

## Supported versions

Only the latest release line receives security fixes. There is a single maintainer and the project is pre-1.0; when a fix lands it goes to `main` and into the next tagged release.

| Version | Supported |
|---|---|
| 0.1.x | ✅ |
| < 0.1.0 | ❌ |

## Reporting a vulnerability

Please do **not** open a public issue for security problems. Instead, use GitHub's private vulnerability reporting on this repository (the *Security* tab → *Report a vulnerability*), or email the maintainer via the address on the GitHub profile.

A good report includes:

- the crate version and Rust version you ran,
- what you were trying to do (a small reproduction is gold),
- the impact as you understand it.

You can expect an acknowledgement within a few days and, if the issue is confirmed, a fix plus a release note. Credit is given in the changelog unless you prefer to stay anonymous.

## Things that are not vulnerabilities by themselves

- A bot token committed to a public repository: that is credential hygiene, not a crate bug — but it is also the most common way bots get taken over, so treat tokens like passwords and rotate them with BotFather if in doubt.
- A webhook endpoint reachable without TLS termination in front of it: by design, the built-in server speaks plain HTTP and expects a reverse proxy. See `docs/running.md`.
