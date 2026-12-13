import type { ArchElement } from '../api/types/archElement';
import { ArchElementReader } from './archElementReader';

describe('ArchElementReader', () => {
  const reader = (attrs: Record<string, string>, children: ArchElement['children'] = []): ArchElementReader =>
    new ArchElementReader({ tag: 'field', attrs, children });

  it('reads booleans as views write them', () => {
    expect(reader({ nolabel: '1' }).isTrue('nolabel')).toBe(true);
    expect(reader({ password: 'True' }).isTrue('password')).toBe(true);
    expect(reader({ nolabel: '0' }).isTrue('nolabel')).toBe(false);
    expect(reader({ create: 'false' }).isFalse('create')).toBe(true);
    expect(reader({}).isFalse('create')).toBe(false);
  });

  it('reads classes and the highlighted button', () => {
    expect(reader({ class: 'btn btn-primary' }).isHighlighted()).toBe(true);
    expect(reader({ class: 'oe_highlight o_row' }).hasClass('o_row')).toBe(true);
    expect(reader({ class: 'btn-primary-ish' }).isHighlighted()).toBe(false);
  });

  it('reads options as a Python dict, nested values included', () => {
    const options = reader({
      options: `{'color_field': 'color', "mode": "xml", 'no_create': True, 'horizontal': true, 'size': [1, 2]}`,
    });
    expect(options.optionText('color_field')).toBe('color');
    expect(options.optionText('mode')).toBe('xml');
    expect(options.optionFlag('no_create')).toBe(true);
    expect(options.optionFlag('horizontal')).toBe(true);
    expect(options.options()['size']).toEqual([1, 2]);
    expect(reader({ options: '{broken' }).options()).toEqual({});
    expect(reader({}).optionText('mode')).toBeNull();
  });

  it('reads the decimals of the digits attribute', () => {
    expect(reader({ digits: '[12,6]' }).digits()).toBe(6);
    expect(reader({ digits: '[12, 12]' }).digits()).toBe(12);
    expect(reader({}).digits()).toBeNull();
  });

  it('walks the tree', () => {
    const tree: ArchElement = {
      tag: 'form',
      attrs: {},
      children: [
        { text: 'Hello ' },
        { tag: 'group', attrs: {}, children: [{ tag: 'field', attrs: { name: 'a' }, children: [{ text: 'world' }] }] },
      ],
    };
    expect(ArchElementReader.children(tree).map((element) => element.tag)).toEqual(['group']);
    expect(ArchElementReader.fields(tree).map((element) => element.attrs['name'])).toEqual(['a']);
    expect(ArchElementReader.text(tree)).toBe('Hello world');
  });
});
