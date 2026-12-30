import StudioShell from '@/components/dashboard/StudioShell';

export default function DashboardLayout({
  children,
}: {
  children: React.ReactNode;
}) {
  return <StudioShell>{children}</StudioShell>;
}
