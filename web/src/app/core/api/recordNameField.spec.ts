import { describe, expect, it } from 'vitest';
import { RecordNameField } from './recordNameField';

describe('RecordNameField', () => {
  it('takes the field the server marks as the record name', () => {
    expect(
      RecordNameField.of({
        email: { type: 'char', string: 'Email', rec_name: true },
        name: { type: 'char', string: 'Name' },
      }),
    ).toBe('email');
  });

  it('falls back to name', () => {
    expect(RecordNameField.of({ name: { type: 'char', string: 'Name' } })).toBe('name');
  });
});
