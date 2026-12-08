import { ChangeDetectionStrategy, Component, computed, inject, input, output } from '@angular/core';
import { ExpressionEvaluator } from '../../../core/arch/expressions/expressionEvaluator';
import type { ServerRecord } from '../../../core/api/types/recordValues';
import { ContentUrls } from '../../../core/api/contentUrls';
import { FieldFormatter } from '../../../core/format/fieldFormatter';
import { Avatar } from '../../../design/avatar/avatar';
import { Badge } from '../../../design/badge/badge';
import { FieldWidgetName } from '../../../core/registry/fieldWidgetName';
import type { ListColumn } from '../listColumn';

/**
 * Phone row of a list: the portrait when the arch has an image, name, the first `widget="badge"` column as a badge
 * and up to two lines of the other columns.
 */
@Component({
  selector: 'crisol-mobile-record-row',
  imports: [Avatar, Badge],
  template: `
    <button
      type="button"
      class="grid w-full items-center gap-x-3 gap-y-0.5 p-3 text-left"
      [class]="imageUrl() ? 'grid-cols-[52px_minmax(0,1fr)_auto]' : 'grid-cols-[minmax(0,1fr)_auto]'"
      (click)="opened.emit()"
    >
      @if (imageUrl(); as url) {
        <crisol-avatar class="row-span-3" size="portraitSmall" [name]="title()" [src]="url" />
      }
      <b class="truncate font-semibold">{{ title() }}</b>
      <span>
        @if (badge(); as badgeText) {
          <crisol-badge>{{ badgeText }}</crisol-badge>
        }
      </span>
      @for (line of lines(); track $index) {
        <span class="col-span-2 truncate text-sm text-muted">{{ line }}</span>
      }
    </button>
  `,
  host: { class: 'block border-b border-line bg-surface', '[class.opacity-60]': 'muted()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class MobileRecordRow {
  private readonly formatter = inject(FieldFormatter);
  private readonly contentUrls = inject(ContentUrls);
  readonly record = input.required<ServerRecord>();
  readonly columns = input.required<ListColumn[]>();
  /** The list arch's `decoration-muted`, as the desktop row reads it. */
  readonly mutedWhen = input<string | undefined>(undefined);
  protected readonly muted = computed(() => ExpressionEvaluator.evaluateModifier(this.mutedWhen(), this.record()));
  readonly opened = output();

  private readonly texts = computed(() =>
    this.columns().map((column) => ({
      column,
      text: this.formatter.format(this.record()[column.name], column.presentation, this.record()),
    })),
  );
  protected readonly imageUrl = computed(() => {
    const first = this.columns()[0];
    return first ? this.contentUrls.recordImage(first.model, this.record(), first.imageField) : null;
  });
  protected readonly title = computed(() => this.texts()[0]?.text || `#${this.record().id}`);
  protected readonly badge = computed(
    () => this.texts().find((entry) => MobileRecordRow.isBadge(entry.column) && entry.text)?.text ?? null,
  );
  protected readonly lines = computed(() => {
    const rest = this.texts()
      .slice(1)
      .filter((entry) => !MobileRecordRow.isBadge(entry.column) && entry.text !== '')
      .map((entry) => entry.text);
    return [rest[0], rest.slice(1, 3).join(' · ')].filter((line): line is string => Boolean(line));
  });

  private static isBadge(column: ListColumn): boolean {
    return column.widget === FieldWidgetName.Badge;
  }
}
