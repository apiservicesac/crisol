import type { ArchElement } from '../../core/api/types/viewArch';
import { archDigits, archOption } from './archQueries';

function field(options: string): ArchElement {
  return { tag: 'field', attrs: { name: 'tz', options }, children: [] };
}

describe('archOption', () => {
  it('reads quoted and bare values of a Python dict', () => {
    const node = field(`{'tz_offset_field': 'tz_offset', "mode": "xml", 'no_create': True}`);
    expect(archOption(node, 'tz_offset_field')).toBe('tz_offset');
    expect(archOption(node, 'mode')).toBe('xml');
    expect(archOption(node, 'no_create')).toBe('True');
  });

  it('answers undefined for a missing key or no options', () => {
    expect(archOption(field(`{'mode': 'xml'}`), 'color_field')).toBeUndefined();
    expect(archOption({ tag: 'field', attrs: {}, children: [] }, 'mode')).toBeUndefined();
  });
});

describe('archDigits', () => {
  it("reads the decimals of Odoo's digits", () => {
    expect(archDigits({ tag: 'field', attrs: { name: 'rate', digits: '[12,6]' }, children: [] })).toBe(6);
    expect(archDigits({ tag: 'field', attrs: { name: 'rate', digits: '[12, 12]' }, children: [] })).toBe(12);
    expect(archDigits({ tag: 'field', attrs: { name: 'rate' }, children: [] })).toBeNull();
  });
});
