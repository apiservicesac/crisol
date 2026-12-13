import { CollectionPager } from './collectionPager';

describe('CollectionPager', () => {
  it('labels a page of records, an empty list, a limited count and groups', () => {
    expect(CollectionPager.label(null, 200, 80, false)).toBe('81-160 / 200');
    expect(CollectionPager.label(null, 0, 0, false)).toBe('0-0 / 0');
    expect(CollectionPager.label(null, 10000, 0, true)).toBe('1-80 / 10000+');
    expect(CollectionPager.label({ groups: [], totals: { count: 0, aggregates: {} } }, 0, 0, false)).toBe('1-0 / 0');
  });
});
