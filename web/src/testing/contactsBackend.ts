import type { FieldDescriptions } from '../app/core/api/types/fieldDescription';
import type { WindowAction } from '../app/core/api/types/menuItem';
import type { ServerRecord } from '../app/core/api/types/serverRecord';
import type { ArchElement } from '../app/core/api/types/archElement';
import type { ResolvedStackEntry } from '../app/core/router/resolvedStackEntry';
import { FakeAnswer, FakeServer } from './fakeServer';

/**
 * A small Contacts app behind the fake server: its action, fields, views and records, answering reads, searches,
 * groups, writes, creates, onchanges and method calls as the real server does.
 */
export class ContactsBackend {
  static readonly model = 'res.partner';

  readonly action: WindowAction = {
    id: 1,
    xml_id: 'base.action_partners',
    path: 'contacts',
    name: 'Contacts',
    model: ContactsBackend.model,
    view_modes: ['list', 'kanban', 'form'],
    domain: [],
    context: {},
    target: 'current',
    binding_model: false,
    help: false,
  };

  readonly fields: FieldDescriptions = {
    name: { type: 'char', string: 'Name', required: true },
    email: { type: 'char', string: 'Email' },
    is_company: { type: 'boolean', string: 'Is a Company' },
    credit_limit: { type: 'float', string: 'Credit Limit' },
    active: { type: 'boolean', string: 'Active' },
  };

  readonly formArch: ArchElement = ContactsBackend.element('form', {}, [
    ContactsBackend.element('header', {}, [
      ContactsBackend.element('button', { name: 'action_verify', type: 'object', string: 'Verify' }),
    ]),
    ContactsBackend.element('sheet', {}, [
      ContactsBackend.element('group', {}, [
        ContactsBackend.element('field', { name: 'name' }),
        ContactsBackend.element('field', { name: 'email' }),
      ]),
    ]),
  ]);

  readonly listArch: ArchElement = ContactsBackend.element('list', {}, [
    ContactsBackend.element('field', { name: 'name' }),
    ContactsBackend.element('field', { name: 'email' }),
    ContactsBackend.element('field', { name: 'credit_limit', sum: 'Total' }),
  ]);

  readonly searchArch: ArchElement = ContactsBackend.element('search', {}, [
    ContactsBackend.element('field', { name: 'name' }),
    ContactsBackend.element('filter', {
      name: 'companies',
      string: 'Companies',
      domain: '[["is_company", "=", true]]',
    }),
    ContactsBackend.element('filter', { name: 'by_company', string: 'Company', group_by: 'is_company' }),
  ]);

  readonly records: ServerRecord[] = [
    { id: 5, name: 'Ana Torres', email: 'ana@example.com', is_company: false, credit_limit: 100, active: true },
    { id: 6, name: 'Acme', email: false, is_company: true, credit_limit: 250.5, active: true },
  ];

  /** What a method of the model answers, by method name. */
  readonly methodAnswers: Record<string, unknown> = {};
  /** The answer of the next write instead of saving, as a validation error. */
  writeError: FakeAnswer | null = null;

  readonly server = new FakeServer({
    '/navigation': () => ({ actions: [this.action], menus: [] }),
    [`/models/${ContactsBackend.model}/fields`]: () => this.fields,
    [`/models/${ContactsBackend.model}/views/form`]: () => ({ xml_id: null, arch: this.formArch }),
    [`/models/${ContactsBackend.model}/views/list`]: () => ({ xml_id: null, arch: this.listArch }),
    [`/models/${ContactsBackend.model}/views/search`]: () => ({ xml_id: null, arch: this.searchArch }),
    [`/models/${ContactsBackend.model}/read`]: (body) => ({ records: this.read(body) }),
    [`/models/${ContactsBackend.model}/search_read`]: (body) => this.searchRead(body),
    [`/models/${ContactsBackend.model}/read_group`]: () => this.readGroup(),
    [`/models/${ContactsBackend.model}/write`]: (body) => this.write(body),
    [`/models/${ContactsBackend.model}/create`]: (body) => this.create(body),
    [`/models/${ContactsBackend.model}/onchange`]: () => ({ values: { credit_limit: 0 } }),
    '/models/ir.filters/search_read': () => ({ records: [], total: 0, total_limited: false }),
    '/reports': () => [],
  });

  constructor() {
    this.server.route(`/models/${ContactsBackend.model}/call/action_verify`, () => ({
      result: this.methodAnswers['action_verify'] ?? null,
    }));
  }

  /** The breadcrumb stack of the list, or of a record of it (`new` for a new one). */
  trail(resId: number | 'new' | null = null): ResolvedStackEntry[] {
    const list: ResolvedStackEntry = { path: 'contacts', activeId: null, resId: null, action: this.action };
    return resId === null ? [list] : [list, { ...list, resId }];
  }

  private read(body: unknown): ServerRecord[] {
    const ids = ContactsBackend.numbers(body, 'ids');
    return this.records.filter((record) => ids.includes(record.id));
  }

  private searchRead(body: unknown): unknown {
    const domain = typeof body === 'object' && body !== null && 'domain' in body ? JSON.stringify(body.domain) : '';
    const records = domain.includes('is_company')
      ? this.records.filter((record) => record['is_company'] === true)
      : this.records;
    return { records, total: records.length, total_limited: false };
  }

  private readGroup(): unknown {
    return {
      groups: [
        { value: false, label: 'No', count: 1, domain: [['is_company', '=', false]], aggregates: {} },
        { value: true, label: 'Yes', count: 1, domain: [['is_company', '=', true]], aggregates: {} },
      ],
      totals: { count: 2, aggregates: {} },
    };
  }

  private write(body: unknown): unknown {
    const error = this.writeError;
    if (error) {
      this.writeError = null;
      return error;
    }
    const ids = ContactsBackend.numbers(body, 'ids');
    const values = typeof body === 'object' && body !== null && 'values' in body ? body.values : {};
    for (const record of this.records.filter((candidate) => ids.includes(candidate.id))) {
      Object.assign(record, values);
    }
    return { ok: true };
  }

  private create(body: unknown): unknown {
    const values = typeof body === 'object' && body !== null && 'values' in body ? body.values : {};
    const id = Math.max(...this.records.map((record) => record.id)) + 1;
    this.records.push(Object.assign({ id }, values));
    return { id };
  }

  private static numbers(body: unknown, key: string): number[] {
    const value: unknown = typeof body === 'object' && body !== null ? Reflect.get(body, key) : [];
    return Array.isArray(value) ? value.filter((item): item is number => typeof item === 'number') : [];
  }

  private static element(tag: string, attrs: Record<string, string>, children: ArchElement[] = []): ArchElement {
    return { tag, attrs, children };
  }
}
