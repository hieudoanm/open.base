'use client';

import Link from 'next/link';
import { useEffect, useRef, useState } from 'react';
import { useSearchParams } from 'next/navigation';
import { getOpenBase } from '@/lib/open-base';
import { errorMessage } from '@/lib/api';

export default function VerifyEmail() {
  const token = useSearchParams().get('token') ?? '';
  const [status, setStatus] = useState('Verifying your email…');
  const [ok, setOk] = useState<boolean | null>(null);
  const started = useRef(false);

  useEffect(() => {
    if (started.current) return;
    started.current = true;
    if (!token) {
      setStatus('This verification link is missing its token.');
      setOk(false);
      return;
    }
    getOpenBase()
      .auth.confirmVerification(token)
      .then(() => {
        setStatus('Email verified successfully.');
        setOk(true);
      })
      .catch((err) => {
        setStatus(errorMessage(err));
        setOk(false);
      });
  }, [token]);

  return (
    <main className="mx-auto flex min-h-screen max-w-sm flex-col justify-center px-6">
      <div className="card border-base-300 bg-base-100 border">
        <div className="card-body items-start">
          <h1 className="card-title text-2xl">Email verification</h1>
          <div
            className={`alert ${ok === false ? 'alert-error' : ok ? 'alert-success' : 'alert-info'} text-sm`}>
            {status}
          </div>
          <Link href="/login" className="btn btn-primary btn-sm">
            Continue to sign in
          </Link>
        </div>
      </div>
    </main>
  );
}
