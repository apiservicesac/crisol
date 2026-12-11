import type { Domain } from '../api/types/domain';

export class DomainAlgebra {
  private static expressionCount(domain: Domain): number {
    return domain.reduce(
      (count, term) => (term === '&' || term === '|' ? count - 1 : term === '!' ? count : count + 1),
      0,
    );
  }

  private static asSingleExpression(domain: Domain): Domain {
    const count = DomainAlgebra.expressionCount(domain);
    return count > 1 ? [...Array.from({ length: count - 1 }, () => '&' as const), ...domain] : domain;
  }

  static domainAnd(domains: Domain[]): Domain {
    return domains.flat();
  }

  static domainOr(domains: Domain[]): Domain {
    const operands = domains
      .filter((domain) => domain.length > 0)
      .map((domain) => DomainAlgebra.asSingleExpression(domain));
    if (operands.length < domains.length) {
      return [];
    }
    return [...Array.from({ length: operands.length - 1 }, () => '|' as const), ...operands.flat()];
  }
}
