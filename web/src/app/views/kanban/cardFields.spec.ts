import type { ArchElement } from '../../core/api/types/archElement';
import { CardFields } from './cardFields';

describe('buildCardFields', () => {
  it('keeps the widget, invisible and tag color field of each known field', () => {
    const arch: ArchElement = {
      tag: 'kanban',
      attrs: {},
      children: [
        { tag: 'field', attrs: { name: 'name' }, children: [] },
        {
          tag: 'field',
          attrs: { name: 'category_id', widget: 'many2many_tags', options: "{'color_field': 'color'}" },
          children: [],
        },
        { tag: 'field', attrs: { name: 'unknown' }, children: [] },
      ],
    };
    const fields = {
      name: { type: 'char' as const, string: 'Name' },
      category_id: { type: 'many2many' as const, string: 'Tags', relation: 'res.partner.category' },
    };
    expect(
      CardFields.buildCardFields(arch, fields).map((field) => [field.name, field.widget, field.colorField]),
    ).toEqual([
      ['name', null, null],
      ['category_id', 'many2many_tags', 'color'],
    ]);
  });
});
