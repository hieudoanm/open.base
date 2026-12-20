# Auth API

Concepts: [Authentication](../concepts/authentication.md)

Base: `/api/auth`. Register, login, OAuth/OIDC, OTP and passkey-login start
endpoints are public; account-management endpoints require a bearer token.

## `POST /api/auth/register`

Create a user. Does **not** return a token — log in afterwards.

```json
{ "email": "user@example.com", "password": "secret" }
```

**Response `200`** — the created `UserResponse`.

## `POST /api/auth/login`

Email + password login.

**Response `200`**

```json
{
  "user": { "id": "...", "email": "user@example.com" },
  "token": "eyJhbGciOi...",
  "refresh_token": "...",
  "session_id": "..."
}
```

`token` is the short-lived access JWT. `refresh_token` is a persistent, rotating
server-side session credential. When MFA is enabled the response is instead
`{ "mfa_required": true, "user": ... }`; finish with MFA login below.

**Errors**: `400` missing fields, `401` bad credentials, `409` duplicate email
on register.

## `POST /api/auth/anonymous`

Passwordless guest sign-in. Response is a normal `LoginResponse`; the user can
later be linked to email/password through `PATCH /api/auth/me`.

## Account endpoints (token required)

- `GET /api/auth/me` — current user profile.
- `PATCH /api/auth/me` — update custom `data`, email and/or password.
  `current_password` is required when replacing an existing password.
- `POST /api/auth/logout` — revoke the supplied/current persistent refresh
  session and clear it server-side.

## Persistent sessions

Every login flow creates a server-side session and returns a refresh token.
Refresh tokens rotate on every use; replayed or revoked tokens are rejected.

- `POST /api/auth/refresh` — body `{ "refresh_token": "..." }`; returns a new
  access token plus a rotated refresh token. Calling without a body but with a
  valid bearer token uses the legacy compatibility path and creates/refreshes a
  session response.
- `GET /api/auth/sessions` — list the current user's sessions, including
  creation, expiry, last-use and revocation timestamps.
- `DELETE /api/auth/sessions/{id}` — revoke one session. Users may revoke their
  own sessions; global admins may revoke any session.

Access tokens still have a finite JWT lifetime, but revocation is enforced for
requests carrying a known server-side `session_id`.

## Passkeys / WebAuthn

Passkeys provide passwordless, phishing-resistant authentication. Configure the
relying party for production with `webauthn_rp_id` and `webauthn_rp_origin`;
otherwise `app_url` supplies a local-development default.

### Registration (token required)

1. `POST /api/auth/passkeys/register/start` with `{}` →
   `{ challenge_id, public_key }`.
2. In the browser, convert base64url binary fields in `public_key` to
   `ArrayBuffer`s and call `navigator.credentials.create({ publicKey })`.
3. Serialize the returned credential back to base64url JSON and send it to
   `POST /api/auth/passkeys/register/finish`:

```json
{
  "challenge_id": "...",
  "credential": {
    "id": "...",
    "rawId": "...",
    "type": "public-key",
    "response": {}
  },
  "name": "MacBook Touch ID"
}
```

Management endpoints:

- `GET /api/auth/passkeys` — list the caller's credentials. Private credential
  material is never serialized.
- `DELETE /api/auth/passkeys/{id}` — delete one credential.

### Passwordless login (public)

1. `POST /api/auth/passkeys/login/start` with `{ "email": "user@example.com" }`.
   Use an empty/missing email for discoverable-credential (username-less) login.
2. Call `navigator.credentials.get({ publicKey })` after converting binary
   fields.
3. `POST /api/auth/passkeys/login/finish` with
   `{ "challenge_id", "credential" }` → normal `LoginResponse` with refresh
   token and session id.

Challenges expire after five minutes and are consumed exactly once, including
failed verification attempts.

## Passwordless email OTP

- `POST /api/auth/request-otp` `{ "email" }` — email a six-digit code. The
  response includes `dev_otp` when SMTP is not configured.
- `POST /api/auth/auth-with-otp` `{ "email", "otp" }` — exchange the code for a
  normal `LoginResponse`. Codes expire and are single-use.

## OAuth2 and generic OIDC

Built-in providers: `google`, `github`, `gitlab`, `discord`. Configure them with
`oauth_{provider}_client_id` / `oauth_{provider}_client_secret` or the
corresponding environment variables.

Any additional lowercase provider name can use generic OIDC:

```text
oidc_acme_issuer=https://issuer.example
oidc_acme_client_id=...
oidc_acme_client_secret=...
```

OpenBase fetches `{issuer}/.well-known/openid-configuration`. Explicit
`oidc_{name}_authorize_url`, `_token_url`, `_userinfo_url` and `_scope` settings
are also supported; endpoint URLs must be HTTPS. `OIDC_{NAME}_*` environment
variables work as fallbacks.

Routes:

- `GET /api/auth/oauth/{provider}` — redirect to the provider authorize page.
- `GET /api/auth/oauth/{provider}/callback?code=&state=` — verify the signed
  state, exchange the code, read userinfo, find-or-create the user and return a
  normal `LoginResponse`.

`app_url` must be the public base URL so the callback is
`{app_url}/api/auth/oauth/{provider}/callback`.

## Email verification and password reset

- `POST /api/auth/verify-email` `{ "email" }` — send verification mail.
- `POST /api/auth/verify-email/confirm` `{ "token" }` — mark verified.
- `POST /api/auth/forgot-password` `{ "email" }` — send reset mail.
- `POST /api/auth/reset-password` `{ "token", "password" }` — complete reset.

Development tokens are returned in responses when SMTP is not configured.

## TOTP MFA

- `POST /api/auth/mfa/enable` (auth) → `{ secret, otpauth_url }`.
- `POST /api/auth/mfa/confirm` `{ code }` — enable MFA.
- `POST /api/auth/mfa/disable` `{ code }` — disable MFA.
- `POST /api/auth/mfa/login` `{ email, password, code }` — complete an MFA
  challenge and receive a normal session response.

## Managed users collection

- `GET /api/auth/users` — paginated users list; admins see all users, others are
  controlled by the users collection rules.
- `GET /api/auth/users/{id}` — fetch one user.
- `GET/PATCH /api/auth/users/rules` — administer the five rule expressions.
- `POST /api/auth/users/{id}/impersonate` — admin-only user-scoped login
  response for support/debugging.

## Machine API keys

Scoped API keys are managed separately under `/api/api-keys`; see
[API keys](api-keys.md). They are used as ordinary bearer tokens but cannot
manage other API keys.

## Token usage

```http
Authorization: Bearer <access-token-or-api-key>
```
