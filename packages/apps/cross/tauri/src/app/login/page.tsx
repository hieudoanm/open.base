'use client';

import Link from 'next/link';
import { useRouter } from 'next/navigation';
import { useEffect, useState } from 'react';
import { getOpenBase, isAuthed, saveSession } from '@/lib/open-base';
import { errorMessage } from '@/lib/api';
import {
  passkeyRequestOptions,
  serializeAuthenticationCredential,
} from '@/lib/webauthn';

type Mode = 'login' | 'register' | 'forgot';

export default function LoginPage() {
  const router = useRouter();
  const [mode, setMode] = useState<Mode>('login');
  const [email, setEmail] = useState('');
  const [password, setPassword] = useState('');
  const [otp, setOtp] = useState('');
  const [otpStage, setOtpStage] = useState(false);
  const [mfaStage, setMfaStage] = useState(false);
  const [error, setError] = useState('');
  const [notice, setNotice] = useState('');
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    if (isAuthed()) router.replace('/dashboard');
  }, [router]);

  async function finish(session: { token: string; refresh_token?: string }) {
    saveSession(session.token, session.refresh_token);
    router.push('/dashboard');
  }

  async function submit(e: React.FormEvent) {
    e.preventDefault();
    setError('');
    setNotice('');
    setBusy(true);
    const bz = getOpenBase();
    try {
      if (otpStage) {
        const res = await bz.auth.authWithOtp(email, otp);
        await finish(res);
        return;
      }
      if (mfaStage) {
        const res = await bz.auth.mfaLogin({ email, password, code: otp });
        await finish(res);
        return;
      }
      if (mode === 'forgot') {
        const res = await bz.auth.forgotPassword(email);
        setNotice(
          res.dev_token
            ? `Development reset token: ${res.dev_token}`
            : 'If the account exists, a reset email is on its way.'
        );
        return;
      }
      if (mode === 'register') {
        await bz.auth.register({ email, password });
      }
      const res = await bz.auth.login({ email, password });
      if ('mfa_required' in res && res.mfa_required) {
        setMfaStage(true);
        setOtp('');
        return;
      }
      await finish(res as { token: string; refresh_token?: string });
    } catch (err) {
      setError(errorMessage(err));
    } finally {
      setBusy(false);
    }
  }

  async function requestOtp() {
    setError('');
    setNotice('');
    setBusy(true);
    try {
      const res = await getOpenBase().auth.requestOtp(email);
      setOtpStage(true);
      if (res.dev_otp) setOtp(res.dev_otp);
    } catch (err) {
      setError(errorMessage(err));
    } finally {
      setBusy(false);
    }
  }

  async function passkeyLogin() {
    setError('');
    setNotice('');
    setBusy(true);
    try {
      if (!window.PublicKeyCredential)
        throw new Error('This browser does not support passkeys');
      const bz = getOpenBase();
      const challenge = await bz.auth.passkeyLoginStart(email || undefined);
      const credential = (await navigator.credentials.get({
        publicKey: passkeyRequestOptions(challenge.public_key),
      })) as PublicKeyCredential | null;
      if (!credential) throw new Error('Passkey authentication was cancelled');
      const res = await bz.auth.passkeyLoginFinish({
        challengeId: challenge.challenge_id,
        credential: serializeAuthenticationCredential(credential),
      });
      await finish(res);
    } catch (err) {
      setError(errorMessage(err));
    } finally {
      setBusy(false);
    }
  }

  async function anonymous() {
    setError('');
    setBusy(true);
    try {
      const res = await getOpenBase().auth.signInAnonymously();
      await finish(res);
    } catch (err) {
      setError(errorMessage(err));
    } finally {
      setBusy(false);
    }
  }

  function oauth(provider: 'google' | 'github') {
    window.location.href = getOpenBase().auth.oauthUrl(provider);
  }

  const challenge = otpStage || mfaStage;
  const title = otpStage
    ? 'Enter OTP'
    : mfaStage
      ? 'Two-factor auth'
      : mode === 'login'
        ? 'Sign in'
        : mode === 'register'
          ? 'Create account'
          : 'Reset password';

  return (
    <main className="mx-auto flex min-h-screen max-w-sm flex-col justify-center px-6">
      <Link
        href="/"
        className="text-base-content/60 mb-6 text-sm hover:underline">
        ← back
      </Link>
      <div className="card border-base-300 bg-base-100 border">
        <div className="card-body">
          <h1 className="card-title text-2xl">{title}</h1>

          <form onSubmit={submit} className="flex flex-col gap-3">
            {!challenge && (
              <fieldset className="fieldset">
                <legend className="fieldset-legend">Email</legend>
                <input
                  type="email"
                  className="input border-base-300 w-full"
                  value={email}
                  onChange={(e) => setEmail(e.target.value)}
                  required
                />
              </fieldset>
            )}
            {!challenge && mode !== 'forgot' && (
              <fieldset className="fieldset">
                <legend className="fieldset-legend">Password</legend>
                <input
                  type="password"
                  className="input border-base-300 w-full"
                  value={password}
                  onChange={(e) => setPassword(e.target.value)}
                  minLength={6}
                  required
                />
              </fieldset>
            )}
            {challenge && (
              <fieldset className="fieldset">
                <legend className="fieldset-legend">
                  {mfaStage ? 'Authenticator code' : 'One-time code'}
                </legend>
                <input
                  className="input border-base-300 w-full font-mono"
                  value={otp}
                  onChange={(e) => setOtp(e.target.value)}
                  required
                  autoFocus
                />
              </fieldset>
            )}

            {error && <div className="alert alert-error text-sm">{error}</div>}
            {notice && (
              <div className="alert alert-info text-sm break-all">{notice}</div>
            )}

            <button className="btn btn-primary" disabled={busy}>
              {busy ? '…' : 'Continue'}
            </button>
          </form>

          {!challenge && (
            <>
              <div className="divider my-2 text-xs">or</div>
              <div className="grid grid-cols-2 gap-2">
                <button
                  className="btn btn-outline btn-sm"
                  onClick={() => oauth('google')}>
                  Google
                </button>
                <button
                  className="btn btn-outline btn-sm"
                  onClick={() => oauth('github')}>
                  GitHub
                </button>
              </div>
              <button
                className="btn btn-secondary btn-sm"
                disabled={busy}
                onClick={() => void passkeyLogin()}>
                Sign in with a passkey
              </button>
              <button
                className="btn btn-ghost btn-sm"
                disabled={busy}
                onClick={() => void anonymous()}>
                Continue anonymously
              </button>
              <div className="mt-2 flex flex-col gap-1 text-sm">
                {mode !== 'forgot' ? (
                  <>
                    <button
                      className="link link-primary text-left"
                      onClick={() =>
                        setMode(mode === 'login' ? 'register' : 'login')
                      }>
                      {mode === 'login'
                        ? 'Need an account? Register'
                        : 'Have an account? Sign in'}
                    </button>
                    {mode === 'login' && (
                      <>
                        <button
                          className="link link-primary text-left"
                          onClick={requestOtp}>
                          Sign in with email OTP instead
                        </button>
                        <button
                          className="link link-primary text-left"
                          onClick={() => setMode('forgot')}>
                          Forgot password?
                        </button>
                      </>
                    )}
                  </>
                ) : (
                  <button
                    className="link link-primary text-left"
                    onClick={() => setMode('login')}>
                    Back to sign in
                  </button>
                )}
              </div>
              <p className="text-base-content/50 text-xs">
                OAuth providers are enabled from the Settings page after
                configuring client credentials. Passkey sign-in uses the entered
                email when present, or discoverable credentials otherwise.
              </p>
            </>
          )}
        </div>
      </div>
    </main>
  );
}
