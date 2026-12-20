'use client';

import Link from 'next/link';
import { usePathname, useRouter } from 'next/navigation';
import { useEffect, useState } from 'react';
import { clearSession, getOpenBase, isAuthed } from '@/lib/open-base';
import { STUDIO_NAV, sectionHref, type SectionId } from '@/lib/studio-nav';

export default function StudioShell({
  children,
}: {
  children: React.ReactNode;
}) {
  const router = useRouter();
  const pathname = usePathname();
  const [ready, setReady] = useState(false);

  useEffect(() => {
    if (!isAuthed()) router.replace('/login');
    else setReady(true);
  }, [router]);

  if (!ready) return null;

  const activeId: SectionId =
    STUDIO_NAV.flatMap((group) => group.items).find(
      (item) => sectionHref(item.id) === pathname
    )?.id ?? 'overview';

  function signOut() {
    clearSession();
    router.push('/login');
  }

  return (
    <main className="mx-auto flex max-w-[1800px] gap-6 px-4 py-6 xl:px-6">
      <aside className="sticky top-6 hidden h-[calc(100vh-3rem)] w-64 shrink-0 flex-col lg:flex">
        <div className="mb-4">
          <h1 className="text-xl font-bold">OpenBase Studio</h1>
          <p className="text-base-content/60 truncate text-xs">
            {getOpenBase().http.baseUrl}
          </p>
        </div>
        <nav className="flex-1 overflow-y-auto pr-2">
          {STUDIO_NAV.map((group) => (
            <div key={group.group} className="mb-5">
              <div className="text-base-content/50 mb-1 px-3 text-xs font-semibold tracking-wide uppercase">
                {group.group}
              </div>
              {group.items.map((item) => (
                <Link
                  key={item.id}
                  href={sectionHref(item.id)}
                  className={`btn btn-ghost btn-sm mb-1 w-full justify-start ${activeId === item.id ? 'btn-active' : ''}`}>
                  {item.label}
                </Link>
              ))}
            </div>
          ))}
        </nav>
        <div className="border-base-300 flex gap-2 border-t pt-4">
          <Link href="/" className="btn btn-ghost btn-sm flex-1">
            Home
          </Link>
          <button className="btn btn-outline btn-sm flex-1" onClick={signOut}>
            Sign out
          </button>
        </div>
      </aside>

      <div className="min-w-0 flex-1">
        <div className="mb-4 flex items-center justify-between lg:hidden">
          <div>
            <h1 className="text-xl font-bold">OpenBase Studio</h1>
            <p className="text-base-content/60 text-xs">
              {getOpenBase().http.baseUrl}
            </p>
          </div>
          <button className="btn btn-outline btn-sm" onClick={signOut}>
            Sign out
          </button>
        </div>
        <select
          className="select select-bordered mb-4 w-full lg:hidden"
          value={activeId}
          onChange={(e) =>
            router.push(sectionHref(e.target.value as SectionId))
          }>
          {STUDIO_NAV.flatMap((group) => group.items).map((item) => (
            <option key={item.id} value={item.id}>
              {item.label}
            </option>
          ))}
        </select>
        {children}
      </div>
    </main>
  );
}
