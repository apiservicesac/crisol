import { expect, type Page } from '@playwright/test';

/** The administrator of the throwaway database (`make e2e-server`) and what the suite sets up through the API. */
export class CrisolSession {
  static readonly login = 'admin';
  static readonly password = process.env['E2E_PASSWORD'] ?? 'crisol-e2e';

  /** The records this test created, deleted by `cleanUp`. */
  private readonly created: { model: string; id: number }[] = [];

  constructor(private readonly page: Page) {}

  /** Signs in through the login page and waits for the apps. */
  async signIn(): Promise<void> {
    await this.page.goto('/login');
    await this.page.locator('#login').fill(CrisolSession.login);
    await this.page.locator('#password').fill(CrisolSession.password);
    await this.page.locator('button[type=submit]').click();
    await expect(this.page).toHaveURL(/\/crisol$/);
  }

  /** A model method or endpoint called as the signed-in user, as the client does. */
  async post(path: string, body: unknown): Promise<unknown> {
    const response = await this.page.request.post(`/api/v1${path}`, { data: body });
    expect(response.ok(), await response.text()).toBe(true);
    const result: unknown = await response.json();
    return result;
  }

  /** Creates a record and answers its id. */
  async create(model: string, values: Record<string, unknown>): Promise<number> {
    const created = await this.post(`/models/${model}/create`, { values });
    const id: unknown = typeof created === 'object' && created !== null ? Reflect.get(created, 'id') : null;
    if (typeof id !== 'number') {
      throw new Error(`creating a ${model} answered no id`);
    }
    this.remember(model, id);
    return id;
  }

  /** Writes values on records. */
  async write(model: string, ids: number[], values: Record<string, unknown>): Promise<void> {
    await this.post(`/models/${model}/write`, { ids, values });
  }

  /** A record the test created through the screens, for `cleanUp`. */
  remember(model: string, id: number): void {
    this.created.push({ model, id });
  }

  /** The id of the record the page shows (`/crisol/contacts/42`). */
  shownRecordId(): number {
    const id = Number(new URL(this.page.url()).pathname.split('/').pop());
    if (!Number.isInteger(id)) {
      throw new Error(`${this.page.url()} shows no record`);
    }
    return id;
  }

  /**
   * Deletes what the test created, newest first, so the database of a server kept running between runs does not grow:
   * once the contacts outgrow the list's first page, the tests that look for theirs there fail.
   */
  async cleanUp(): Promise<void> {
    for (const record of this.created.splice(0).reverse()) {
      await this.post(`/models/${record.model}/unlink`, { ids: [record.id] });
    }
  }

  /** A contact with a unique name, for tests that change it. */
  async createContact(name: string, values: Record<string, unknown> = {}): Promise<number> {
    return this.create('res.partner', { name, ...values });
  }

  /** An HTML report of contacts in their Print menu: the company letterhead, a template every database has. */
  async createLetterheadReport(): Promise<void> {
    await this.create('ir.actions.report', {
      name: 'Letterhead',
      model: 'res.partner',
      report_name: 'web.external_layout',
      report_type: 'qweb-html',
      binding_model_id: await this.firstId('ir.model', [['model', '=', 'res.partner']]),
    });
  }

  /** A server action in the Actions menu of contacts that writes `city`. */
  async createCityAction(name: string, city: string): Promise<void> {
    const model = await this.firstId('ir.model', [['model', '=', 'res.partner']]);
    await this.create('ir.actions.server', {
      name,
      model_id: model,
      binding_model_id: model,
      state: 'object_write',
      update_field_id: await this.firstId('ir.model.fields', [
        ['model', '=', 'res.partner'],
        ['name', '=', 'city'],
      ]),
      value: city,
    });
  }

  /** The id of the first record matching a domain, or false. */
  async firstId(model: string, domain: unknown[]): Promise<number | false> {
    const found = await this.post(`/models/${model}/search_read`, { domain, fields: ['id'], limit: 1, offset: 0 });
    const records: unknown = typeof found === 'object' && found !== null ? Reflect.get(found, 'records') : [];
    const record: unknown = Array.isArray(records) ? records[0] : null;
    const id: unknown = typeof record === 'object' && record !== null ? Reflect.get(record, 'id') : false;
    return typeof id === 'number' ? id : false;
  }
}
