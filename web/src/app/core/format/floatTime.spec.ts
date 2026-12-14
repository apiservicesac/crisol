import { FloatTime } from './floatTime';

describe('FloatTime', () => {
  it('shows hours as a clock and reads either form back', () => {
    expect(FloatTime.format(8.5)).toBe('08:30');
    expect(FloatTime.format(17)).toBe('17:00');
    expect(FloatTime.format(-1.25)).toBe('-01:15');
    expect(FloatTime.parse('08:30')).toBe(8.5);
    expect(FloatTime.parse('7:45')).toBe(7.75);
    expect(FloatTime.parse('8,5')).toBe(8.5);
    expect(FloatTime.parse('')).toBeNull();
    expect(FloatTime.parse('ocho')).toBeNull();
  });
});
