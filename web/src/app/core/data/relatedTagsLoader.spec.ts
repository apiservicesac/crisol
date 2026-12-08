import { TestBed } from '@angular/core/testing';
import { QueryClient } from '@tanstack/angular-query';
import { ComponentTesting } from '../../../testing/componentTesting';
import { FakeServer } from '../../../testing/fakeServer';
import { RecordMutations } from './recordMutations';
import { RelatedTagsLoader } from './relatedTagsLoader';

describe('RelatedTagsLoader', () => {
  let server: FakeServer;
  const tags = [
    { id: 1, name: 'VIP', color: 3 },
    { id: 2, name: 'Supplier', color: 5 },
  ];

  beforeEach(() => {
    server = new FakeServer({
      '/models/res.partner.category/fields': () => ({
        name: { type: 'char', string: 'Name' },
        color: { type: 'integer', string: 'Color' },
      }),
      '/models/res.partner.category/read': () => ({ records: tags }),
      '/models/res.partner.category/write': () => ({ ok: true }),
    }).install();
    ComponentTesting.configure();
  });

  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it('reads the tags of every row asked in the same turn at once', async () => {
    const loader = TestBed.inject(RelatedTagsLoader);
    const queryClient = TestBed.inject(QueryClient);
    const [first, second] = await Promise.all([
      queryClient.query(loader.tagsQuery('res.partner.category', [1], 'color')),
      queryClient.query(loader.tagsQuery('res.partner.category', [2], 'color')),
    ]);
    expect(first).toEqual([{ id: 1, name: 'VIP', color: 3 }]);
    expect(second).toEqual([{ id: 2, name: 'Supplier', color: 5 }]);
    expect(server.bodies('/models/res.partner.category/read')).toEqual([{ ids: [1, 2], fields: ['name', 'color'] }]);
  });

  it('reads them again once a tag is renamed', async () => {
    const loader = TestBed.inject(RelatedTagsLoader);
    const queryClient = TestBed.inject(QueryClient);
    const query = loader.tagsQuery('res.partner.category', [1], null);
    await queryClient.query(query);
    expect(queryClient.getQueryState(query.queryKey)?.isInvalidated).toBe(false);
    await TestBed.inject(RecordMutations).write('res.partner.category', [1], { name: 'Gold' });
    expect(queryClient.getQueryState(query.queryKey)?.isInvalidated).toBe(true);
  });
});
