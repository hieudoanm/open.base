# Authentication

OpenBase provides a PocketBase/Supabase-style auth system backed by SQLite:
email/password, anonymous accounts, email OTP, OAuth2/generic OIDC, TOTP MFA,
passkeys/WebAuthn, persistent sessions and scoped machine API keys.

## Users and passwords

A user is a row in the managed users collection. Passwords are bcrypt-hashed and
are never returned by any endpoint. Custom profile fields live in the user's
free-form `data` object and are available to rules as `@request.auth.*`.

Registration (`POST /api/auth/register`) creates the user but does not log in.
Login (`POST /api/auth/login`) returns:

```json
{
  "user": {},
  "token": "access-jwt",
  "refresh_token": "...",
  "session_id": "..."
}
```

Use `Authorization: Bearer <token>` on protected requests. Access tokens are
HS256 JWTs signed with `JWT_SECRET`; set a strong secret in production.

## Persistent sessions and refresh rotation

Every login flow creates a server-side session. Refresh tokens rotate each time
`POST /api/auth/refresh` is used, so an old token cannot be replayed. Users can
inspect sessions with `GET /api/auth/sessions` and revoke one with
`DELETE /api/auth/sessions/{id}`; revoked sessions fail both realtime and API
validation once their session id is known.

This is the right model for interactive applications. Machine clients should
prefer scoped API keys rather than storing user passwords.

## Passkeys/WebAuthn

Passkeys are phishing-resistant public-key credentials. Registration requires an
authenticated user; login is public and can be email-targeted or username-
less/discoverable. Challenges are stored server-side for five minutes and are
single-use.

Configure production deployments with:

```text
webauthn_rp_id=example.com
webauthn_rp_origin=https://example.com
app_url=https://example.com
```

The SDK exposes the four ceremony endpoints as typed methods; browser callers
perform the small base64url↔`ArrayBuffer` conversion required by the WebAuthn
API.

## OAuth2 and generic OIDC

Built-in `google`, `github`, `gitlab` and `discord` providers are complemented
by generic OIDC for any provider name:

```text
oidc_acme_issuer=https://issuer.example
oidc_acme_client_id=...
oidc_acme_client_secret=...
```

OpenBase performs OIDC discovery, validates a signed callback state, exchanges
the authorization code and finds-or-creates a user by email. Explicit endpoint
settings are supported when discovery is unavailable.

## Other sign-in flows

- **Anonymous** — creates a passwordless guest account that can later be linked
  to email/password.
- **Email OTP** — six-digit single-use codes delivered by SMTP.
- **TOTP MFA** — authenticator-app enrollment and a second-step login challenge.
- **Verification/reset** — signed single-use email tokens with development
  tokens when SMTP is not configured.

## Scoped machine API keys

API keys are bearer credentials for automation. They execute as their owning
user, so RBAC and row-level rules still apply, but add scopes such as
`records:read` or `files:write`. Plaintext keys are shown once, only hashes are
stored, and keys support expiry/revocation/last-use auditing. API keys cannot
manage other API keys.

## Error cases

| Situation                        | Response       |
| -------------------------------- | -------------- |
| Missing/malformed/expired token  | `401`          |
| Wrong password/passkey assertion | `401`          |
| Missing permission or API scope  | `403`          |
| Duplicate email/credential       | `400`/`409`    |
| Expired challenge/token          | `400` or `401` |
