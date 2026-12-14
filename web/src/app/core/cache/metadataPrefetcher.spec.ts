import { TestBed } from '@angular/core/testing';
import { ComponentTesting } from '../../../testing/componentTesting';
import { ContactsBackend } from '../../../testing/contactsBackend';
import { MetadataPrefetcher } from './metadataPrefetcher';

describe('MetadataPrefetcher', () => {
  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it('fetches, while idle, the fields, views and favorites each app opens with, once', async () => {
    const backend = new ContactsBackend();
    const leaf = { id: 2, name: 'Contacts', sequence: 1, action_id: backend.action.id, children: [] };
    backend.server.route('/navigation', () => ({
      actions: [backend.action],
      menus: [{ id: 1, name: 'Contacts', sequence: 1, action_id: null, children: [leaf] }],
    }));
    backend.server.install();
    const idle: (() => void)[] = [];
    vi.stubGlobal('requestIdleCallback', (callback: () => void) => idle.push(callback));
    ComponentTesting.configure();

    const prefetcher = TestBed.inject(MetadataPrefetcher);
    prefetcher.prefetchWhenIdle();
    prefetcher.prefetchWhenIdle();
    await new Promise((resolve) => setTimeout(resolve));
    const asked = () => backend.server.received.map((request) => request.path).sort();
    expect(asked()).toEqual(['/navigation']);

    idle.shift()?.();
    await new Promise((resolve) => setTimeout(resolve));
    expect(asked()).toEqual([
      '/models/ir.filters/search_read',
      '/models/res.partner/fields',
      '/models/res.partner/views/form',
      '/models/res.partner/views/list',
      '/models/res.partner/views/search',
      '/navigation',
    ]);
  });
});
