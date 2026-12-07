export type ComparisonOperator = '==' | '!=' | '<' | '<=' | '>' | '>=' | 'in' | 'not in';

export type Expression =
  | { field: string }
  | { value: string | number | boolean | null }
  | { list: unknown[] }
  | { dict: Record<string, Expression> }
  | { op: 'not'; operand: Expression }
  | { op: 'and' | 'or'; left: Expression; right: Expression }
  | { op: ComparisonOperator; left: Expression; right: Expression };
