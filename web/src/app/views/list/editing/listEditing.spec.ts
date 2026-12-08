import { ComponentTesting } from '../../../../testing/componentTesting';
import { ContactsBackend } from '../../../../testing/contactsBackend';
import { FakeAnswer } from '../../../../testing/fakeServer';
import { ListColumnBuilder } from '../listColumnBuilder';
import { ListEditing } from './listEditing';
import { ListView } from '../listView';

describe('ListEditing', () => {
  it('saves the edited row before editing another, and stays when saving fails', async () => {
    const editing = new ListEditing('bottom');
    let saves = true;
    await editing.edit(5);
    editing.register(() => Promise.resolve(saves));
    await editing.edit(6);
    expect(editing.row()).toBe(6);
    editing.register(() => Promise.resolve(saves));
    saves = false;
    await editing.edit('new');
    expect(editing.row()).toBe(6);
    editing.close();
    expect(editing.row()).toBeNull();
  });
});

describe('ListView editable rows', () => {
  let backend: ContactsBackend;

  beforeEach(() => {
    backend = new ContactsBackend();
    backend.listArch.attrs['editable'] = 'bottom';
    backend.server.install();
    ComponentTesting.configure();
  });

  afterEach(() => {
    vi.unstubAllGlobals();
  });

  async function render(editing: ListEditing): Promise<ComponentTesting<ListView>> {
    const testing = ComponentTesting.create(ListView, {
      model: ContactsBackend.model,
      domain: [],
      columns: ListColumnBuilder.buildListColumns(backend.listArch, backend.fields, ContactsBackend.model),
      optionalColumns: [],
      shownOptional: [],
      records: backend.records,
      order: '',
      editing,
      arch: backend.listArch,
      fields: backend.fields,
      addLineLabel: 'Add a line',
    });
    await testing.settle();
    return testing;
  }

  function cellInput(testing: ComponentTesting<ListView>, recordId: number | 'new', fieldName: string): HTMLElement {
    const found = testing.query(`#line-${recordId}-${fieldName}`);
    if (!found) {
      throw new Error(`no input for ${fieldName}`);
    }
    return found;
  }

  it('edits a clicked row in place and saves it with Enter', async () => {
    const editing = new ListEditing('bottom');
    const testing = await render(editing);
    await testing.click(testing.queryAll('tr[crisol-list-row]')[0] ?? null);
    expect(editing.row()).toBe(5);
    const email = cellInput(testing, 5, 'email');
    await testing.type(email, 'ana@crisol.dev');
    email.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true }));
    await testing.settle();
    expect(backend.server.bodies('/models/res.partner/write')).toEqual([
      { ids: [5], values: { email: 'ana@crisol.dev' } },
    ]);
    expect(editing.row()).toBeNull();
  });

  it('saves the edited row when another one is clicked, and keeps it when the save fails', async () => {
    const editing = new ListEditing('bottom');
    const testing = await render(editing);
    await testing.click(testing.queryAll('tr[crisol-list-row]')[0] ?? null);
    await testing.type(cellInput(testing, 5, 'email'), 'invalid');
    backend.writeError = FakeAnswer.error(422, 'validation', 'The email is not valid.');
    await testing.click(testing.queryAll('tr[crisol-list-row]')[0] ?? null);
    expect(editing.row()).toBe(5);
    await testing.click(testing.queryAll('tr[crisol-list-row]')[0] ?? null);
    expect(backend.server.bodies('/models/res.partner/write')).toHaveLength(2);
    expect(editing.row()).toBe(6);
  });

  it('adds a line with the list defaults', async () => {
    const editing = new ListEditing('bottom', () => ({ is_company: true }));
    const testing = await render(editing);
    await testing.click(testing.button('Add a line'));
    expect(editing.row()).toBe('new');
    await testing.type(cellInput(testing, 'new', 'name'), 'Globex');
    await testing.click(testing.button('list.saveLine'));
    expect(backend.server.bodies('/models/res.partner/create')).toEqual([
      { values: { is_company: true, name: 'Globex' } },
    ]);
  });
});
