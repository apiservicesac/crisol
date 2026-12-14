import { describe, expect, it } from 'vitest';
import { ListColumnWidth } from './listColumnWidth';

describe('ListColumnWidth', () => {
  it('fixes numbers, dates, checkboxes and handles and lets text share the rest', () => {
    expect(ListColumnWidth.of({ type: 'float', string: 'Price' }, false, 'Price')).toBe(112);
    expect(ListColumnWidth.of({ type: 'integer', string: 'Sequence' }, true, 'Sequence')).toBe(32);
    expect(ListColumnWidth.of({ type: 'datetime', string: 'Date' }, false, 'Date')).toBe(156);
    expect(ListColumnWidth.of({ type: 'char', string: 'Name' }, false, 'Name')).toBeNull();
    expect(ListColumnWidth.of({ type: 'many2one', string: 'Vendor' }, false, 'Vendor')).toBeNull();
  });

  it('widens a fixed column to fit its title', () => {
    expect(ListColumnWidth.of({ type: 'boolean', string: 'Public key' }, false, 'Clave pública')).toBe(121);
  });
});
