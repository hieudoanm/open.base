# Security policy

## Supported versions

The `master` branch is supported. Security fixes are applied to the default branch; there are no long-term support release lines.

## Reporting a vulnerability

Do not disclose security vulnerabilities in public GitHub issues.

Please report privately through GitHub's private security advisory workflow for
this repository when available, or contact the maintainer through the channels
listed on <https://github.com/hieudoanm>.

Include reproduction steps, affected versions or commits, platform details, and
any relevant logs with secrets and personal data removed.

## Security posture

OpenBase is a backend-as-a-service server — a network-exposed data store:

- authentication and authorization are core security boundaries, not features;
- SQLite data files contain all tenant data — file permissions and backup
  handling matter;
- SQL construction must stay parameterised throughout;
- no telemetry; self-hosted operators own their data.

## Sensitive areas

Extra review is required for changes involving:

- the auth/token layer and permission evaluation;
- SQL or query construction;
- the wire protocol parser handling untrusted network input;
- file-system paths for database storage;
- the MCP server's exposed tool surface.
