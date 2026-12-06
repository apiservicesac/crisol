import type { ArchElement } from '../../core/api/types/viewArch';
import { archOption } from './archQueries';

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
