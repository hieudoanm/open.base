import { describe, expect, it } from 'vitest';
import {
  SECTION_IDS,
  STUDIO_NAV,
  isSectionId,
  sectionHref,
} from '../studio-nav';

describe('studio navigation', () => {
  it('uses real routes for every section exactly once', () => {
    expect(new Set(SECTION_IDS).size).toBe(SECTION_IDS.length);
    const navIds = STUDIO_NAV.flatMap((group) =>
      group.items.map((item) => item.id)
    );
    expect(new Set(navIds)).toEqual(new Set(SECTION_IDS));
  });

  it('maps overview to the dashboard root and other sections to child pages', () => {
    expect(sectionHref('overview')).toBe('/dashboard');
    expect(sectionHref('functions')).toBe('/dashboard/functions');
    expect(isSectionId('secrets')).toBe(true);
    expect(isSectionId('not-a-page')).toBe(false);
  });
});
