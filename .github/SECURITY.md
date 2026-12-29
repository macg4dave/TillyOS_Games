# Security policy

## Supported versions

Security fixes are made on `main` and published in the next release.

| Version | Supported |
| --- | --- |
| Latest release | Yes |
| `main` branch | Yes |
| Older releases | No: update to the latest release |

## Reporting a vulnerability

**Do not report security problems in public issues, discussions or pull
requests.**

Report them privately through GitHub:
[**Report a vulnerability**](https://github.com/macg4dave/TillyOS_Games/security/advisories/new)
(Security tab, then *Report a vulnerability*). Only the maintainers can see
the report.

Please include:

- the release or commit, and the affected file or package;
- what an attacker could do, and what they need first;
- steps to reproduce, or a proof of concept;
- any fix you suggest.

This is a volunteer project. The maintainers aim to acknowledge a report within
7 days and agree a disclosure date once the problem is understood.

## Scope

In scope:

- the `tillyos-games` binary, save-file handling and Debian packaging;
- the GitHub Actions workflows and the packages they publish.

Report upstream crate vulnerabilities to the relevant crate maintainers (or
privately here if you are unsure).
