import type { Type } from '@angular/core';
import { AttachmentPreviewWidget } from './attachmentPreviewWidget';
import { AuditChangesWidget } from './auditChangesWidget';
import { BinaryWidget } from './binaryWidget';
import { BooleanToggleWidget } from './booleanToggleWidget';
import { CharLookupWidget } from './charLookupWidget';
import { CodeWidget } from './codeWidget';
import { ColorWidget } from './colorWidget';
import { ColorPickerWidget } from './colorPickerWidget';
import { CopyClipboardWidget } from './copyClipboardWidget';
import type { FieldWidget } from './fieldWidget';
import { IframeWrapperWidget } from './iframeWrapperWidget';
import { ImageUrlWidget } from './imageUrlWidget';
import { ImageWidget } from './imageWidget';
import { LinkWidget } from './linkWidget';
import { Many2manyTagsWidget } from './many2manyTagsWidget';
import { SelectionBadgeWidget } from './selectionBadgeWidget';
import { TimezoneMismatchWidget } from './timezoneMismatchWidget';
import { UserPrivilegesWidget } from './userPrivilegesWidget';

/** Widgets a view names with `widget="..."`, used instead of the field type's. */
export const namedWidgets: Readonly<Record<string, Type<FieldWidget>>> = {
  attachment_preview: AttachmentPreviewWidget,
  audit_changes: AuditChangesWidget,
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
