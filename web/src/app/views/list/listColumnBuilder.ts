import type { RecordValues } from '../../core/api/types/recordValues';
import { ListColumnWidth } from './listColumnWidth';
import { FieldWidgetName } from '../../core/registry/fieldWidgetName';
import type { FieldDescription, FieldDescriptions } from '../../core/api/types/fieldDescription';
import { FieldPresentation } from '../../core/format/fieldPresentation';
import type { ArchElement } from '../../core/api/types/archElement';
import { ExpressionEvaluator } from '../../core/arch/expressions/expressionEvaluator';
import { FieldTypes } from '../../core/format/fieldTypes';
import { ArchCapabilities } from '../../core/arch/archCapabilities';
import { ArchElementReader } from '../../core/arch/archElementReader';
import type { ListColumn } from './listColumn';

export class ListColumnBuilder {
  static readonly parentPrefix = 'parent.';

  static buildListColumns(
    arch: ArchElement,
    fields: FieldDescriptions,
    model: string,
    parentValues: RecordValues = {},
  ): ListColumn[] {
    const parentScope = Object.fromEntries(
      Object.entries(parentValues).map(([fieldName, value]) => [
        `${ListColumnBuilder.parentPrefix}${fieldName}`,
        value,
      ]),
    );
    const capabilities = ArchCapabilities.of(arch);
    const editableList = capabilities.editable !== null && capabilities.edit;
    const shown = ArchElementReader.children(arch).flatMap((element) => {
      const name = element.attrs['name'];
      const field = name ? fields[name] : undefined;
      if (
        element.tag !== 'field' ||
        !name ||
        !field ||
        ExpressionEvaluator.evaluateModifier(element.attrs['column_invisible'], parentScope)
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
          handle: element.attrs['widget'] === FieldWidgetName.Handle,
          width: ListColumnWidth.of(
            field,
            element.attrs['widget'] === FieldWidgetName.Handle,
            element.attrs['string'] ?? field.string,
          ),
        };
      });
  }

  private static listAggregate(element: ArchElement, field: FieldDescription): 'sum' | 'avg' | null {
    if (!FieldTypes.isNumericFieldType(field.type)) {
      return null;
    }
    return element.attrs['sum'] !== undefined ? 'sum' : element.attrs['avg'] !== undefined ? 'avg' : null;
  }

  static aggregatedValue(column: ListColumn, sum: number | string | undefined, count: number): number | undefined {
    if (column.aggregate === null || sum === undefined) {
      return undefined;
    }
    const total = Number(sum);
    return column.aggregate === 'avg' ? (count > 0 ? total / count : 0) : total;
  }
}
