import { parseActionHelp } from './actionHelp';

describe('parseActionHelp', () => {
  it('takes the first paragraph of Odoo help as the title', () => {
    expect(
      parseActionHelp('<p class="o_view_nocontent_smiling_face">Create a Contact</p><p>Track your <b>clients</b>.</p>'),
    ).toEqual({ title: 'Create a Contact', description: 'Track your clients.' });
  });

  it('reads plain text help as the title, and none without help', () => {
    expect(parseActionHelp('Create a Contact in your address book.')).toEqual({
      title: 'Create a Contact in your address book.',
      description: null,
    });
    expect(parseActionHelp(false)).toBeNull();
  });
});
