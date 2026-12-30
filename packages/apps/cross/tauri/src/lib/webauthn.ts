/** Browser WebAuthn <-> OpenBase JSON wire conversion helpers. */

type JsonRecord = Record<string, unknown>;

function base64UrlToBytes(value: string): Uint8Array {
  const base64 = value.replace(/-/g, '+').replace(/_/g, '/');
  const padded = base64.padEnd(Math.ceil(base64.length / 4) * 4, '=');
  const binary = atob(padded);
  const bytes = new Uint8Array(binary.length);
  for (let i = 0; i < binary.length; i += 1) bytes[i] = binary.charCodeAt(i);
  return bytes;
}

function bytesToBase64Url(value: ArrayBuffer | null): string | null {
  if (!value) return null;
  const bytes = new Uint8Array(value);
  let binary = '';
  for (const byte of bytes) binary += String.fromCharCode(byte);
  return btoa(binary)
    .replace(/\+/g, '-')
    .replace(/\//g, '_')
    .replace(/=+$/g, '');
}

function clone(value: unknown): JsonRecord {
  return JSON.parse(JSON.stringify(value)) as JsonRecord;
}

/** Converts server registration options into `CredentialCreationOptions`. */
export function passkeyCreationOptions(
  publicKey: Record<string, unknown>
): PublicKeyCredentialCreationOptions {
  const options = clone(
    publicKey
  ) as unknown as PublicKeyCredentialCreationOptions & {
    challenge: unknown;
    user: { id: unknown };
    excludeCredentials?: Array<{ id: unknown }>;
  };
  options.challenge = base64UrlToBytes(String(options.challenge))
    .buffer as BufferSource;
  options.user.id = base64UrlToBytes(String(options.user.id))
    .buffer as BufferSource;
  options.excludeCredentials = (options.excludeCredentials ?? []).map(
    (cred) => ({
      ...(cred as PublicKeyCredentialDescriptor),
      id: base64UrlToBytes(String(cred.id)).buffer as BufferSource,
    })
  );
  return options;
}

/** Converts server authentication options into `CredentialRequestOptions`. */
export function passkeyRequestOptions(
  publicKey: Record<string, unknown>
): PublicKeyCredentialRequestOptions {
  const options = clone(
    publicKey
  ) as unknown as PublicKeyCredentialRequestOptions & {
    challenge: unknown;
    allowCredentials?: Array<{ id: unknown }>;
  };
  options.challenge = base64UrlToBytes(String(options.challenge))
    .buffer as BufferSource;
  options.allowCredentials = (options.allowCredentials ?? []).map((cred) => ({
    ...(cred as PublicKeyCredentialDescriptor),
    id: base64UrlToBytes(String(cred.id)).buffer as BufferSource,
  }));
  return options;
}

function extensionOutputs(credential: PublicKeyCredential): JsonRecord {
  const getClientExtensionResults =
    credential.getClientExtensionResults?.bind(credential);
  return (getClientExtensionResults?.() ?? {}) as JsonRecord;
}

/** Serializes a registration credential for `/api/auth/passkeys/register/finish`. */
export function serializeRegistrationCredential(
  credential: PublicKeyCredential
): JsonRecord {
  const response = credential.response as AuthenticatorAttestationResponse;
  return {
    id: credential.id,
    rawId: bytesToBase64Url(credential.rawId as ArrayBuffer),
    type: credential.type,
    response: {
      attestationObject: bytesToBase64Url(response.attestationObject),
      clientDataJSON: bytesToBase64Url(response.clientDataJSON),
      transports: response.getTransports?.() ?? [],
    },
    extensions: extensionOutputs(credential),
  };
}

/** Serializes an assertion credential for `/api/auth/passkeys/login/finish`. */
export function serializeAuthenticationCredential(
  credential: PublicKeyCredential
): JsonRecord {
  const response = credential.response as AuthenticatorAssertionResponse;
  return {
    id: credential.id,
    rawId: bytesToBase64Url(credential.rawId as ArrayBuffer),
    type: credential.type,
    response: {
      authenticatorData: bytesToBase64Url(response.authenticatorData),
      clientDataJSON: bytesToBase64Url(response.clientDataJSON),
      signature: bytesToBase64Url(response.signature),
      userHandle: bytesToBase64Url(response.userHandle),
    },
    extensions: extensionOutputs(credential),
  };
}
