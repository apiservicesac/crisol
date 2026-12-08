import type { Provider, Type } from '@angular/core';
import type { FieldType } from '../../../core/api/types/fieldDescription';
import type { FieldWidgetDefinition } from '../../../core/registry/fieldWidgetDefinition';
import { RegistryTokens } from '../../../core/registry/registryTokens';

type WidgetLoader = () => Promise<Type<unknown>>;

/**
 * The widgets of the form views: the editor of every field type (adding a type to the API without one fails to
 * compile) and the widgets archs name with `widget="..."`.
 */
export function provideFormWidgets(): Provider {
  const char: WidgetLoader = () => import('./basic/charWidget').then((module) => module.CharWidget);
  const text: WidgetLoader = () => import('./basic/textWidget').then((module) => module.TextWidget);
  const number: WidgetLoader = () => import('./basic/numberWidget').then((module) => module.NumberWidget);
  const binary: WidgetLoader = () => import('./binary/binaryWidget').then((module) => module.BinaryWidget);
  const image: WidgetLoader = () => import('./binary/imageWidget').then((module) => module.ImageWidget);
  const link: WidgetLoader = () => import('./basic/linkWidget').then((module) => module.LinkWidget);
  const tags: WidgetLoader = () =>
    import('./relational/many2manyTagsWidget').then((module) => module.Many2manyTagsWidget);
  const typeEditors = {
    char,
    text,
    html: text,
    boolean: () => import('./basic/booleanWidget').then((module) => module.BooleanWidget),
    integer: number,
    float: number,
    monetary: number,
    date: () => import('./basic/dateWidget').then((module) => module.DateWidget),
    datetime: () => import('./basic/datetimeWidget').then((module) => module.DatetimeWidget),
    selection: () => import('./basic/selectionWidget').then((module) => module.SelectionWidget),
    many2one: () => import('./relational/many2oneWidget').then((module) => module.Many2oneWidget),
    many2many: () => import('./relational/many2manyListWidget').then((module) => module.Many2manyListWidget),
    one2many: () => import('./relational/one2manyWidget').then((module) => module.One2manyWidget),
    json: () => import('./basic/jsonWidget').then((module) => module.JsonWidget),
    binary,
    image,
  } satisfies Record<FieldType, WidgetLoader>;
  const named: Record<string, WidgetLoader> = {
    attachment_preview: () =>
      import('./binary/attachmentPreviewWidget').then((module) => module.AttachmentPreviewWidget),
    binary,
    boolean_toggle: () => import('./basic/booleanToggleWidget').then((module) => module.BooleanToggleWidget),
    char_lookup: () => import('./basic/charLookupWidget').then((module) => module.CharLookupWidget),
    code: () => import('./basic/codeWidget').then((module) => module.CodeWidget),
    color: () => import('./basic/colorWidget').then((module) => module.ColorWidget),
    color_picker: () => import('./basic/colorPickerWidget').then((module) => module.ColorPickerWidget),
    CopyClipboardChar: () => import('./basic/copyClipboardWidget').then((module) => module.CopyClipboardWidget),
    email: link,
    iframe_wrapper: () => import('./basic/iframeWrapperWidget').then((module) => module.IframeWrapperWidget),
    image,
    image_url: () => import('./basic/imageUrlWidget').then((module) => module.ImageUrlWidget),
    many2many_tags: tags,
    phone: link,
    priority: () => import('./basic/priorityWidget').then((module) => module.PriorityWidget),
    selection_badge: () => import('./basic/selectionBadgeWidget').then((module) => module.SelectionBadgeWidget),
    timezone_mismatch: () =>
      import('../../../addons/base/widgets/timezoneMismatchWidget').then((module) => module.TimezoneMismatchWidget),
    url: link,
  };
  const isFieldType = (name: string): name is FieldType => Object.hasOwn(typeEditors, name);
  const definitions: FieldWidgetDefinition[] = [
    ...Object.entries(typeEditors).flatMap(([fieldType, load]) =>
      isFieldType(fieldType) ? [{ fieldTypes: [fieldType], load }] : [],
    ),
    // A many2many in a cell of an edited list row shows its tags, as Odoo's.
    { fieldTypes: ['many2many'], displays: ['cell'], load: tags },
    ...Object.entries(named).map(([name, load]) => ({ name, load })),
  ];
  return RegistryTokens.provideFieldWidgets(definitions);
}
