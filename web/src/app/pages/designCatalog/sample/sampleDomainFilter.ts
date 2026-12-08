import type { Domain, DomainTerm } from '../../../core/api/types/domain';
import type { ServerRecord } from '../../../core/api/types/recordValues';

/** Whether a sample record matches a domain: the operators the catalog's views send, in Polish notation. */
export class SampleDomainFilter {
  private position = 0;

  private constructor(
    private readonly terms: readonly DomainTerm[],
    private readonly record: ServerRecord,
  ) {}

  static matches(domain: Domain, record: ServerRecord): boolean {
    let matches = true;
    const filter = new SampleDomainFilter(domain, record);
    // Top-level expressions are joined by an implicit `&`.
    while (filter.position < domain.length) {
      matches = filter.expression() && matches;
    }
    return matches;
  }

  private expression(): boolean {
    const term = this.terms[this.position++];
    if (term === '&') {
      const left = this.expression();
      return this.expression() && left;
    }
    if (term === '|') {
      const left = this.expression();
      return this.expression() || left;
    }
    if (term === '!') {
      return !this.expression();
    }
    return term === undefined ? true : this.leaf(term[0], term[1], term[2]);
  }

  private leaf(fieldName: string, operator: string, expected: unknown): boolean {
    const value = SampleDomainFilter.comparable(this.record[fieldName.split('.')[0] ?? fieldName]);
    const wanted = SampleDomainFilter.comparable(expected);
    switch (operator) {
      case '=':
        return SampleDomainFilter.equals(value, wanted);
      case '!=':
        return !SampleDomainFilter.equals(value, wanted);
      case 'in':
        return Array.isArray(expected) && expected.some((item) => SampleDomainFilter.equals(value, item));
      case 'not in':
        return !(Array.isArray(expected) && expected.some((item) => SampleDomainFilter.equals(value, item)));
      case 'ilike':
      case 'like':
        return String(value).toLowerCase().includes(String(wanted).toLowerCase());
      default:
        return true;
    }
  }

  /** A many2one compares by its id, a many2many by any of its ids. */
  private static comparable(value: unknown): unknown {
    return Array.isArray(value) && value.length === 2 && typeof value[1] === 'string' ? value[0] : (value ?? false);
  }

  private static equals(value: unknown, wanted: unknown): boolean {
    if (Array.isArray(value)) {
      return value.includes(wanted);
    }
    return value === wanted || (value === false && wanted === null) || (value === null && wanted === false);
  }
}
