# Security policy

## Supported versions

Only the latest release line receives security fixes.

| Version | Supported |
|---|---|
| 0.1.x | yes |
| < 0.1.0 | no |

## Reporting a vulnerability

Do not open a public issue for security problems. Use GitHub's private vulnerability reporting on this repository, or contact the maintainer through the email address on the GitHub profile.

Please include:

- crate version and Rust version;
- what you were trying to do and a small reproduction if possible;
- the impact as you understand it.

You should get a reply within a few days. If the issue is confirmed, a fix and release note will follow. Credit is given in the changelog unless you prefer to remain anonymous.

## Not vulnerabilities by themselves

- A bot token committed to a public repository. That is a credential leak, not a crate bug. Revoke and rotate the token with BotFather.
- A webhook endpoint without TLS termination in front of it. The built-in server uses plain HTTP and expects a reverse proxy. See `docs/running.md`.
