import { ComponentTesting } from '../../../testing/componentTesting';
import { ContactsBackend } from '../../../testing/contactsBackend';
import { ActionStackPage } from './actionStackPage';

describe('ActionStackPage', () => {
  let backend: ContactsBackend;

  beforeEach(() => {
    backend = new ContactsBackend();
    backend.server.install();
    ComponentTesting.configure();
  });

  afterEach(() => {
    vi.unstubAllGlobals();
  });

  /** Lets the answers given arrive and render; a held request keeps the fixture from ever being stable. */
  async function flush(testing: ComponentTesting<ActionStackPage>): Promise<void> {
    for (let round = 0; round < 50; round++) {
      await new Promise((resolve) => setTimeout(resolve));
      testing.fixture.detectChanges();
    }
  }

  function shown(testing: ComponentTesting<ActionStackPage>): string {
    return testing
      .queryAll('[data-screen="shown"]')
      .map((screen) => screen.textContent.replace(/\s+/g, ' '))
      .join('');
  }

  it('keeps the list until the record has loaded, then shows the record complete', async () => {
    const testing = ComponentTesting.create(ActionStackPage, { stack: 'contacts' });
    await flush(testing);
    expect(testing.queryAll('[data-screen="shown"] tr[crisol-list-row]')).toHaveLength(2);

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

    answerRead();
    await flush(testing);
    expect(testing.queryAll('tr[crisol-list-row]')).toHaveLength(0);
    expect(testing.query('[data-screen="loading"]')).toBeNull();
    expect(shown(testing)).toContain('Contacts');
    const name = testing.query('[data-screen="shown"] input#field-name');
    expect(name instanceof HTMLInputElement ? name.value : null).toBe('Ana Torres');
  });

  it('draws one skeleton until the first screen has loaded', async () => {
    let answerActions: () => void = () => undefined;
    backend.server.route(
      '/actions',
      () =>
        new Promise((resolve) => {
          answerActions = () => {
            resolve([backend.action]);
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
});
