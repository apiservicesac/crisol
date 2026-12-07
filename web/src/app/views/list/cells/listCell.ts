import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { ContentUrls } from '../../../core/api/contentUrls';
import { relationIds } from '../../../core/api/narrow';
import type { ServerRecord } from '../../../core/api/types/recordValues';
import { FieldFormatter } from '../../../core/format/fieldFormatter';
import { Avatar } from '../../../design/avatar/avatar';
import { Badge } from '../../../design/badge/badge';
import { Checkbox } from '../../../design/checkbox/checkbox';
import { ColorDot } from '../../../design/colorDot/colorDot';
import { RelatedTags } from '../../shared/relatedTags';
import { BooleanCell } from './booleanCell';
import type { ListColumn } from '../listColumn';

/** How a cell shows its value, from the column's field type and the arch's `widget`. */
type CellPresentation = 'avatar' | 'checkbox' | 'editableCheckbox' | 'toggle' | 'color' | 'badge' | 'tags' | 'text';

/**
 * One cell, as Odoo's list renders it: the column carrying the arch's image and a `many2one_avatar` get an avatar
 * (initials while the image is empty); booleans a checkbox, read-only or, in an editable list, saving at once
 * (`boolean_toggle` a switch that saves at once); `color_picker` the color's dot; `widget="badge"` a badge; `many2many_tags` the tags in their colors; the rest
 * formatted text. A model without image has no avatar.
 */
@Component({
  selector: 'td[crisol-list-cell]',
  imports: [Avatar, Badge, BooleanCell, Checkbox, ColorDot, RelatedTags],
  template: `
    @switch (presentation()) {
      @case ('avatar') {
        <span class="flex items-center gap-2.5 font-medium">
          <crisol-avatar size="initial" [name]="text()" [src]="imageUrl()" />
          <span class="truncate">{{ text() }}</span>
        </span>
      }
      @case ('checkbox') {
        <crisol-checkbox [checked]="value() === true" [disabled]="true" [label]="column().label" />
      }
      @case ('toggle') {
        <crisol-boolean-cell [column]="column()" [record]="record()" [readonly]="column().field.readonly ?? false" />
      }
      @case ('editableCheckbox') {
        <crisol-boolean-cell [column]="column()" [record]="record()" appearance="checkbox" />
      }
      @case ('color') {
        <crisol-color-dot [color]="colorIndex()" />
      }
      @case ('badge') {
        <crisol-badge>{{ text() }}</crisol-badge>
      }
      @case ('tags') {
        <crisol-related-tags
          class="flex-nowrap overflow-hidden"
          [relation]="column().field.relation ?? ''"
          [ids]="tagIds()"
          [colorField]="column().colorField"
        />
      }
      @default {
        {{ text() }}
      }
    }
  `,
  host: {
    class: 'h-10 max-w-70 truncate border-b border-line px-3 whitespace-nowrap',
    '[class.text-right]': 'column().numeric',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ListCell {
  static readonly many2oneAvatar = 'many2one_avatar';
  static readonly booleanToggle = 'boolean_toggle';
  static readonly colorPicker = 'color_picker';
  static readonly badge = 'badge';
  static readonly many2manyTags = 'many2many_tags';
  /** The image a `many2one_avatar` shows of the linked record. */
  private static readonly avatarField = 'image_128';

  private readonly formatter = inject(FieldFormatter);
  private readonly contentUrls = inject(ContentUrls);
  readonly column = input.required<ListColumn>();
  readonly record = input.required<ServerRecord>();
  protected readonly value = computed(() => this.record()[this.column().name]);
  protected readonly text = computed(() =>
    this.formatter.format(this.value(), this.column().field, this.column().widget, this.column().digits),
  );
  protected readonly colorIndex = computed(() => Number(this.value() ?? 0) || 0);
  protected readonly tagIds = computed(() => relationIds(this.value()));
  protected readonly presentation = computed<CellPresentation>(() => {
    const column = this.column();
    if (this.imageUrl() && this.text()) {
      return 'avatar';
    }
    if (column.field.type === 'boolean') {
      if (column.widget === ListCell.booleanToggle) {
        return 'toggle';
      }
      return column.editable ? 'editableCheckbox' : 'checkbox';
    }
    if (column.widget === ListCell.colorPicker) {
      return 'color';
    }
    if (column.widget === ListCell.many2manyTags && column.field.type === 'many2many') {
      return 'tags';
    }
    return column.widget === ListCell.badge && this.text() ? 'badge' : 'text';
  });
  protected readonly imageUrl = computed(() => {
    const column = this.column();
    const value = this.record()[column.name];
    if (column.widget === ListCell.many2oneAvatar && column.field.relation && Array.isArray(value)) {
      return this.contentUrls.image(column.field.relation, value[0], ListCell.avatarField, 128);
    }
    return this.contentUrls.recordImage(column.model, this.record(), column.imageField);
  });
}
