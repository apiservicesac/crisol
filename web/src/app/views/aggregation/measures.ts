import type { FieldDescriptions } from '../../core/api/types/fieldDescription';
import type { AggregateSums } from '../../core/api/types/readGroup';

export interface MeasureChoice {
  name: string;
  label: string;
}

export class Measures {
  static readonly count = '__count';
  private static readonly summable: readonly string[] = ['integer', 'float', 'monetary'];
  private static readonly ignored: readonly string[] = ['id', 'sequence', 'color'];

  static choices(fields: FieldDescriptions, countLabel: string): MeasureChoice[] {
    const summed = Object.entries(fields)
      .flatMap(([name, field]) =>
        field && Measures.summable.includes(field.type) && field.store !== false && !Measures.isReference(name)
          ? [{ name, label: field.string }]
          : [],
      )
      .sort((left, right) => left.label.localeCompare(right.label));
    return [{ name: Measures.count, label: countLabel }, ...summed];
  }

  static isReference(name: string): boolean {
    return Measures.ignored.includes(name) || name.endsWith('_id') || name.endsWith('_uid');
  }

  static aggregates(measures: readonly string[]): string[] {
    return measures.filter((measure) => measure !== Measures.count);
  }

  static value(measure: string, count: number, aggregates: AggregateSums): number {
    if (measure === Measures.count) {
      return count;
    }
    const value = aggregates[measure];
    return typeof value === 'number' ? value : Number(value ?? 0);
  }

  static decimals(measure: string, fields: FieldDescriptions): number {
    const field = fields[measure];
    if (measure === Measures.count || !field || field.type === 'integer') {
      return 0;
    }
    return field.digits?.[1] ?? 2;
  }
}
