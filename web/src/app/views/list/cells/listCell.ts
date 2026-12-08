import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { FieldWidgetName } from '../../../core/registry/fieldWidgetName';
import { ContentUrls } from '../../../core/api/contentUrls';
import { ServerJson } from '../../../core/api/serverJson';
import type { ServerRecord } from '../../../core/api/types/recordValues';
import { FieldFormatter } from '../../../core/format/fieldFormatter';
import { Avatar } from '../../../design/avatar/avatar';
import { Badge } from '../../../design/badge/badge';
import { Checkbox } from '../../../design/checkbox/checkbox';
import { ColorDot } from '../../../design/colorDot/colorDot';
import { PriorityStars } from '../../../design/priorityStars/priorityStars';
import { DecorationTone } from '../../shared/decorationTone';
import { RelatedTags } from '../../shared/relatedTags';
import { BooleanCell } from './booleanCell';
import type { ListColumn } from '../listColumn';

/** How a cell shows its value, from the column's field type and the arch's `widget`. */
type CellPresentation =
  'avatar' | 'checkbox' | 'editableCheckbox' | 'toggle' | 'color' | 'priority' | 'badge' | 'tags' | 'text';

/**
 * One cell, as Odoo's list renders it: the column carrying the arch's image and a `many2one_avatar` get an avatar
 * (initials while the image is empty); booleans a checkbox, read-only or, in an editable list, saving at once
 * (`boolean_toggle` a switch that saves at once); `color_picker` the color's dot; `widget="badge"` a badge; `many2many_tags` the tags in their colors; the rest
 * formatted text. A model without image has no avatar.
 */
@Component({
  selector: 'td[crisol-list-cell]',
  imports: [Avatar, Badge, BooleanCell, Checkbox, ColorDot, PriorityStars, RelatedTags],
  template: `
    @switch (presentation()) {
      @case ('avatar') {
        <span class="flex min-w-0 items-center gap-2.5">
          <crisol-avatar size="md" [name]="text()" [src]="imageUrl()" />
          <span class="truncate">{{ text() }}</span>
        </span>
      }
      @case ('checkbox') {
        <crisol-checkbox [checked]="value() === true" [readonly]="true" [label]="column().label" />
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
      @case ('priority') {
        <crisol-priority-stars [labels]="priorityLabels()" [level]="priorityLevel()" [readonly]="true" />
      }
      @case ('badge') {
        <crisol-badge [tone]="badgeTone()">{{ text() }}</crisol-badge>
      }
      @case ('tags') {
        <crisol-related-tags
          [singleLine]="true"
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
    class: 'h-row overflow-hidden border-b border-line px-2.5 text-ellipsis whitespace-nowrap',
    '[class.text-right]': 'column().numeric',
    '[class.tabular-nums]': 'column().numeric',
    '[class.text-muted]': 'secondary()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ListCell {
  /** The image a `many2one_avatar` shows of the linked record. */
  private static readonly avatarField = 'image_128';

  private readonly formatter = inject(FieldFormatter);
  private readonly contentUrls = inject(ContentUrls);
  readonly column = input.required<ListColumn>();
  readonly record = input.required<ServerRecord>();
  /** The first column reads in ink; the texts of the others in grey. */
  readonly first = input(false);
  protected readonly secondary = computed(
    () => !this.first() && ['char', 'text'].includes(this.column().field.type) && this.column().widget === null,
  );
  protected readonly value = computed(() => this.record()[this.column().name]);
  /** The badge's tone from the column's `decoration-*`. */
  protected readonly badgeTone = computed(() => DecorationTone.of(this.column().node, this.record()));
  protected readonly text = computed(() =>
    this.formatter.format(this.value(), this.column().presentation, this.record()),
  );
  /** `widget="priority"`: a star per selection value above the first, filled up to the record's. */
  protected readonly priorityLabels = computed(() =>
    (this.column().field.selection ?? []).slice(1).map(([, label]) => label),
  );
  protected readonly priorityLevel = computed(() =>
    Math.max(
      (this.column().field.selection ?? []).findIndex(([value]) => value === this.value()),
      0,
    ),
  );
  protected readonly colorIndex = computed(() => Number(this.value() ?? 0) || 0);
  protected readonly tagIds = computed(() => ServerJson.relationIds(this.value()));
  protected readonly presentation = computed<CellPresentation>(() => {
    const column = this.column();
    const hasAvatar = column.imageField !== null || column.widget === FieldWidgetName.Many2oneAvatar;
    if (hasAvatar && this.text()) {
      return 'avatar';
    }
    if (column.field.type === 'boolean') {
      if (column.widget === FieldWidgetName.BooleanToggle) {
        return 'toggle';
      }
      return column.editable ? 'editableCheckbox' : 'checkbox';
    }
    if (column.widget === FieldWidgetName.ColorPicker) {
      return 'color';
    }
    if (column.widget === FieldWidgetName.Priority) {
      return 'priority';
    }
    if (column.widget === FieldWidgetName.Many2manyTags && column.field.type === 'many2many') {
      return 'tags';
    }
    return column.widget === FieldWidgetName.Badge && this.text() ? 'badge' : 'text';
  });
  protected readonly imageUrl = computed(() => {
    const column = this.column();
    const value = this.record()[column.name];
    if (column.widget === FieldWidgetName.Many2oneAvatar && column.field.relation && Array.isArray(value)) {
      return this.contentUrls.image(column.field.relation, value[0], ListCell.avatarField, 128);
    }
    return this.contentUrls.recordImage(column.model, this.record(), column.imageField);
  });
}
