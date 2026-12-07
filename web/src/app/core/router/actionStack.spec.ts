import { ActionStack } from './actionStack';
import { CrisolUrl } from './crisolUrl';

const crisolUrl = new CrisolUrl();
const actionStack = new ActionStack();

describe('ActionStack', () => {
  const contacts = actionStack.of('contacts');

  it('opens, switches and leaves records with the URLs of Odoo', () => {
    const opened = actionStack.withRecord(contacts, 5);
    expect(crisolUrl.serialize(opened)).toBe('/crisol/contacts/5');
    expect(crisolUrl.serialize(actionStack.withRecordReplaced(opened, 6))).toBe('/crisol/contacts/6');
    expect(crisolUrl.serialize(actionStack.withRecordReplaced(opened, 'new'))).toBe('/crisol/contacts/new');
    expect(crisolUrl.serialize(actionStack.withRecord(contacts, 'new'))).toBe('/crisol/contacts/new');
    expect(crisolUrl.serialize(actionStack.parent(opened))).toBe('/crisol/contacts');
  });

  it('links every breadcrumb of a nested stack', () => {
    const stack = crisolUrl.parse('/crisol/contacts/5/companies/3') ?? [];
    expect(actionStack.prefixes(stack).map((prefix) => crisolUrl.serialize(prefix))).toEqual([
      '/crisol/contacts',
      '/crisol/contacts/5',
      '/crisol/contacts/5/companies',
      '/crisol/contacts/5/companies/3',
    ]);
  });

  it('nests an action opened from a record under it', () => {
    const contact = actionStack.withRecord(contacts, 5);
    const attachments = actionStack.withAction(contact, 'attachments', 5);
    expect(crisolUrl.serialize(attachments)).toBe('/crisol/contacts/5/attachments');
    expect(crisolUrl.parse('/crisol/contacts/5/attachments')).toEqual([
      { path: 'contacts', activeId: null, resId: null },
      { path: 'contacts', activeId: null, resId: 5 },
      { path: 'attachments', activeId: 5, resId: null },
    ]);
  });
});
