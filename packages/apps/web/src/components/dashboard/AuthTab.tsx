'use client';

import type { AuthSession, PasskeyRecord, User } from '@open-base/sdk';
import { useCallback, useEffect, useState } from 'react';
import {
  apiDelete,
  apiGet,
  apiPatch,
  apiPost,
  encodeSegment,
  errorMessage,
  queryString,
} from '@/lib/api';
import type { Permission, UserRules, UsersPage } from '@/lib/admin-types';
import { getOpenBase } from '@/lib/open-base';
import { timeAgo, tryParseJson } from '@/lib/format';
import {
  passkeyCreationOptions,
  serializeRegistrationCredential,
} from '@/lib/webauthn';
import { CopyButton, Empty, ErrorAlert, Field, JsonPreview, Panel } from './ui';

const EMPTY_RULES: Required<UserRules> = {
  list_rule: '',
  view_rule: '',
  create_rule: '',
  update_rule: '',
  delete_rule: '',
};

export default function AuthTab() {
  const [users, setUsers] = useState<User[]>([]);
  const [total, setTotal] = useState(0);
  const [page, setPage] = useState(1);
  const [totalPages, setTotalPages] = useState(1);
  const [permissions, setPermissions] = useState<Permission[]>([]);
  const [rules, setRules] = useState<Required<UserRules>>(EMPTY_RULES);
  const [selected, setSelected] = useState<User | null>(null);
  const [filter, setFilter] = useState('');
  const [sort, setSort] = useState('-created_at');
  const [email, setEmail] = useState('');
  const [password, setPassword] = useState('');
  const [grantUser, setGrantUser] = useState('');
  const [collection, setCollection] = useState('*');
  const [role, setRole] = useState('viewer');
  const [token, setToken] = useState('');
  const [meJson, setMeJson] = useState('{}');
  const [me, setMe] = useState<User | null>(null);
  const [verifyToken, setVerifyToken] = useState('');
  const [mfaSetup, setMfaSetup] = useState<{
    secret?: string;
    otpauth_url?: string;
  } | null>(null);
  const [mfaCode, setMfaCode] = useState('');
  const [currentPassword, setCurrentPassword] = useState('');
  const [newPassword, setNewPassword] = useState('');
  const [securityNotice, setSecurityNotice] = useState('');
  const [passkeys, setPasskeys] = useState<PasskeyRecord[]>([]);
  const [passkeyName, setPasskeyName] = useState('');
  const [sessions, setSessions] = useState<AuthSession[]>([]);
  const [error, setError] = useState('');

  const load = useCallback(async () => {
    setError('');
    try {
      const q = queryString({ page, per_page: 50, filter, sort });
      const [usersPage, perms, userRules, me, passkeyResult, sessionResult] =
        await Promise.allSettled([
          apiGet<UsersPage>(`/api/auth/users${q}`),
          apiGet<Permission[]>('/api/permissions'),
          apiGet<UserRules>('/api/auth/users/rules'),
          getOpenBase().auth.me(),
          getOpenBase().auth.passkeys(),
          getOpenBase().auth.sessions(),
        ]);
      if (usersPage.status === 'fulfilled') {
        setUsers(usersPage.value.users);
        setTotal(usersPage.value.total);
        setTotalPages(Math.max(1, usersPage.value.total_pages));
      } else throw usersPage.reason;
      if (perms.status === 'fulfilled') setPermissions(perms.value);
      if (userRules.status === 'fulfilled')
        setRules({ ...EMPTY_RULES, ...userRules.value });
      if (me.status === 'fulfilled') {
        setMe(me.value);
        setMeJson(JSON.stringify(me.value.data ?? {}, null, 2));
      }
      if (passkeyResult.status === 'fulfilled')
        setPasskeys(passkeyResult.value);
      if (sessionResult.status === 'fulfilled')
        setSessions(sessionResult.value);
    } catch (e) {
      setError(errorMessage(e));
    }
  }, [page, filter, sort]);

  useEffect(() => {
    void load();
  }, [load]);

  async function createUser() {
    setError('');
    try {
      await getOpenBase().auth.register({ email, password });
      setEmail('');
      setPassword('');
      await load();
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function saveRules() {
    try {
      await apiPatch('/api/auth/users/rules', rules);
      await load();
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function grant() {
    try {
      await apiPost('/api/permissions', {
        user_id: grantUser,
        collection,
        role,
      });
      await load();
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function revoke(permission: Permission) {
    try {
      await apiDelete(`/api/permissions/${encodeSegment(permission.id)}`);
      await load();
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function impersonate(user: User) {
    try {
      const res = await apiPost<{ token: string }>(
        `/api/auth/users/${encodeSegment(user.id)}/impersonate`,
        {}
      );
      setToken(res.token);
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function saveProfileData() {
    const data = tryParseJson(meJson);
    if (!data) {
      setError('Profile data must be a JSON object');
      return;
    }
    try {
      await getOpenBase().auth.updateMe({ data });
      await load();
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function requestVerification() {
    setSecurityNotice('');
    try {
      const res = await getOpenBase().auth.requestVerification(me?.email || '');
      setSecurityNotice(
        res.dev_token
          ? `Development verification token: ${res.dev_token}`
          : res.message || 'Verification email sent'
      );
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function confirmVerification() {
    try {
      await getOpenBase().auth.confirmVerification(verifyToken);
      setVerifyToken('');
      setSecurityNotice('Email verified');
      await load();
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function enableMfa() {
    setSecurityNotice('');
    try {
      const setup = await apiPost<{ secret: string; otpauth_url: string }>(
        '/api/auth/mfa/enable',
        {}
      );
      setMfaSetup(setup);
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function confirmMfa() {
    try {
      await apiPost('/api/auth/mfa/confirm', { code: mfaCode });
      setMfaSetup(null);
      setMfaCode('');
      setSecurityNotice('MFA enabled');
      await load();
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function disableMfa() {
    try {
      await apiPost('/api/auth/mfa/disable', { code: mfaCode });
      setMfaCode('');
      setSecurityNotice('MFA disabled');
      await load();
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function registerPasskey() {
    setSecurityNotice('');
    try {
      if (!window.PublicKeyCredential)
        throw new Error('This browser does not support passkeys');
      const challenge = await getOpenBase().auth.passkeyRegisterStart();
      const credential = (await navigator.credentials.create({
        publicKey: passkeyCreationOptions(challenge.public_key),
      })) as PublicKeyCredential | null;
      if (!credential) throw new Error('Passkey registration was cancelled');
      await getOpenBase().auth.passkeyRegisterFinish({
        challengeId: challenge.challenge_id,
        credential: serializeRegistrationCredential(credential),
        name: passkeyName || 'Passkey',
      });
      setPasskeyName('');
      setSecurityNotice('Passkey registered');
      await load();
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function deletePasskey(id: string) {
    try {
      await getOpenBase().auth.deletePasskey(id);
      await load();
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function revokeSession(id: string) {
    try {
      await getOpenBase().auth.revokeSession(id);
      setSecurityNotice('Session revoked');
      await load();
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function changePassword() {
    try {
      await getOpenBase().auth.updateMe({
        password: newPassword,
        currentPassword,
      });
      setCurrentPassword('');
      setNewPassword('');
      setSecurityNotice('Password updated');
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  return (
    <div className="flex flex-col gap-6">
      <div className="grid gap-6 xl:grid-cols-[1fr_380px]">
        <Panel
          title={`Users (${total})`}
          actions={
            <div className="flex gap-2">
              <input
                className="input input-xs border-base-300 w-48 font-mono"
                placeholder="filter"
                value={filter}
                onChange={(e) => {
                  setFilter(e.target.value);
                  setPage(1);
                }}
              />
              <input
                className="input input-xs border-base-300 w-32 font-mono"
                placeholder="sort"
                value={sort}
                onChange={(e) => {
                  setSort(e.target.value);
                  setPage(1);
                }}
              />
            </div>
          }>
          <div className="overflow-x-auto">
            <table className="table">
              <thead>
                <tr>
                  <th>Email</th>
                  <th>ID</th>
                  <th>Flags</th>
                  <th>Created</th>
                  <th />
                </tr>
              </thead>
              <tbody>
                {users.map((user) => (
                  <tr
                    key={user.id}
                    className={selected?.id === user.id ? 'bg-base-200' : ''}>
                    <td className="font-medium">{user.email}</td>
                    <td className="font-mono text-xs">
                      {user.id.slice(0, 10)}…
                    </td>
                    <td className="space-x-1">
                      {user.verified && (
                        <span className="badge badge-xs badge-success">
                          verified
                        </span>
                      )}
                      {user.mfa_enabled && (
                        <span className="badge badge-xs badge-info">mfa</span>
                      )}
                    </td>
                    <td className="text-xs">{timeAgo(user.created_at)}</td>
                    <td className="flex gap-1">
                      <button
                        className="btn btn-ghost btn-xs"
                        onClick={() => setSelected(user)}>
                        inspect
                      </button>
                      <button
                        className="btn btn-ghost btn-xs"
                        onClick={() => void impersonate(user)}>
                        impersonate
                      </button>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
            {users.length === 0 && <Empty>No users visible.</Empty>}
          </div>
          <div className="flex items-center gap-2 text-xs">
            <button
              className="btn btn-ghost btn-xs"
              disabled={page <= 1}
              onClick={() => setPage((p) => Math.max(1, p - 1))}>
              ← prev
            </button>
            <span>
              page {page} / {totalPages}
            </span>
            <button
              className="btn btn-ghost btn-xs"
              disabled={page >= totalPages}
              onClick={() => setPage((p) => p + 1)}>
              next →
            </button>
          </div>
          {token && (
            <div className="alert alert-info flex items-center justify-between gap-2 py-2 text-xs">
              <code className="truncate">{token}</code>
              <CopyButton text={token} label="copy token" />
            </div>
          )}
        </Panel>

        <Panel title="Create user">
          <Field label="Email">
            <input
              className="input input-sm border-base-300"
              type="email"
              value={email}
              onChange={(e) => setEmail(e.target.value)}
            />
          </Field>
          <Field label="Password">
            <input
              className="input input-sm border-base-300"
              type="password"
              value={password}
              onChange={(e) => setPassword(e.target.value)}
            />
          </Field>
          <button
            className="btn btn-primary btn-sm"
            disabled={!email || password.length < 6}
            onClick={() => void createUser()}>
            Register
          </button>
          {selected && (
            <div className="mt-3 flex flex-col gap-2">
              <h3 className="font-semibold">Selected user</h3>
              <JsonPreview value={selected} />
            </div>
          )}
        </Panel>
      </div>

      <div className="grid gap-6 xl:grid-cols-4">
        <Panel
          title="Users collection rules"
          actions={
            <button
              className="btn btn-primary btn-xs"
              onClick={() => void saveRules()}>
              Save
            </button>
          }>
          {(Object.keys(EMPTY_RULES) as (keyof typeof EMPTY_RULES)[]).map(
            (key) => (
              <Field key={key} label={key.replace('_', ' ')}>
                <input
                  className="input input-sm border-base-300 font-mono"
                  value={rules[key]}
                  onChange={(e) =>
                    setRules({ ...rules, [key]: e.target.value })
                  }
                  placeholder="empty = admins/self only"
                />
              </Field>
            )
          )}
        </Panel>

        <Panel
          title="RBAC permissions"
          actions={
            <button
              className="btn btn-primary btn-xs"
              disabled={!grantUser}
              onClick={() => void grant()}>
              Grant
            </button>
          }>
          <div className="grid grid-cols-[1fr_90px_90px] gap-2">
            <select
              className="select select-sm border-base-300 font-mono"
              value={grantUser}
              onChange={(e) => setGrantUser(e.target.value)}>
              <option value="">User…</option>
              {users.map((u) => (
                <option key={u.id} value={u.id}>
                  {u.email}
                </option>
              ))}
            </select>
            <input
              className="input input-sm border-base-300 font-mono"
              value={collection}
              onChange={(e) => setCollection(e.target.value)}
            />
            <select
              className="select select-sm border-base-300"
              value={role}
              onChange={(e) => setRole(e.target.value)}>
              {['viewer', 'editor', 'admin'].map((r) => (
                <option key={r}>{r}</option>
              ))}
            </select>
          </div>
          <div className="mt-3 flex max-h-72 flex-col gap-2 overflow-y-auto">
            {permissions.map((perm) => {
              const user = users.find((u) => u.id === perm.user_id);
              return (
                <div
                  key={perm.id}
                  className="border-base-300 flex items-center gap-2 rounded border p-2 text-xs">
                  <span className="flex-1 truncate">
                    {user?.email || perm.user_id}
                  </span>
                  <code>{perm.collection}</code>
                  <span className="badge badge-xs badge-outline">
                    {perm.role}
                  </span>
                  <button
                    className="btn btn-ghost btn-xs text-error"
                    onClick={() => void revoke(perm)}>
                    revoke
                  </button>
                </div>
              );
            })}
          </div>
        </Panel>

        <Panel
          title="Current profile data"
          actions={
            <button
              className="btn btn-primary btn-xs"
              onClick={() => void saveProfileData()}>
              Save
            </button>
          }>
          <textarea
            className="textarea border-base-300 h-72 font-mono text-xs"
            value={meJson}
            onChange={(e) => setMeJson(e.target.value)}
          />
          <p className="text-base-content/60 text-xs">
            Custom schemaless user fields available to rules as{' '}
            <code>@request.auth.*</code>.
          </p>
        </Panel>

        <Panel title="Account security">
          <div className="flex items-center gap-2 text-sm">
            <span
              className={`badge badge-xs ${me?.verified ? 'badge-success' : 'badge-warning'}`}>
              {me?.verified ? 'verified' : 'unverified'}
            </span>
            <span
              className={`badge badge-xs ${me?.mfa_enabled ? 'badge-info' : 'badge-ghost'}`}>
              {me?.mfa_enabled ? 'MFA on' : 'MFA off'}
            </span>
          </div>
          {!me?.verified && (
            <div className="flex flex-col gap-2">
              <button
                className="btn btn-outline btn-xs"
                onClick={() => void requestVerification()}>
                Send verification email
              </button>
              <div className="flex gap-1">
                <input
                  className="input input-xs border-base-300 flex-1 font-mono"
                  placeholder="verify token"
                  value={verifyToken}
                  onChange={(e) => setVerifyToken(e.target.value)}
                />
                <button
                  className="btn btn-primary btn-xs"
                  disabled={!verifyToken}
                  onClick={() => void confirmVerification()}>
                  Confirm
                </button>
              </div>
            </div>
          )}
          <div className="border-base-300 border-t pt-3">
            {!me?.mfa_enabled ? (
              <button
                className="btn btn-outline btn-xs"
                onClick={() => void enableMfa()}>
                Start MFA enrollment
              </button>
            ) : (
              <div className="flex gap-1">
                <input
                  className="input input-xs border-base-300 flex-1 font-mono"
                  placeholder="current TOTP"
                  value={mfaCode}
                  onChange={(e) => setMfaCode(e.target.value)}
                />
                <button
                  className="btn btn-error btn-outline btn-xs"
                  disabled={!mfaCode}
                  onClick={() => void disableMfa()}>
                  Disable MFA
                </button>
              </div>
            )}
            {mfaSetup && (
              <div className="mt-2 flex flex-col gap-2">
                <code className="bg-base-200 rounded p-2 text-xs break-all">
                  {mfaSetup.secret}
                </code>
                <a
                  className="link link-primary text-xs break-all"
                  href={mfaSetup.otpauth_url}>
                  Open otpauth URI
                </a>
                <div className="flex gap-1">
                  <input
                    className="input input-xs border-base-300 flex-1 font-mono"
                    placeholder="authenticator code"
                    value={mfaCode}
                    onChange={(e) => setMfaCode(e.target.value)}
                  />
                  <button
                    className="btn btn-primary btn-xs"
                    disabled={!mfaCode}
                    onClick={() => void confirmMfa()}>
                    Confirm MFA
                  </button>
                </div>
              </div>
            )}
          </div>
          <div className="border-base-300 flex flex-col gap-2 border-t pt-3">
            <div className="flex items-center justify-between gap-2">
              <span className="text-xs font-semibold">Passkeys</span>
              <span className="badge badge-xs badge-outline">
                {passkeys.length}
              </span>
            </div>
            <div className="flex gap-1">
              <input
                className="input input-xs border-base-300 flex-1"
                placeholder="key name"
                value={passkeyName}
                onChange={(e) => setPasskeyName(e.target.value)}
              />
              <button
                className="btn btn-outline btn-xs"
                onClick={() => void registerPasskey()}>
                Add
              </button>
            </div>
            <div className="flex max-h-28 flex-col gap-1 overflow-y-auto">
              {passkeys.map((key) => (
                <div
                  key={key.id}
                  className="border-base-300 flex items-center gap-2 rounded border px-2 py-1 text-xs">
                  <span className="flex-1 truncate">{key.name}</span>
                  <span className="text-base-content/50">
                    {timeAgo(key.created_at)}
                  </span>
                  <button
                    className="btn btn-ghost btn-xs text-error"
                    onClick={() => void deletePasskey(key.id)}>
                    ×
                  </button>
                </div>
              ))}
            </div>
          </div>
          <div className="border-base-300 flex flex-col gap-2 border-t pt-3">
            <div className="flex items-center justify-between gap-2">
              <span className="text-xs font-semibold">Sessions</span>
              <span className="badge badge-xs badge-outline">
                {sessions.filter((s) => !s.revoked_at).length} active
              </span>
            </div>
            <div className="flex max-h-32 flex-col gap-1 overflow-y-auto">
              {sessions.map((session) => (
                <div
                  key={session.id}
                  className="border-base-300 flex items-center gap-2 rounded border px-2 py-1 text-xs">
                  <div className="min-w-0 flex-1">
                    <div className="truncate font-mono">
                      {session.user_agent || 'unknown device'}
                    </div>
                    <div className="text-base-content/50">
                      {session.ip || 'no ip'} · used{' '}
                      {session.last_used_at
                        ? timeAgo(session.last_used_at)
                        : 'never'}
                    </div>
                  </div>
                  {session.revoked_at ? (
                    <span className="badge badge-xs badge-ghost">revoked</span>
                  ) : (
                    <button
                      className="btn btn-ghost btn-xs text-error"
                      onClick={() => void revokeSession(session.id)}>
                      revoke
                    </button>
                  )}
                </div>
              ))}
              {sessions.length === 0 && (
                <span className="text-base-content/50 text-xs">
                  No persistent sessions.
                </span>
              )}
            </div>
          </div>
          <div className="border-base-300 flex flex-col gap-2 border-t pt-3">
            <input
              className="input input-xs border-base-300"
              type="password"
              placeholder="current password"
              value={currentPassword}
              onChange={(e) => setCurrentPassword(e.target.value)}
            />
            <input
              className="input input-xs border-base-300"
              type="password"
              placeholder="new password"
              value={newPassword}
              onChange={(e) => setNewPassword(e.target.value)}
            />
            <button
              className="btn btn-outline btn-xs"
              disabled={!newPassword || newPassword.length < 6}
              onClick={() => void changePassword()}>
              Change password
            </button>
          </div>
          {securityNotice && (
            <div className="alert alert-info py-2 text-xs break-all">
              {securityNotice}
            </div>
          )}
        </Panel>
      </div>
      <ErrorAlert error={error} />
    </div>
  );
}
