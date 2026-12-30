import type { Metadata } from 'next';
import './globals.css';

export const metadata: Metadata = {
  title: 'OpenBase Demo',
  description:
    'OpenBase Studio — auth, database, storage, realtime, functions and operations.',
};

export default function RootLayout({
  children,
}: {
  children: React.ReactNode;
}) {
  return (
    <html lang="en" data-theme="open-base">
      <body className="bg-base-200 text-base-content min-h-screen">
        {children}
      </body>
    </html>
  );
}
