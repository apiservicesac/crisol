import type { Type } from '@angular/core';
import type { FieldType } from '../../../core/api/types/fieldDescription';
import { BinaryWidget } from './binary/binaryWidget';
import { BooleanWidget } from './basic/booleanWidget';
import { CharWidget } from './basic/charWidget';
import { DateWidget } from './basic/dateWidget';
import { DatetimeWidget } from './basic/datetimeWidget';
import type { FieldWidget } from './fieldWidget';
import { ImageWidget } from './binary/imageWidget';
import { JsonWidget } from './basic/jsonWidget';
import { Many2manyListWidget } from './relational/many2manyListWidget';
import { Many2oneWidget } from './relational/many2oneWidget';
import { NumberWidget } from './basic/numberWidget';
import { One2manyWidget } from './relational/one2manyWidget';
import { SelectionWidget } from './basic/selectionWidget';
import { TextWidget } from './basic/textWidget';

/** The editor of each field type. Adding a field type to the API without a widget fails to compile. */
export const widgetRegistry = {
  char: CharWidget,
  text: TextWidget,
  html: TextWidget,
  boolean: BooleanWidget,
  integer: NumberWidget,
  float: NumberWidget,
  monetary: NumberWidget,
  date: DateWidget,
  datetime: DatetimeWidget,
  selection: SelectionWidget,
  many2one: Many2oneWidget,
  many2many: Many2manyListWidget,
  one2many: One2manyWidget,
  json: JsonWidget,
  binary: BinaryWidget,
  image: ImageWidget,
} satisfies Record<FieldType, Type<FieldWidget>>;
