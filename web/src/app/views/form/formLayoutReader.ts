import type { FieldDescriptions } from '../../core/api/types/fieldDescription';
import { FieldWidgetName } from '../../core/registry/fieldWidgetName';
import type { ArchElement } from '../../core/api/types/archElement';
import { ExpressionEvaluator } from '../../core/arch/expressions/expressionEvaluator';
import { ArchElementReader } from '../../core/arch/archElementReader';
import type { FormLayout } from './formLayout';

export class FormLayoutReader {
  static describeFormLayout(arch: ArchElement | null): FormLayout {
    if (!arch) {
      return { headerButtons: [], statusbarFields: [], sheetNodes: [], buttonBox: null, chatter: false };
    }
    const header = ArchElementReader.children(arch).find((element) => element.tag === 'header');
    return {
      headerButtons: header
        ? ArchElementReader.children(header).filter((element) => element.attrs['widget'] !== FieldWidgetName.Statusbar)
        : [],
      statusbarFields: header
        ? ArchElementReader.fields(header).filter((element) => element.attrs['widget'] === FieldWidgetName.Statusbar)
        : [],
      sheetNodes: ArchElementReader.children(arch).filter(
        (element) => element.tag !== 'header' && element.tag !== 'chatter',
      ),
      buttonBox: FormLayoutReader.findButtonBox(arch),
      chatter: ArchElementReader.children(arch).some((element) => element.tag === 'chatter'),
    };
  }

  static formFieldNames(arch: ArchElement | null, fields: FieldDescriptions): string[] {
    if (!arch) {
      return [];
    }
    const names = new Set<string>(['name', 'active']);
    FormLayoutReader.collectFieldNames(arch, names);
    return [...names].filter((name) => fields[name] !== undefined);
  }

  private static collectFieldNames(element: ArchElement, names: Set<string>): void {
    const fieldName = element.attrs['name'];
    if (element.tag === 'field' && fieldName) {
      names.add(fieldName);
    }
    for (const attribute of ['invisible', 'readonly', 'required', 'context']) {
      for (const name of ExpressionEvaluator.modifierFieldNames(element.attrs[attribute])) {
        names.add(name);
      }
    }
    if (element.tag === 'field') {
      return;
    }
    for (const child of ArchElementReader.children(element)) {
      FormLayoutReader.collectFieldNames(child, names);
    }
  }

  private static findButtonBox(element: ArchElement): ArchElement | null {
    if (element.attrs['name'] === 'button_box') {
      return element;
    }
    for (const child of ArchElementReader.children(element)) {
      const found = FormLayoutReader.findButtonBox(child);
      if (found) {
        return found;
      }
    }
    return null;
  }
}
