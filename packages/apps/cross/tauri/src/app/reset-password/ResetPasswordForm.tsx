'use client';

import Link from 'next/link';
import { useState } from 'react';
import { useSearchParams } from 'next/navigation';
import { getOpenBase } from '@/lib/open-base';
import { errorMessage } from '@/lib/api';

export default function ResetPasswordForm() {
  const token = useSearchParams().get('token') ?? '';
  const [password, setPassword] = useState('');
  const [confirm, setConfirm] = useState('');
  const [message, setMessage] = useState('');
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);

  async function submit(e: React.FormEvent) {
    e.preventDefault();
    setError('');
    setMessage('');
    if (password !== confirm) {
      setError('Passwords do not match');
      return;
    }
    setBusy(true);
    try {
      await getOpenBase().auth.resetPassword(token, password);
      setMessage(
        'Password updated. You can sign in with the new password now.'
      );
    } catch (err) {
      setError(errorMessage(err));
    } finally {
      setBusy(false);
    }
  }

  return (
    <main className="mx-auto flex min-h-screen max-w-sm flex-col justify-center px-6">
      <div className="card border-base-300 bg-base-100 border">
        <div className="card-body">
          <h1 className="card-title text-2xl">Choose a new password</h1>
          {!token && (
            <div className="alert alert-error text-sm">
              This reset link is missing its token.
            </div>
          )}
          <form className="flex flex-col gap-3" onSubmit={submit}>
            <input
              className="input border-base-300"
              type="password"
              placeholder="New password"
              minLength={6}
              value={password}
              onChange={(e) => setPassword(e.target.value)}
              required
            />
            <input
              className="input border-base-300"
              type="password"
              placeholder="Confirm password"
              minLength={6}
              value={confirm}
              onChange={(e) => setConfirm(e.target.value)}
              required
            />
            {error && <div className="alert alert-error text-sm">{error}</div>}
            {message && (
              <div className="alert alert-success text-sm">{message}</div>
            )}
            <button className="btn btn-primary" disabled={busy || !token}>
              {busy ? '…' : 'Reset password'}
            </button>
          </form>
          <Link href="/login" className="link link-primary text-sm">
            Back to sign in
          </Link>
        </div>
      </div>
    </main>
  );
}
