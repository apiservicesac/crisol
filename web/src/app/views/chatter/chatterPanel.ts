import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { TranslocoPipe, TranslocoService } from '@jsverse/transloco';
import { injectQuery } from '@tanstack/angular-query';
import { RecordApi } from '../../core/api/recordApi';
import { LocaleStore } from '../../core/i18n/localeStore';
import { Button } from '../../design/button/button';
import { Skeleton } from '../../design/skeleton/skeleton';
import { Tooltip } from '../../design/tooltip/tooltip';
import type { ResolvedStackEntry } from '../../shell/router/resolvedStackEntry';
import { AttachmentsButton } from './attachmentsButton';
import { groupHistoryByDay } from './historyDay';
import { HistoryEntryItem } from './historyEntryItem';

/**
 * The record's history from the audit trail, under Odoo's chatter header with the attachments' paperclip. Messages,
 * notes and activities come later.
 */
@Component({
  selector: 'crisol-chatter-panel',
  imports: [AttachmentsButton, Button, HistoryEntryItem, Skeleton, Tooltip, TranslocoPipe],
  template: `
    <div class="mb-3 flex flex-wrap items-center gap-1.5">
      <button crisol-button type="button" variant="primary" disabled [crisolTooltip]="'common.comingSoon' | transloco">
        {{ 'chatter.sendMessage' | transloco }}
      </button>
      <button crisol-button type="button" variant="soft" disabled [crisolTooltip]="'common.comingSoon' | transloco">
        {{ 'chatter.logNote' | transloco }}
      </button>
      <button crisol-button type="button" variant="soft" disabled [crisolTooltip]="'common.comingSoon' | transloco">
        {{ 'chatter.activity' | transloco }}
      </button>
      @if (recordId(); as id) {
        <span class="ml-auto">
          <crisol-attachments-button [trail]="trail()" [model]="model()" [recordId]="id" />
        </span>
      }
    </div>
    @if (recordId() === null) {
      <p class="py-6 text-center text-muted">{{ 'chatter.newRecord' | transloco }}</p>
    } @else if (history.isPending()) {
      @for (placeholder of [1, 2, 3]; track placeholder) {
        <div class="grid grid-cols-[32px_minmax(0,1fr)] gap-2.5 py-2">
          <crisol-skeleton class="size-8 rounded-lg" />
          <div class="flex flex-col gap-1.5">
            <crisol-skeleton class="h-3.5 w-1/3" /><crisol-skeleton class="h-3.5 w-2/3" />
          </div>
        </div>
      }
    } @else if (days().length === 0) {
      <p class="py-6 text-center text-muted">{{ 'chatter.empty' | transloco }}</p>
    } @else {
      <ol [attr.aria-label]="'chatter.history' | transloco">
        @for (day of days(); track day.key) {
          <li>
            <p
              class="my-2.5 flex items-center gap-2.5 text-xs text-subtle before:h-px before:flex-1 before:bg-line after:h-px after:flex-1 after:bg-line"
            >
              {{ day.label }}
            </p>
            <ol>
              @for (entry of day.entries; track entry.id) {
                <li><crisol-history-entry-item [entry]="entry" /></li>
              }
            </ol>
          </li>
        }
      </ol>
    }
  `,
  host: { class: 'flex flex-col' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ChatterPanel {
  private readonly recordApi = inject(RecordApi);
  private readonly localeStore = inject(LocaleStore);
  private readonly transloco = inject(TranslocoService);
  /** The breadcrumb stack of the form, under which the attachments open. */
  readonly trail = input.required<ResolvedStackEntry[]>();
  readonly model = input.required<string>();
  readonly recordId = input.required<number | null>();

  protected readonly history = injectQuery(() => ({
    ...this.recordApi.historyQuery(this.model(), this.recordId() ?? 0),
    enabled: this.recordId() !== null,
  }));
  protected readonly days = computed(() =>
    groupHistoryByDay(this.history.isError() ? [] : (this.history.data() ?? []), (date) => this.dayLabel(date)),
  );

  private dayLabel(date: Date): string {
    const today = new Date();
    const yesterday = new Date(today.getFullYear(), today.getMonth(), today.getDate() - 1);
    if (date.toDateString() === today.toDateString()) {
      return this.transloco.translate('chatter.today');
    }
    if (date.toDateString() === yesterday.toDateString()) {
      return this.transloco.translate('chatter.yesterday');
    }
    return date.toLocaleDateString(this.localeStore.localeTag(), { day: 'numeric', month: 'short', year: 'numeric' });
  }
}
