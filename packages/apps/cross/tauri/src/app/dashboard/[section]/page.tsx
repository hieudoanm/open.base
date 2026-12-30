import { notFound } from 'next/navigation';
import { SECTION_IDS, isSectionId } from '@/lib/studio-nav';
import SectionContent from './SectionContent';

export function generateStaticParams() {
  return SECTION_IDS.filter((id) => id !== 'overview').map((section) => ({
    section,
  }));
}

export default async function StudioSectionPage({
  params,
}: {
  params: Promise<{ section: string }>;
}) {
  const { section } = await params;
  if (!isSectionId(section) || section === 'overview') notFound();
  return <SectionContent section={section} />;
}
