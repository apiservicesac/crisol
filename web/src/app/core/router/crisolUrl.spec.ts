import type { ActionStackEntry } from './actionStackEntry';
import { CrisolUrl } from './crisolUrl';

const list = (path: string, activeId: number | null = null): ActionStackEntry => ({ path, activeId, resId: null });
const record = (path: string, resId: number | 'new', activeId: number | null = null): ActionStackEntry => ({
  path,
  activeId,
  resId,
});

const crisolUrl = new CrisolUrl();

describe('CrisolUrl', () => {
  const cases: { url: string; stack: ActionStackEntry[] }[] = [
    { url: '/crisol', stack: [] },
    { url: '/crisol/contacts', stack: [list('contacts')] },
    { url: '/crisol/contacts/5', stack: [list('contacts'), record('contacts', 5)] },
    { url: '/crisol/contacts/new', stack: [list('contacts'), record('contacts', 'new')] },
    { url: '/crisol/settings', stack: [list('settings')] },
    { url: '/crisol/users/2', stack: [list('users'), record('users', 2)] },
    { url: '/crisol/sequences', stack: [list('sequences')] },
    {
      url: '/crisol/contacts/5/companies/3',
      stack: [list('contacts'), record('contacts', 5), list('companies', 5), record('companies', 3, 5)],
    },
    {
      url: '/crisol/contacts/5/companies',
      stack: [list('contacts'), record('contacts', 5), list('companies', 5)],
    },
    {
      url: '/crisol/contacts/5/companies/new',
      stack: [list('contacts'), record('contacts', 5), list('companies', 5), record('companies', 'new', 5)],
    },
    { url: '/crisol/7/companies', stack: [list('companies', 7)] },
    { url: '/crisol/7/companies/3', stack: [list('companies', 7), record('companies', 3, 7)] },
    {
      url: '/crisol/contacts/5/users/2/groups/9',
      stack: [
        list('contacts'),
        record('contacts', 5),
        list('users', 5),
        record('users', 2, 5),
        list('groups', 2),
        record('groups', 9, 2),
      ],
    },
    { url: '/crisol/contacts/companies', stack: [list('contacts'), list('companies')] },
  ];

  for (const { url, stack } of cases) {
    it(`parses and serializes ${url}`, () => {
      expect(crisolUrl.parse(url)).toEqual(stack);
      expect(crisolUrl.serialize(stack)).toBe(url);
    });
  }

  it('keeps an active id that differs from the previous record', () => {
    const stack = [list('contacts'), record('contacts', 5), list('companies', 6)];
    expect(crisolUrl.serialize(stack)).toBe('/crisol/contacts/5/6/companies');
    expect(crisolUrl.parse('/crisol/contacts/5/6/companies')).toEqual(stack);
  });

  it('ignores the query string, the fragment and a trailing slash', () => {
    expect(crisolUrl.parse('/crisol/contacts/5/?view_type=form#top')).toEqual([
      list('contacts'),
      record('contacts', 5),
    ]);
  });

  it('refuses whatever is not a stack of action paths', () => {
    for (const url of [
      '/',
      '/login',
      '/crisolx/contacts',
      '/app/1/action/5',
      '/crisol/action-base.action_partners',
      '/crisol/action-12',
      '/crisol/m-website',
      '/crisol/res.partner/7',
      '/crisol/Contacts',
      '/crisol/new',
      '/crisol/5',
      '/crisol/contacts/5/6',
      '/crisol/contacts/new/5',
      '/crisol/new/contacts',
      '/crisol/contacts/0',
      '/crisol/contacts/-1',
      '/crisol//contacts',
    ]) {
      expect(crisolUrl.parse(url), url).toBeNull();
    }
  });
});
