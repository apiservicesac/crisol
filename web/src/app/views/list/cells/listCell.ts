import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { FieldWidgetName } from '../../../core/registry/fieldWidgetName';
import { ContentUrls } from '../../../core/api/contentUrls';
import { ServerJson } from '../../../core/api/serverJson';
import type { ServerRecord } from '../../../core/api/types/serverRecord';
import { FieldFormatter } from '../../../core/format/fieldFormatter';
import { Avatar } from '../../../design/avatar/avatar';
import { Badge } from '../../../design/badge/badge';
import { Checkbox } from '../../../design/checkbox/checkbox';
import { ColorDot } from '../../../design/colorDot/colorDot';
import { PriorityStars } from '../../../design/priorityStars/priorityStars';
import { DecorationTone } from '../../shared/decorationTone';
import { RowHandle } from './rowHandle';
import { RelatedTags } from '../../shared/relatedTags';
import { BooleanCell } from './booleanCell';
import type { ListColumn } from '../listColumn';
import { CompanyRecord } from '../../shared/companyRecord';

type CellPresentation =
  'avatar' | 'checkbox' | 'editableCheckbox' | 'toggle' | 'color' | 'priority' | 'badge' | 'tags' | 'handle' | 'text';

@Component({
  selector: 'td[crisol-list-cell]',
  imports: [Avatar, Badge, BooleanCell, Checkbox, ColorDot, PriorityStars, RelatedTags, RowHandle],
  template: `
    @switch (presentation()) {
      @case ('handle') {
        <crisol-row-handle />
      }
      @case ('avatar') {
        <span class="flex min-w-0 items-center gap-2.5">
          <crisol-avatar size="md" [name]="text()" [src]="imageUrl()" [company]="company()" />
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
    class: 'h-row overflow-hidden border-b border-line text-ellipsis whitespace-nowrap',
    '[class.text-right]': 'column().numeric && !column().handle',
    '[class.px-2.5]': '!column().handle',
    '[class.tabular-nums]': 'column().numeric',
    '[class.text-muted]': 'secondary()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ListCell {
  private static readonly avatarField = 'image_128';

  private readonly formatter = inject(FieldFormatter);
  private readonly contentUrls = inject(ContentUrls);
  readonly column = input.required<ListColumn>();
  readonly record = input.required<ServerRecord>();
  readonly first = input(false);
  protected readonly secondary = computed(
    () => !this.first() && ['char', 'text'].includes(this.column().field.type) && this.column().widget === null,
  );
  protected readonly value = computed(() => this.record()[this.column().name]);
  protected readonly company = computed(() => CompanyRecord.is(this.record()));
  protected readonly badgeTone = computed(() => DecorationTone.of(this.column().node, this.record()));
  protected readonly text = computed(() =>
    this.formatter.format(this.value(), this.column().presentation, this.record()),
  );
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
    if (column.handle) {
      return 'handle';
    }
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
