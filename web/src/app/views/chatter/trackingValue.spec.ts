import { trackedFieldType, trackedFieldValue } from './trackingValue';

describe('tracked values', () => {
  it('reads each value back as its field holds it', () => {
    expect(trackedFieldValue(1, 'boolean')).toBe(true);
    expect(trackedFieldValue(false, 'boolean')).toBe(false);
    expect(trackedFieldValue('2026-12-06T00:00:00Z', 'date')).toBe('2026-12-06');
    expect(trackedFieldValue('Azure Interior', 'many2one')).toBe('Azure Interior');
    expect(trackedFieldValue(false, 'char')).toBe(false);
  });

  it('writes names and labels as text', () => {
    expect(trackedFieldType('many2one')).toBe('char');
    expect(trackedFieldType('selection')).toBe('char');
    expect(trackedFieldType('monetary')).toBe('monetary');
  });
});
