import { TestBed } from '@angular/core/testing';
import { QueryClient } from '@tanstack/angular-query';
import { ComponentTesting } from '../../../testing/componentTesting';
import { FakeServer } from '../../../testing/fakeServer';
import { QueryKeys } from '../api/queryKeys';
import type { FieldDescription } from '../api/types/fieldDescription';
import type { SessionInfo } from '../api/types/sessionInfo';
import type { RecordValues } from '../api/types/recordValues';
import { DateTimeFormatter } from './dateTimeFormatter';
import { NumberFormatter } from './numberFormatter';
import { FieldFormatter } from './fieldFormatter';
import { FieldPresentation } from './fieldPresentation';

describe('FieldFormatter', () => {
  const session: SessionInfo = {
    user: { id: 2, name: 'Ana', login: 'ana', lang: 'en_US' },
    company: { id: 1, name: 'My Company', parent_id: null },
    companies: [{ id: 1, name: 'My Company', parent_id: null }],
    active_company_ids: [1],
    groups: [],
    lang_parameters: { date_format: '%d/%m/%Y', time_format: '%H:%M:%S' },
    modules: ['base'],
  };
  let formatter: FieldFormatter;

  function field(type: FieldDescription['type'], extra: Partial<FieldDescription> = {}): FieldPresentation {
    return new FieldPresentation({ type, string: type, ...extra });
  }

  beforeEach(() => {
    new FakeServer({
      '/models/res.currency/search_read': () => ({
        records: [{ id: 3, symbol: 'S/', position: 'before', decimal_places: 2 }],
        total: 1,
        total_limited: false,
      }),
    }).install();
    ComponentTesting.configure();
    TestBed.inject(QueryClient).setQueryData(QueryKeys.session(), session);
    formatter = TestBed.inject(FieldFormatter);
  });

  afterEach(() => {
    vi.unstubAllGlobals();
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

  it('writes numbers in the locale with the digits of the arch', () => {
    expect(formatter.format(1234.5, field('float'))).toBe('1,234.50');
    const rate = new FieldPresentation({ type: 'float', string: 'Rate' }, null, 6);
    expect(formatter.format(1.234567, rate)).toBe('1.234567');
    expect(
      formatter.format('0.266951234567', new FieldPresentation({ type: 'monetary', string: 'Rate' }, null, 12)),
    ).toBe('0.266951234567');
    expect(formatter.format(1234, field('integer'))).toBe('1,234');
    expect(formatter.format(-0, field('float'))).toBe('0.00');
    expect(formatter.format(-0.001, field('float'))).toBe('0.00');
    expect(formatter.format(-2.5, field('float'))).toBe('-2.50');
    expect(formatter.formatAggregate(10, field('integer'))).toBe('10');
    expect(formatter.formatAggregate(1.5, rate)).toBe('1.500000');
    expect(formatter.formatAggregate(undefined, field('float'))).toBe('');
  });

  it('writes an amount with the currency of its record', async () => {
    const amount = new FieldPresentation({ type: 'monetary', string: 'Total' }, null, null, 'currency_id');
    expect(formatter.format(1500, amount, { currency_id: [3, 'PEN'] })).toBe('1,500.00');
    await new Promise((resolve) => setTimeout(resolve));
    await TestBed.inject(QueryClient).refetchQueries();
    TestBed.tick();
    expect(formatter.format(1500, amount, { currency_id: [3, 'PEN'] })).toBe(`S/${String.fromCharCode(0xa0)}1,500.00`);
    expect(formatter.format(1500, amount, {})).toBe('1,500.00');
    const soles: RecordValues = { currency_id: [3, 'PEN'] };
    expect(formatter.formatAggregate(3000, amount, [soles, soles])).toBe(`S/${String.fromCharCode(0xa0)}3,000.00`);
    expect(formatter.formatAggregate(3000, amount, [soles, { currency_id: [4, 'USD'] }])).toBe('3,000.00');
  });

  it('reads numbers typed in the locale', () => {
    const numbers = TestBed.inject(NumberFormatter);
    expect(numbers.parse('12,450.5')).toBe(12450.5);
    expect(numbers.parse('-3')).toBe(-3);
    expect(numbers.parse('doce')).toBeNull();
  });

  it('writes dates and times in the formats of the user language', () => {
    const dates = TestBed.inject(DateTimeFormatter);
    expect(formatter.format('2026-12-07', field('date'))).toBe('07/12/2026');
    expect(dates.dateTime(new Date(2026, 11, 7, 9, 5))).toBe('07/12/2026 09:05');
    expect(dates.timeOfDay(new Date(2026, 11, 7, 9, 5))).toBe('09:05');
    expect(dates.relativeDay(new Date(2026, 11, 7, 9), new Date(2026, 11, 7, 18))).toContain('chatter.today');
    expect(dates.relativeDay(new Date(2026, 11, 6, 9), new Date(2026, 11, 7, 18))).toContain('chatter.yesterday');
    expect(dates.relativeDay(new Date(2026, 11, 1, 9), new Date(2026, 11, 7, 18))).toBe('01/12/2026');
  });

  it('writes a byte count as a size with binary_size', () => {
    const size = (bytes: number) =>
      formatter.format(bytes, new FieldPresentation({ type: 'integer', string: 'Size' }, 'binary_size'));
    expect(size(32)).toBe('32 bytes');
    expect(size(1240)).toBe('1.21 KB');
  });
});
