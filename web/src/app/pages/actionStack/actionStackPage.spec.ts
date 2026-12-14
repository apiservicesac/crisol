import { ComponentTesting } from '../../../testing/componentTesting';
import { ContactsBackend } from '../../../testing/contactsBackend';
import { ActionStackPage } from './actionStackPage';
import { ScreenSwitch } from './screenSwitch';

describe('ActionStackPage', () => {
  let backend: ContactsBackend;

  beforeEach(() => {
    backend = new ContactsBackend();
    backend.server.install();
    ComponentTesting.configure();
  });

  afterEach(() => {
    vi.useRealTimers();
    vi.unstubAllGlobals();
  });

  async function flush(testing: ComponentTesting<ActionStackPage>): Promise<void> {
    for (let round = 0; round < 50; round++) {
      await (vi.isFakeTimers() ? vi.advanceTimersByTimeAsync(0) : new Promise((resolve) => setTimeout(resolve)));
      testing.fixture.detectChanges();
    }
  }

  async function flushUntil(testing: ComponentTesting<ActionStackPage>, done: () => boolean): Promise<void> {
    for (let round = 0; round < 20 && !done(); round++) {
      await flush(testing);
    }
  }

  function listed(testing: ComponentTesting<ActionStackPage>): number {
    return testing.queryAll('[data-screen="shown"] tr[crisol-list-row]').length;
  }

  function shown(testing: ComponentTesting<ActionStackPage>): string {
    return testing
      .queryAll('[data-screen="shown"]')
      .map((screen) => screen.textContent.replace(/\s+/g, ' '))
      .join('');
  }

  it('keeps the list until the record has loaded, then shows the record complete', async () => {
    const testing = ComponentTesting.create(ActionStackPage, { stack: 'contacts' });
    await flushUntil(testing, () => listed(testing) > 0);
    expect(testing.queryAll('[data-screen="shown"] tr[crisol-list-row]')).toHaveLength(2);
    vi.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout'] });

    let answerRead: () => void = () => undefined;
    backend.server.route(
      '/models/res.partner/read',
      () =>
        new Promise((resolve) => {
          answerRead = () => {
            resolve({ records: backend.records.filter((record) => record.id === 5) });
          };
        }),
    );
    testing.fixture.componentRef.setInput('stack', 'contacts/5');
    await flush(testing);
    expect(backend.server.bodies('/models/res.partner/read')).toHaveLength(1);
    expect(testing.queryAll('[data-screen="shown"] tr[crisol-list-row]')).toHaveLength(2);
    expect(testing.query('[data-screen="loading"] crisol-form-view')).not.toBeNull();
    expect(shown(testing)).not.toContain('#5');

    vi.useRealTimers();
    answerRead();
    await flushUntil(testing, () => testing.queryAll('tr[crisol-list-row]').length === 0);
    expect(testing.queryAll('tr[crisol-list-row]')).toHaveLength(0);
    expect(testing.query('[data-screen="loading"]')).toBeNull();
    expect(shown(testing)).toContain('Contacts');
    const name = testing.query('[data-screen="shown"] input#field-name');
    expect(name instanceof HTMLInputElement ? name.value : null).toBe('Ana Torres');
  });

  it('draws one skeleton until the first screen has loaded', async () => {
    let answerActions: () => void = () => undefined;
    backend.server.route(
      '/navigation',
      () =>
        new Promise((resolve) => {
          answerActions = () => {
            resolve({ actions: [backend.action], menus: [] });
          };
        }),
    );
    const testing = ComponentTesting.create(ActionStackPage, { stack: 'contacts' });
    await flush(testing);
    expect(testing.query('crisol-list-skeleton')).not.toBeNull();
    answerActions();
    await flush(testing);
    expect(testing.query('crisol-list-skeleton')).toBeNull();
    expect(testing.queryAll('[data-screen="shown"] tr[crisol-list-row]')).toHaveLength(2);
  });

  it('shows a screen opened from the home at once, with its skeleton', async () => {
    const testing = ComponentTesting.create(ActionStackPage, { stack: '' });
    await flush(testing);
    expect(testing.query('[data-screen="shown"] crisol-home-page')).not.toBeNull();

    backend.server.route(`/models/${ContactsBackend.model}/search_read`, () => new Promise(() => undefined));
    testing.fixture.componentRef.setInput('stack', 'contacts');
    await flush(testing);
    expect(testing.query('crisol-home-page')).toBeNull();
    expect(
      testing.query('[data-screen="shown"][aria-busy="true"] crisol-action-page crisol-list-skeleton'),
    ).not.toBeNull();
  });

  it('shows the next screen of the same app with its skeleton once it is late', async () => {
    const testing = ComponentTesting.create(ActionStackPage, { stack: 'contacts' });
    await flushUntil(testing, () => listed(testing) > 0);
    vi.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout'] });
    backend.server.route(`/models/${ContactsBackend.model}/read`, () => new Promise(() => undefined));
    testing.fixture.componentRef.setInput('stack', 'contacts/5');
    await flush(testing);
    expect(testing.queryAll('[data-screen="shown"] tr[crisol-list-row]')).toHaveLength(2);

    await vi.advanceTimersByTimeAsync(ScreenSwitch.patienceMilliseconds);
    await flush(testing);
    expect(testing.query('tr[crisol-list-row]')).toBeNull();
    expect(
      testing.query('[data-screen="shown"][aria-busy="true"] crisol-form-view crisol-form-skeleton'),
    ).not.toBeNull();
  });
});
