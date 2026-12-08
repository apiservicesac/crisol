import { TestBed } from '@angular/core/testing';
import { Router } from '@angular/router';
import { ComponentTesting } from '../../../testing/componentTesting';
import { ContactsBackend } from '../../../testing/contactsBackend';
import { FakeAnswer } from '../../../testing/fakeServer';
import { Confirmation } from '../../design/confirmDialog/confirmation';
import { FormView } from './formView';

describe('FormView', () => {
  let backend: ContactsBackend;
  let navigated: string[];
  let confirmations: string[];

  beforeEach(() => {
    backend = new ContactsBackend();
    backend.server.install();
    navigated = [];
    confirmations = [];
    const confirmation: Pick<Confirmation, 'ask'> = {
      ask: (data) => {
        confirmations.push(data.title);
        return Promise.resolve(true);
      },
    };
    ComponentTesting.configure([{ provide: Confirmation, useValue: confirmation }]);
    vi.spyOn(TestBed.inject(Router), 'navigateByUrl').mockImplementation((url) => {
      navigated.push(String(url));
      return Promise.resolve(true);
    });
  });

  afterEach(() => {
    vi.unstubAllGlobals();
  });

  async function open(resId: number | 'new'): Promise<ComponentTesting<FormView>> {
    const testing = ComponentTesting.create(FormView, { trail: backend.trail(resId) });
    await testing.settle();
    return testing;
  }

  function input(testing: ComponentTesting<FormView>, fieldName: string): HTMLInputElement {
    const found = testing.query(`#field-${fieldName}`);
    if (!(found instanceof HTMLInputElement)) {
      throw new Error(`no input for ${fieldName}`);
    }
    return found;
  }

  it('loads the record into its fields', async () => {
    const testing = await open(5);
    expect(input(testing, 'name').value).toBe('Ana Torres');
    expect(input(testing, 'email').value).toBe('ana@example.com');
    expect(backend.server.bodies('/models/res.partner/read')).toContainEqual({
      ids: [5],
      fields: ['name', 'active', 'email'],
    });
  });

  it('saves only what changed and shows the saved values', async () => {
    const testing = await open(5);
    await testing.type(input(testing, 'email'), 'ana@crisol.dev');
    await testing.click(testing.button('form.saveShortcut'));
    expect(backend.server.bodies('/models/res.partner/write')).toEqual([
      { ids: [5], values: { email: 'ana@crisol.dev' } },
    ]);
    // Saved: the status indicator keeps its place, hidden.
    expect(testing.button('form.saveShortcut')?.parentElement?.classList.contains('invisible')).toBe(true);
    expect(input(testing, 'email').value).toBe('ana@crisol.dev');
  });

  it('keeps a validation error on the form', async () => {
    const testing = await open(5);
    backend.writeError = FakeAnswer.error(422, 'validation', 'The email is not valid.');
    await testing.type(input(testing, 'email'), 'not an email');
    await testing.click(testing.button('form.saveShortcut'));
    expect(testing.query('[role=alert]')?.textContent).toContain('The email is not valid.');
    expect(testing.button('form.saveShortcut')?.parentElement?.classList.contains('invisible')).toBe(false);
  });

  it('asks for the required fields before saving', async () => {
    const testing = await open(5);
    await testing.type(input(testing, 'name'), '');
    await testing.click(testing.button('form.saveShortcut'));
    expect(backend.server.bodies('/models/res.partner/write')).toEqual([]);
    expect(testing.text()).toContain('form.missingRequired');
  });

  it('creates a new record with its defaults and opens it', async () => {
    backend.action.context = { default_is_company: true };
    const testing = await open('new');
    expect(backend.server.bodies('/models/res.partner/onchange')).toEqual([
      { values: { is_company: true }, field: null },
    ]);
    await testing.type(input(testing, 'name'), 'Globex');
    await testing.click(testing.button('form.saveShortcut'));
    expect(backend.server.bodies('/models/res.partner/create')).toEqual([
      { values: { is_company: true, name: 'Globex' } },
    ]);
    expect(navigated).toEqual(['/crisol/contacts/7']);
  });

  it('saves before running an object button and follows its action', async () => {
    backend.methodAnswers['action_verify'] = {
      type: 'ir.actions.act_window',
      res_model: 'res.partner',
      res_id: 6,
    };
    const testing = await open(5);
    await testing.type(input(testing, 'email'), 'ana@crisol.dev');
    await testing.click(testing.button('Verify'));
    const paths = backend.server.received.map((request) => request.path);
    expect(paths.indexOf('/models/res.partner/write')).toBeLessThan(
      paths.indexOf('/models/res.partner/call/action_verify'),
    );
    expect(navigated).toEqual(['/crisol/contacts/5/contacts/6']);
  });

  it('saves with Ctrl+S and asks before leaving unsaved changes', async () => {
    const testing = await open(5);
    await testing.type(input(testing, 'email'), 'one@crisol.dev');
    document.dispatchEvent(new KeyboardEvent('keydown', { key: 's', ctrlKey: true }));
    await testing.settle();
    expect(backend.server.bodies('/models/res.partner/write')).toHaveLength(1);
    expect(await testing.component.canLeave()).toBe(true);
    expect(confirmations).toEqual([]);
    await testing.type(input(testing, 'email'), 'two@crisol.dev');
    expect(await testing.component.canLeave()).toBe(true);
    expect(confirmations).toEqual([expect.stringContaining('form.unsavedTitle')]);
  });
});
