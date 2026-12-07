import type { Type } from '@angular/core';
import { AttachmentPreviewWidget } from './binary/attachmentPreviewWidget';
import { BinaryWidget } from './binary/binaryWidget';
import { BooleanToggleWidget } from './basic/booleanToggleWidget';
import { CharLookupWidget } from './basic/charLookupWidget';
import { CodeWidget } from './basic/codeWidget';
import { ColorWidget } from './basic/colorWidget';
import { ColorPickerWidget } from './basic/colorPickerWidget';
import { CopyClipboardWidget } from './basic/copyClipboardWidget';
import type { FieldWidget } from './fieldWidget';
import { IframeWrapperWidget } from './basic/iframeWrapperWidget';
import { ImageUrlWidget } from './basic/imageUrlWidget';
import { ImageWidget } from './binary/imageWidget';
import { LinkWidget } from './basic/linkWidget';
import { Many2manyTagsWidget } from './relational/many2manyTagsWidget';
import { SelectionBadgeWidget } from './basic/selectionBadgeWidget';
import { TimezoneMismatchWidget } from './basic/timezoneMismatchWidget';
import { UserPrivilegesWidget } from './basic/userPrivilegesWidget';

/** Widgets a view names with `widget="..."`, used instead of the field type's. */
export const namedWidgets: Readonly<Record<string, Type<FieldWidget>>> = {
  attachment_preview: AttachmentPreviewWidget,
  binary: BinaryWidget,
  boolean_toggle: BooleanToggleWidget,
  char_lookup: CharLookupWidget,
  code: CodeWidget,
  color: ColorWidget,
  color_picker: ColorPickerWidget,
  CopyClipboardChar: CopyClipboardWidget,
  email: LinkWidget,
  iframe_wrapper: IframeWrapperWidget,
  image: ImageWidget,
  image_url: ImageUrlWidget,
  many2many_tags: Many2manyTagsWidget,
  phone: LinkWidget,
  selection_badge: SelectionBadgeWidget,
  timezone_mismatch: TimezoneMismatchWidget,
  url: LinkWidget,
  user_privileges: UserPrivilegesWidget,
};
