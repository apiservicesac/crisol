import { TestBed } from '@angular/core/testing';
import { Router } from '@angular/router';
import { ComponentTesting } from '../../../testing/componentTesting';
import { ContactsBackend } from '../../../testing/contactsBackend';
import { CollectionController } from '../../views/collection/collectionController';
import { CollectionStateStore } from '../../views/search/collectionStateStore';
import { ActionPage } from './actionPage';

describe('ActionPage', () => {
  let backend: ContactsBackend;

  beforeEach(() => {
    backend = new ContactsBackend();
    backend.server.install();
    ComponentTesting.configure();
  });

  afterEach(() => {
    vi.unstubAllGlobals();
  });

  async function open(): Promise<ComponentTesting<ActionPage>> {
    const testing = ComponentTesting.create(ActionPage, { trail: backend.trail() });
    await testing.settle();
    return testing;
  }

  function searches(): unknown[] {
    return backend.server.bodies('/models/res.partner/search_read');
  }

  it('lists the records of the action with the totals its arch asks for', async () => {
    const testing = await open();
    const rows = testing.queryAll('tr[crisol-list-row]');
    expect(rows.map((row) => row.textContent.replace(/\s+/g, ' ').trim())).toEqual([
      'Ana Torres ana@example.com 100.00',
      'Acme 250.50',
    ]);
    expect(testing.query('tfoot')?.textContent).toContain('350.50');
    expect(searches()).toEqual([
      {
        domain: [],
        fields: ['name', 'email', 'credit_limit'],
        limit: 80,
        offset: 0,
        count_limit: 10000,
        context: {},
      },
    ]);
  });

  it('asks the favorites together with the fields and views, not after them', async () => {
    backend.server.route('/models/res.partner/fields', () => new Promise(() => undefined));
    const testing = ComponentTesting.create(ActionPage, { trail: backend.trail() });
    for (let round = 0; round < 20; round++) {
      await new Promise((resolve) => setTimeout(resolve));
      testing.fixture.detectChanges();
    }
    expect(backend.server.bodies('/models/ir.filters/search_read')).toHaveLength(1);
    expect(searches()).toHaveLength(0);
  });

  it('applies the search defaults of its context and filters with the search view', async () => {
    backend.action.context = { search_default_companies: 1 };
    const testing = await open();
    expect(testing.queryAll('tr[crisol-list-row]')).toHaveLength(1);
    expect(searches().at(-1)).toMatchObject({ domain: [['is_company', '=', true]] });
    TestBed.inject(CollectionStateStore).for(backend.action.id).toggleFilter('companies');
    await testing.settle();
    expect(testing.queryAll('tr[crisol-list-row]')).toHaveLength(2);
  });

  it('groups the records and reads each group', async () => {
    const testing = await open();
    TestBed.inject(CollectionStateStore)
      .for(backend.action.id)
      .toggleGroupBy({ groupBy: 'is_company', label: 'Company' });
    await testing.settle();
    expect(backend.server.bodies('/models/res.partner/read_group')).toEqual([
      { domain: [], groupby: 'is_company', aggregates: ['credit_limit'], context: {} },
    ]);
    expect(testing.text()).toContain('Yes');
    expect(testing.text()).toContain('No');
  });

  it('pages through more records than a page holds', async () => {
    backend.server.route('/models/res.partner/search_read', () => ({
      records: backend.records,
      total: 200,
      total_limited: false,
    }));
    const testing = await open();
    expect(testing.text()).toContain('1-80 / 200');
    await testing.click(testing.button('pager.next'));
    expect(searches().at(-1)).toMatchObject({ offset: 80 });
  });

  it('opens a clicked record above the list', async () => {
    const navigate = vi.spyOn(TestBed.inject(Router), 'navigateByUrl').mockResolvedValue(true);
    const testing = await open();
    await testing.click(testing.queryAll('tr[crisol-list-row]')[1] ?? null);
    expect(navigate).toHaveBeenCalledWith('/crisol/contacts/6');
    expect(TestBed.inject(CollectionStateStore).for(backend.action.id).recordIds()).toEqual([5, 6]);
  });

  it('keeps the list until the kanban arch and its records have loaded', async () => {
    let answerView: () => void = () => undefined;
    backend.server.route(
      '/models/res.partner/views/kanban',
      () =>
        new Promise((resolve) => {
          answerView = () => {
            resolve({
              xml_id: null,
              arch: { tag: 'kanban', attrs: {}, children: [{ tag: 'field', attrs: { name: 'name' }, children: [] }] },
            });
          };
        }),
    );
    const testing = await open();
    const switching = testing.fixture.debugElement.injector.get(CollectionController).switchView('kanban');
    while (!backend.server.received.some((request) => request.path === '/models/res.partner/views/kanban')) {
      await new Promise((resolve) => setTimeout(resolve));
    }
    testing.fixture.detectChanges();
    expect(testing.queryAll('tr[crisol-list-row]')).toHaveLength(2);
    expect(testing.query('crisol-list-skeleton')).toBeNull();
    answerView();
    await switching;
    expect(searches().at(-1)).toMatchObject({ fields: ['name'] });
    await testing.settle();
    expect(testing.queryAll('tr[crisol-list-row]')).toHaveLength(0);
    expect(testing.query('crisol-kanban-skeleton')).toBeNull();
    expect(testing.queryAll('crisol-kanban-card')).toHaveLength(2);
  });

  it('opens a record from the keyboard', async () => {
    const navigate = vi.spyOn(TestBed.inject(Router), 'navigateByUrl').mockResolvedValue(true);
    const testing = await open();
    const row = testing.queryAll('tr[crisol-list-row]')[0];
    expect(row?.getAttribute('tabindex')).toBe('0');
    row?.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter' }));
    await testing.settle();
    expect(navigate).toHaveBeenCalledWith('/crisol/contacts/5');
  });
});
