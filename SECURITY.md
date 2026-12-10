# Security policy

## Supported versions

zganda has not reached 1.0. Security fixes go to the newest commit on `main` and to the newest
pre-release. Older builds are not patched.

## Reporting a vulnerability

Please report a vulnerability privately, through GitHub's private vulnerability reporting: open
the repository's **Security** tab and choose **Report a vulnerability**. Do not open a public
issue or pull request for it.

A useful report says:

- which version or commit you tested, and on which operating system;
- what an attacker needs (a message they send, a position on the network, a program on the same
  machine) and what they gain;
- the steps or a sample that shows it. A sample message is best sent as an attached `.eml` file,
  with any real addresses removed.

## What happens next

The report is read and answered as soon as the maintainer can. No number of days is promised. A
confirmed vulnerability is fixed, and a security advisory is published with the fix. Reporters are
credited in the advisory unless they ask not to be.

## Scope

In scope: the zganda program, its HTML helper, its command line, and this repository's
workflows. What zganda defends against, and what it does not, is set out in the
[threat model](docs/THREAT-MODEL.md).

Out of scope, with where to go instead:

- flaws in Qt, the KDE libraries or other upstream code, unless zganda uses them unsafely: report
  them to that project;
- your mail, calendar or contact server: report to whoever runs it;
- what the threat model lists under "Not defended", such as a program running as your own user.

## Good faith

Research on your own installation and your own accounts is welcome. Please do not test against
accounts or servers that are not yours.
