import type { FieldDescriptions } from '../../core/api/types/fieldDescription';
import type { ArchElement } from '../../core/api/types/archElement';
import { ListColumnBuilder } from './listColumnBuilder';

describe('buildListColumns', () => {
  const fields: FieldDescriptions = {
    image_128: { type: 'image', string: 'Image 128' },
    name: { type: 'char', string: 'Name' },
    email: { type: 'char', string: 'Email' },
  };
  const field = (name: string): ArchElement => ({ tag: 'field', attrs: { name }, children: [] });

  it('shows the image of the arch as the avatar of the first column', () => {
    const arch: ArchElement = {
      tag: 'list',
      attrs: {},
      children: [field('image_128'), field('name'), field('email')],
    };
    const columns = ListColumnBuilder.buildListColumns(arch, fields, 'res.partner');
    expect(columns.map((column) => column.name)).toEqual(['name', 'email']);
    expect(columns.map((column) => column.imageField)).toEqual(['image_128', null]);
    expect(columns.every((column) => column.model === 'res.partner')).toBe(true);
  });

  it('keeps every column without an image', () => {
    const arch: ArchElement = { tag: 'list', attrs: {}, children: [field('name'), field('email')] };
    expect(ListColumnBuilder.buildListColumns(arch, fields, 'res.partner').map((column) => column.imageField)).toEqual([
      null,
      null,
    ]);
  });

  it('keeps the widget the arch names', () => {
    const arch: ArchElement = {
      tag: 'list',
      attrs: {},
      children: [field('name'), { tag: 'field', attrs: { name: 'email', widget: 'email' }, children: [] }],
    };
    expect(ListColumnBuilder.buildListColumns(arch, fields, 'res.partner').map((column) => column.widget)).toEqual([
      null,
      'email',
    ]);
  });

  it('sums or averages only the numeric columns the arch asks for', () => {
    const numericFields: FieldDescriptions = {
      color: { type: 'integer', string: 'Color' },
      amount: { type: 'float', string: 'Amount' },
      rate: { type: 'float', string: 'Rate' },
    };
    const arch: ArchElement = {
      tag: 'list',
      attrs: {},
      children: [
        field('color'),
        { tag: 'field', attrs: { name: 'amount', sum: 'Total' }, children: [] },
        { tag: 'field', attrs: { name: 'rate', avg: 'Average' }, children: [] },
      ],
    };
    const columns = ListColumnBuilder.buildListColumns(arch, numericFields, 'res.currency');
    expect(columns.map((column) => column.aggregate)).toEqual([null, 'sum', 'avg']);
    expect(columns.map((column) => ListColumnBuilder.aggregatedValue(column, 12, 4))).toEqual([undefined, 12, 3]);
    expect(columns.map((column) => ListColumnBuilder.aggregatedValue(column, '12.5', 5))).toEqual([
      undefined,
      12.5,
      2.5,
    ]);
  });

  it('hides a column by the values of the parent record', () => {
    const colorFields: FieldDescriptions = {
      name: { type: 'char', string: 'Value' },
      html_color: { type: 'char', string: 'Color' },
    };
    const hiddenUnlessColor = JSON.stringify({
      op: '!=',
      left: { field: 'parent.display_type' },
      right: { value: 'color' },
    });
    const arch: ArchElement = {
      tag: 'list',
      attrs: {},
      children: [
        field('name'),
        { tag: 'field', attrs: { name: 'html_color', column_invisible: hiddenUnlessColor }, children: [] },
      ],
    };
    const shown = (displayType: string) =>
      ListColumnBuilder.buildListColumns(arch, colorFields, 'product.attribute.value', {
        display_type: displayType,
      }).map((column) => column.name);
    expect(shown('color')).toEqual(['name', 'html_color']);
    expect(shown('radio')).toEqual(['name']);
  });
});
