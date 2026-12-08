import { TrackingValue } from './trackingValue';

describe('tracked values', () => {
  it('reads each value back as its field holds it', () => {
    expect(TrackingValue.trackedFieldValue(1, 'boolean')).toBe(true);
    expect(TrackingValue.trackedFieldValue(false, 'boolean')).toBe(false);
    expect(TrackingValue.trackedFieldValue('2026-12-06T00:00:00Z', 'date')).toBe('2026-12-06');
    expect(TrackingValue.trackedFieldValue('Azure Interior', 'many2one')).toBe('Azure Interior');
    expect(TrackingValue.trackedFieldValue(false, 'char')).toBe(false);
  });

  it('writes names and labels as text', () => {
    expect(TrackingValue.trackedFieldType('many2one')).toBe('char');
    expect(TrackingValue.trackedFieldType('selection')).toBe('char');
    expect(TrackingValue.trackedFieldType('monetary')).toBe('monetary');
  });
});
