import type { FieldDescription, FieldDescriptions } from '../../core/api/types/fieldDescription';
import { FieldPresentation } from '../../core/format/fieldPresentation';
import type { ArchElement } from '../../core/api/types/viewArch';
import { ExpressionEvaluator } from '../../core/arch/expressions/expressionEvaluator';
import { FieldTypes } from '../../core/format/fieldTypes';
import { ArchCapabilities } from '../../core/arch/archCapabilities';
import { ArchElementReader } from '../../core/arch/archElementReader';
import type { ListColumn } from './listColumn';

export class ListColumnBuilder {
  static buildListColumns(arch: ArchElement, fields: FieldDescriptions, model: string): ListColumn[] {
    const capabilities = ArchCapabilities.of(arch);
    const editableList = capabilities.editable !== null && capabilities.edit;
    const shown = ArchElementReader.children(arch).flatMap((element) => {
      const name = element.attrs['name'];
      const field = name ? fields[name] : undefined;
      if (
        element.tag !== 'field' ||
        !name ||
        !field ||
        ExpressionEvaluator.evaluateModifier(element.attrs['column_invisible'], {})
      ) {
        return [];
      }
      return [{ element, name, field }];
    });
    const imageField = shown.find((entry) => entry.field.type === 'image')?.name ?? null;
    return shown
      .filter((entry) => entry.field.type !== 'image')
      .map(({ element, name, field }, index) => {
        const optional = element.attrs['optional'];
        return {
          name,
          node: element,
          label: element.attrs['string'] ?? field.string,
          field,
          numeric: FieldTypes.isNumericFieldType(field.type),
          optional: optional === 'hide' || optional === 'show' ? optional : null,
          model,
          imageField: index === 0 ? imageField : null,
          widget: element.attrs['widget'] ?? null,
          colorField: new ArchElementReader(element).optionText('color_field'),
          presentation: FieldPresentation.of(element, field),
          aggregate: ListColumnBuilder.listAggregate(element, field),
          editable:
            editableList && !field.readonly && !ExpressionEvaluator.evaluateModifier(element.attrs['readonly'], {}),
        };
      });
  }

  private static listAggregate(element: ArchElement, field: FieldDescription): 'sum' | 'avg' | null {
    if (!FieldTypes.isNumericFieldType(field.type)) {
      return null;
    }
    return element.attrs['sum'] !== undefined ? 'sum' : element.attrs['avg'] !== undefined ? 'avg' : null;
  }

  /** The value a column's footer or group row shows: its sum, or the average over the records counted. */
  static aggregatedValue(column: ListColumn, sum: number | undefined, count: number): number | undefined {
    if (column.aggregate === null || sum === undefined) {
      return undefined;
    }
    return column.aggregate === 'avg' ? (count > 0 ? sum / count : 0) : sum;
  }
}
