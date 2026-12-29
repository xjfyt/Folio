# Security Policy

## Reporting a Vulnerability

Please do not report security vulnerabilities in public issues, pull requests, or discussions.

The maintainers of [xjfyt/Folio](https://github.com/xjfyt/Folio) handle reports about Folio independently.
Use **Report a vulnerability** on the [Folio Security page](https://github.com/xjfyt/Folio/security) when available.
If the button is missing, ask the repository owner for a private reporting channel.
Keep exploit details, credentials and personal files out of that initial message.

In your private report, include the following details.

- a description of the problem and its impact
- the affected version and platform
- steps to reproduce it, or a proof of concept
- relevant logs or screenshots with secrets and personal data removed

We will confirm receipt, keep you informed while we work on a fix, and credit you in the release
notes unless you prefer otherwise. Please give us a reasonable time to release a fix before
disclosing the problem publicly.

## Scope

We review vulnerabilities in Folio, including those in the following areas.

- release verification, package installation and update handling in builds with a configured feed
- file or folder parsing, previews and unintended code execution
- the integrated terminal and the pseudo-terminal helper process
- the release packages and their signatures

The following are out of scope.

- problems that require an attacker to already control the user's account or machine
- vulnerabilities in third-party tools that Folio runs on the user's behalf, such as Git or code
  formatters, unless Folio invokes them unsafely
- denial of service by opening a deliberately huge or malformed file, unless it leads to more than
  a crash

## Supported Versions

Security fixes go into the latest release. Install the newest version from [Folio releases](https://github.com/xjfyt/Folio/releases/latest) using the [upgrade guide](../docs/upgrade.md). Folio packages do not use Plinth’s update feeds.
