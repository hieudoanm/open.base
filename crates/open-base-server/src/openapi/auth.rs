pub fn paths() -> serde_json::Map<String, serde_json::Value> {
    serde_json::json!({
        "/api/auth/register": {"post": {"summary": "Register a user", "tags": ["Auth"], "security": [], "responses": {"200": {"description": "User registered"}}}},
        "/api/auth/login": {"post": {"summary": "Email/password login", "description": "Returns user, access token, rotating refresh token and session id, or an MFA challenge.", "tags": ["Auth"], "security": [], "responses": {"200": {"description": "Login response or MFA challenge"}, "401": {"description": "Invalid credentials"}}}},
        "/api/auth/anonymous": {"post": {"summary": "Anonymous sign-in", "tags": ["Auth"], "security": [], "responses": {"200": {"description": "Session response"}}}},
        "/api/auth/me": {
            "get": {"summary": "Current user", "tags": ["Auth"], "responses": {"200": {"description": "User"}}},
            "patch": {"summary": "Update current user data/email/password", "tags": ["Auth"], "responses": {"200": {"description": "Updated user"}}}
        },
        "/api/auth/refresh": {"post": {"summary": "Rotate a persistent refresh token", "tags": ["Auth"], "security": [], "responses": {"200": {"description": "Fresh access token and rotated refresh token"}, "401": {"description": "Invalid/expired refresh token"}}}},
        "/api/auth/logout": {"post": {"summary": "Revoke a refresh session", "tags": ["Auth"], "responses": {"200": {"description": "Logged out"}}}},
        "/api/auth/sessions": {"get": {"summary": "List persistent sessions", "tags": ["Auth"], "responses": {"200": {"description": "Session list"}}}},
        "/api/auth/sessions/{id}": {"delete": {"summary": "Revoke a persistent session", "tags": ["Auth"], "parameters": [{"name": "id", "in": "path", "required": true, "schema": {"type": "string"}}], "responses": {"204": {"description": "Revoked"}}}},
        "/api/auth/passkeys/register/start": {"post": {"summary": "Start WebAuthn registration", "tags": ["Auth", "Passkeys"], "responses": {"200": {"description": "challenge_id and public_key creation options"}}}},
        "/api/auth/passkeys/register/finish": {"post": {"summary": "Finish WebAuthn registration", "tags": ["Auth", "Passkeys"], "responses": {"201": {"description": "Registered passkey metadata"}, "400": {"description": "Invalid/expired challenge or credential"}}}},
        "/api/auth/passkeys/login/start": {"post": {"summary": "Start passwordless WebAuthn login", "tags": ["Auth", "Passkeys"], "security": [], "responses": {"200": {"description": "challenge_id and public_key request options"}}}},
        "/api/auth/passkeys/login/finish": {"post": {"summary": "Finish passwordless WebAuthn login", "tags": ["Auth", "Passkeys"], "security": [], "responses": {"200": {"description": "Session response"}, "401": {"description": "Assertion rejected"}}}},
        "/api/auth/passkeys": {"get": {"summary": "List user passkeys", "tags": ["Auth", "Passkeys"], "responses": {"200": {"description": "Passkey metadata without private credential material"}}}},
        "/api/auth/passkeys/{id}": {"delete": {"summary": "Delete a passkey", "tags": ["Auth", "Passkeys"], "parameters": [{"name": "id", "in": "path", "required": true, "schema": {"type": "string"}}], "responses": {"204": {"description": "Deleted"}}}},
        "/api/auth/request-otp": {"post": {"summary": "Request email OTP", "tags": ["Auth"], "security": [], "responses": {"200": {"description": "OTP sent"}}}},
        "/api/auth/auth-with-otp": {"post": {"summary": "Login with email OTP", "tags": ["Auth"], "security": [], "responses": {"200": {"description": "Session response"}}}},
        "/api/auth/oauth/{provider}": {"get": {"summary": "Start OAuth2/generic OIDC sign-in", "tags": ["Auth", "OIDC"], "security": [], "parameters": [{"name": "provider", "in": "path", "required": true, "schema": {"type": "string"}}], "responses": {"307": {"description": "Provider redirect"}, "400": {"description": "Provider not configured"}}}},
        "/api/auth/oauth/{provider}/callback": {"get": {"summary": "OAuth2/OIDC callback", "tags": ["Auth", "OIDC"], "security": [], "responses": {"200": {"description": "Session response"}, "400": {"description": "Invalid state/code/provider response"}}}},
        "/api/auth/forgot-password": {"post": {"summary": "Request password reset", "tags": ["Auth"], "security": [], "responses": {"200": {"description": "Reset email sent"}}}},
        "/api/auth/reset-password": {"post": {"summary": "Complete password reset", "tags": ["Auth"], "security": [], "responses": {"200": {"description": "Password updated"}}}},
        "/api/auth/verify-email": {"post": {"summary": "Request email verification", "tags": ["Auth"], "responses": {"200": {"description": "Verification email sent"}}}},
        "/api/auth/verify-email/confirm": {"post": {"summary": "Confirm email verification", "tags": ["Auth"], "security": [], "responses": {"200": {"description": "Email verified"}}}},
        "/api/auth/mfa/enable": {"post": {"summary": "Start TOTP enrollment", "tags": ["Auth", "MFA"], "responses": {"200": {"description": "Secret and otpauth URL"}}}},
        "/api/auth/mfa/confirm": {"post": {"summary": "Confirm TOTP enrollment", "tags": ["Auth", "MFA"], "responses": {"200": {"description": "MFA enabled"}}}},
        "/api/auth/mfa/disable": {"post": {"summary": "Disable TOTP MFA", "tags": ["Auth", "MFA"], "responses": {"200": {"description": "MFA disabled"}}}},
        "/api/auth/mfa/login": {"post": {"summary": "Complete password+TOTP login", "tags": ["Auth", "MFA"], "security": [], "responses": {"200": {"description": "Session response"}}}},
        "/api/auth/users": {"get": {"summary": "List users", "tags": ["Auth", "Users"], "responses": {"200": {"description": "Paginated users"}}}},
        "/api/auth/users/rules": {
            "get": {"summary": "Get users collection rules", "tags": ["Auth", "Users"], "responses": {"200": {"description": "Rules"}}},
            "patch": {"summary": "Update users collection rules", "tags": ["Auth", "Users"], "responses": {"200": {"description": "Updated rules"}}}
        },
        "/api/auth/users/{id}": {"get": {"summary": "Get user", "tags": ["Auth", "Users"], "parameters": [{"name": "id", "in": "path", "required": true, "schema": {"type": "string"}}], "responses": {"200": {"description": "User"}}}},
        "/api/auth/users/{id}/impersonate": {"post": {"summary": "Impersonate user (admin)", "tags": ["Auth", "Users"], "parameters": [{"name": "id", "in": "path", "required": true, "schema": {"type": "string"}}], "responses": {"200": {"description": "Target user session"}}}},
        "/api/api-keys": {
            "get": {"summary": "List scoped API keys", "tags": ["API keys"], "responses": {"200": {"description": "Key metadata"}}},
            "post": {"summary": "Create scoped API key", "tags": ["API keys"], "responses": {"201": {"description": "Metadata plus plaintext shown once"}}}
        },
        "/api/api-keys/{id}": {"delete": {"summary": "Revoke scoped API key", "tags": ["API keys"], "parameters": [{"name": "id", "in": "path", "required": true, "schema": {"type": "string"}}], "responses": {"204": {"description": "Revoked"}}}}
    }).as_object().unwrap().clone()
}
