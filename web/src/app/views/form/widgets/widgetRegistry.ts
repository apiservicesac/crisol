import type { Type } from '@angular/core';
import type { FieldType } from '../../../core/api/types/fieldDescription';
import { BinaryWidget } from './binaryWidget';
import { BooleanWidget } from './booleanWidget';
import { CharWidget } from './charWidget';
import { DateWidget } from './dateWidget';
import { DatetimeWidget } from './datetimeWidget';
import type { FieldWidget } from './fieldWidget';
import { ImageWidget } from './imageWidget';
import { JsonWidget } from './jsonWidget';
import { Many2manyListWidget } from './many2manyListWidget';
import { Many2oneWidget } from './many2oneWidget';
import { NumberWidget } from './numberWidget';
import { One2manyWidget } from './one2manyWidget';
import { SelectionWidget } from './selectionWidget';
import { TextWidget } from './textWidget';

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
