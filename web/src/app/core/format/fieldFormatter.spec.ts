import { TestBed } from '@angular/core/testing';
import { QueryClient } from '@tanstack/angular-query';
import { ComponentTesting } from '../../../testing/componentTesting';
import { SessionApi } from '../api/sessionApi';
import type { FieldDescription } from '../api/types/fieldDescription';
import type { SessionInfo } from '../api/types/sessionInfo';
import { FieldFormatter } from './fieldFormatter';

describe('FieldFormatter', () => {
  const session: SessionInfo = {
    user: { id: 2, name: 'Ana', login: 'ana', lang: 'en_US' },
    company: { id: 1, name: 'My Company' },
    companies: [{ id: 1, name: 'My Company' }],
    groups: [],
    lang_parameters: { date_format: '%d/%m/%Y', time_format: '%H:%M' },
  };
  let formatter: FieldFormatter;

  function field(type: FieldDescription['type'], extra: Partial<FieldDescription> = {}): FieldDescription {
    return { type, string: type, ...extra };
  }

  beforeEach(() => {
    ComponentTesting.configure();
    TestBed.inject(QueryClient).setQueryData(SessionApi.queryKey, session);
    formatter = TestBed.inject(FieldFormatter);
  });

  it('writes empty values as nothing and booleans as yes or no', () => {
    expect(formatter.format(false, field('char'))).toBe('');
    expect(formatter.format(null, field('many2one'))).toBe('');
    expect(formatter.format(true, field('boolean'))).toContain('common.yes');
    expect(formatter.format(false, field('boolean'))).toContain('common.no');
  });

  it('writes relations by name and counts', () => {
    expect(formatter.format([3, 'Peru'], field('many2one'))).toBe('Peru');
    expect(formatter.format([1, 2], field('many2many'))).toContain('values.recordCount.other');
    expect(formatter.format([], field('one2many'))).toBe('');
  });

  it('writes a selection by its label', () => {
    const selection = field('selection', { selection: [['draft', 'Draft']] });
    expect(formatter.format('draft', selection)).toBe('Draft');
    expect(formatter.format('unknown', selection)).toBe('unknown');
  });

  it('writes numbers in the locale with their decimals', () => {
    expect(formatter.format(1234.5, field('float'))).toBe('1,234.50');
    expect(formatter.format(1.234567, field('float'), null, 6)).toBe('1.234567');
    expect(formatter.format(1234, field('integer'))).toBe('1,234');
    expect(formatter.formatAggregate(10, field('integer'))).toBe('10');
    expect(formatter.formatAggregate(undefined, field('float'))).toBe('');
  });

  it('writes dates and times in the formats of the user language', () => {
    expect(formatter.format('2026-12-07', field('date'))).toBe('07/12/2026');
    expect(formatter.formatDateTime(new Date(2026, 11, 7, 9, 5))).toBe('07/12/2026 09:05');
  });

  it('writes a byte count as a size with binary_size', () => {
    expect(formatter.format(32, field('integer'), 'binary_size')).toBe('32 bytes');
    expect(formatter.format(1240, field('integer'), 'binary_size')).toBe('1.21 KB');
  });
});
