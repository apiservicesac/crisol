import type { Provider, Type } from '@angular/core';
import type { FieldType } from '../../../core/api/types/fieldDescription';
import type { FieldWidgetDefinition } from '../../../core/registry/fieldWidgetDefinition';
import { RegistryTokens } from '../../../core/registry/registryTokens';

type WidgetLoader = () => Promise<Type<unknown>>;

export function provideFormWidgets(): Provider {
  const char: WidgetLoader = () => import('./basic/charWidget').then((module) => module.CharWidget);
  const text: WidgetLoader = () => import('./basic/textWidget').then((module) => module.TextWidget);
  const html: WidgetLoader = () => import('./basic/htmlWidget').then((module) => module.HtmlWidget);
  const number: WidgetLoader = () => import('./basic/numberWidget').then((module) => module.NumberWidget);
  const binary: WidgetLoader = () => import('./binary/binaryWidget').then((module) => module.BinaryWidget);
  const image: WidgetLoader = () => import('./binary/imageWidget').then((module) => module.ImageWidget);
  const link: WidgetLoader = () => import('./basic/linkWidget').then((module) => module.LinkWidget);
  const tags: WidgetLoader = () =>
    import('./relational/many2manyTagsWidget').then((module) => module.Many2manyTagsWidget);
  const typeEditors = {
    char,
    text,
    html,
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
    float_time: () => import('./basic/floatTimeWidget').then((module) => module.FloatTimeWidget),
    char_lookup: () => import('./basic/charLookupWidget').then((module) => module.CharLookupWidget),
    code: () => import('./basic/codeWidget').then((module) => module.CodeWidget),
    color: () => import('./basic/colorWidget').then((module) => module.ColorWidget),
    color_picker: () => import('./basic/colorPickerWidget').then((module) => module.ColorPickerWidget),
    CopyClipboardChar: () => import('./basic/copyClipboardWidget').then((module) => module.CopyClipboardWidget),
    email: link,
    html,
    iframe_wrapper: () => import('./basic/iframeWrapperWidget').then((module) => module.IframeWrapperWidget),
    image,
    image_url: () => import('./basic/imageUrlWidget').then((module) => module.ImageUrlWidget),
    many2many_tags: tags,
    phone: link,
    priority: () => import('./basic/priorityWidget').then((module) => module.PriorityWidget),
    additional_identifiers: () =>
      import('./identifiers/additionalIdentifiersWidget').then((module) => module.AdditionalIdentifiersWidget),
    partner_merge: () => import('./partners/partnerMergeWidget').then((module) => module.PartnerMergeWidget),
    reset_logo_colors: () => import('./layout/resetLogoColorsWidget').then((module) => module.ResetLogoColorsWidget),
    change_password_users: () =>
      import('./users/changePasswordUsersWidget').then((module) => module.ChangePasswordUsersWidget),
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
    { fieldTypes: ['many2many'], displays: ['cell'], load: tags },
    ...Object.entries(named).map(([name, load]) => ({ name, load })),
  ];
  return RegistryTokens.provideFieldWidgets(definitions);
}
