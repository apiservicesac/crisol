import { TestBed } from '@angular/core/testing';
import { QueryClient, provideTanStackQuery } from '@tanstack/angular-query';
import { QueryKeys } from '../api/queryKeys';
import { MetadataCache } from './metadataCache';
import { MetadataStore } from './metadataStore';

describe('MetadataCache', () => {
  class MemoryStore extends MetadataStore {
    readonly entries = new Map<string, unknown>();

    get(version: string, key: string): Promise<unknown> {
      return Promise.resolve(this.entries.get(`${version}|${key}`));
    }

    put(version: string, key: string, value: unknown): Promise<void> {
      this.entries.set(`${version}|${key}`, value);
      return Promise.resolve();
    }

    keepOnly(version: string): Promise<void> {
      for (const entry of [...this.entries.keys()].filter((entry) => !entry.startsWith(`${version}|`))) {
        this.entries.delete(entry);
      }
      return Promise.resolve();
    }
  }

  const key = ['fields', 'res.partner', 'en_US'] as const;
  let store: MemoryStore;
  let queryClient: QueryClient;

  function cache(version: string | null): MetadataCache {
    store = new MemoryStore();
    queryClient = new QueryClient();
    if (version !== null) {
      queryClient.setQueryData(QueryKeys.session(), { metadata_version: version });
    }
    TestBed.configureTestingModule({
      providers: [provideTanStackQuery(() => queryClient), { provide: MetadataStore, useValue: store }],
    });
    return TestBed.inject(MetadataCache);
  }

  async function settle(): Promise<void> {
    await new Promise((resolve) => setTimeout(resolve));
  }

  it('keeps what it fetched and answers it again without asking the server', async () => {
    const metadata = cache('v1');
    const fetch = vi.fn(() => Promise.resolve({ name: { type: 'char' } }));
    expect(await metadata.read(key, fetch)).toEqual({ name: { type: 'char' } });
    await settle();
    expect(await metadata.read(key, fetch)).toEqual({ name: { type: 'char' } });
    expect(fetch).toHaveBeenCalledTimes(1);
  });

  it('asks the server again for a query asked again, and keeps the new answer', async () => {
    const metadata = cache('v1');
    await metadata.read(key, () => Promise.resolve('old'));
    await settle();
    queryClient.setQueryData(key, 'old');
    expect(await metadata.read(key, () => Promise.resolve('new'))).toBe('new');
    await settle();
    expect(store.entries.get(`v1|${JSON.stringify(key)}`)).toBe('new');
  });

  it('drops what another version kept', async () => {
    const metadata = cache('v2');
    store.entries.set(`v1|${JSON.stringify(key)}`, 'stale');
    expect(await metadata.read(key, () => Promise.resolve('fresh'))).toBe('fresh');
    await settle();
    expect([...store.entries.keys()]).toEqual([`v2|${JSON.stringify(key)}`]);
  });

  it('keeps nothing before the session tells the version', async () => {
    const unversioned = cache(null);
    const fetch = vi.fn(() => Promise.resolve('asked'));
    await unversioned.read(key, fetch);
    await unversioned.read(key, fetch);
    expect(fetch).toHaveBeenCalledTimes(2);
    expect(store.entries.size).toBe(0);
  });
});
