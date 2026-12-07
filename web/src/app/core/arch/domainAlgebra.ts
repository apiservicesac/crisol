import type { Domain } from '../api/types/domain';

/** Number of top-level expressions of a prefix-notation domain (they are implicitly AND-combined). */
function expressionCount(domain: Domain): number {
  return domain.reduce(
    (count, term) => (term === '&' || term === '|' ? count - 1 : term === '!' ? count : count + 1),
    0,
  );
}

/** One explicit expression, so it can be an operand of `|`. */
function asSingleExpression(domain: Domain): Domain {
  const count = expressionCount(domain);
  return count > 1 ? [...Array.from({ length: count - 1 }, () => '&' as const), ...domain] : domain;
}

export function domainAnd(domains: Domain[]): Domain {
  return domains.flat();
}

export function domainOr(domains: Domain[]): Domain {
  const operands = domains.filter((domain) => domain.length > 0).map(asSingleExpression);
  if (operands.length < domains.length) {
    return [];
  }
  return [...Array.from({ length: operands.length - 1 }, () => '|' as const), ...operands.flat()];
}
