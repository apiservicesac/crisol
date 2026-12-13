import type { FieldDescription } from '../api/types/fieldDescription';
import type { ArchElement } from '../api/types/archElement';
import { FieldPresentation } from './fieldPresentation';

describe('FieldPresentation', () => {
  const amount: FieldDescription = { type: 'monetary', string: 'Total', currency_field: 'currency_id' };
  const price: FieldDescription = { type: 'float', string: 'Price', digits: [16, 4] };

  function element(attrs: Record<string, string> = {}): ArchElement {
    return { tag: 'field', attrs: { name: 'x', ...attrs }, children: [] };
  }

  it("takes the field's digits and currency field without view options", () => {
    expect(FieldPresentation.of(element(), price).digits).toBe(4);
    expect(FieldPresentation.of(element(), amount).currencyField).toBe('currency_id');
  });

  it('lets the arch override them', () => {
    expect(FieldPresentation.of(element({ digits: '[16, 2]' }), price).digits).toBe(2);
    const other = element({ options: "{'currency_field': 'company_currency_id'}" });
    expect(FieldPresentation.of(other, amount).currencyField).toBe('company_currency_id');
  });
});
