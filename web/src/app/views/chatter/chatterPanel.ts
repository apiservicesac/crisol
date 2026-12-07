import { ChangeDetectionStrategy, Component, computed, inject, input, signal } from '@angular/core';
import { TranslocoPipe, TranslocoService } from '@jsverse/transloco';
import { injectQuery } from '@tanstack/angular-query';
import { ApiError } from '../../core/api/apiError';
import { MailApi } from '../../core/api/mailApi';
import { RecordApi } from '../../core/api/recordApi';
import { LocaleStore } from '../../core/i18n/localeStore';
import { Button } from '../../design/button/button';
import { Icon } from '../../design/icon/icon';
import { Skeleton } from '../../design/skeleton/skeleton';
import type { ResolvedStackEntry } from '../../shell/router/resolvedStackEntry';
import { ActionRunner } from '../dialogs/actionRunner';
import { AttachmentsButton } from './attachmentsButton';
import { ChatterComposer } from './chatterComposer';
import { groupByDay } from './chatterDay';
import { FollowersMenu } from './followersMenu';
import { HistoryEntryItem } from './historyEntryItem';
import { ThreadActivityItem } from './threadActivityItem';
import { ThreadMessageItem } from './threadMessageItem';

export type ComposerKind = 'message' | 'note';

/**
 * Odoo 19's chatter. On a record of a model that inherits `mail.thread` (the `mail` module): Send message, Log note
 * and Activities, the attachments' paperclip, the followers and Follow, the planned activities and the messages with
 * their tracked changes, refreshed by polling (`MailApi`). On any other model: the record's history from the audit
 * trail under the same header.
 */
@Component({
  selector: 'crisol-chatter-panel',
  imports: [
    AttachmentsButton,
    Button,
    ChatterComposer,
    FollowersMenu,
    HistoryEntryItem,
    Icon,
    Skeleton,
    ThreadActivityItem,
    ThreadMessageItem,
    TranslocoPipe,
  ],
  templateUrl: './chatterPanel.html',
  host: { class: 'flex flex-col' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ChatterPanel {
  static readonly activityModel = 'mail.activity';
  static readonly activityForm = 'mail.mail_activity_view_form_popup';

  private readonly recordApi = inject(RecordApi);
  private readonly mailApi = inject(MailApi);
  private readonly actionRunner = inject(ActionRunner);
  private readonly localeStore = inject(LocaleStore);
  private readonly transloco = inject(TranslocoService);
  /** The breadcrumb stack of the form, under which the attachments open. */
  readonly trail = input.required<ResolvedStackEntry[]>();
  readonly model = input.required<string>();
  readonly recordId = input.required<number | null>();

  protected readonly composer = signal<ComposerKind | null>(null);
  protected readonly activitiesOpen = signal(true);

  protected readonly thread = injectQuery(() => ({
    ...this.mailApi.threadQuery(this.model(), this.recordId() ?? 0),
    enabled: this.recordId() !== null,
  }));
  /** Models without `mail.thread` answer 404 for `mail_thread_data`: they show their history. */
  protected readonly historyMode = computed(() => {
    const error = this.thread.error();
    return error instanceof ApiError && error.isNotFound;
  });
  /** The mail buttons show until the record proves to have no chatter; a new record keeps them disabled. */
  protected readonly mailMode = computed(() => !this.historyMode());
  protected readonly history = injectQuery(() => ({
    ...this.recordApi.historyQuery(this.model(), this.recordId() ?? 0),
    enabled: this.recordId() !== null && this.historyMode(),
  }));
  protected readonly messageDays = computed(() =>
    groupByDay(this.thread.data()?.messages ?? [], (date) => this.dayLabel(date)),
  );
  protected readonly historyDays = computed(() =>
    groupByDay(this.history.isError() ? [] : (this.history.data() ?? []), (date) => this.dayLabel(date)),
  );

  protected toggleComposer(kind: ComposerKind): void {
    this.composer.set(this.composer() === kind ? null : kind);
  }

  /** Activities: Odoo's planning dialog, a new `mail.activity` of the record in its popup form. */
  protected async scheduleActivity(): Promise<void> {
    const recordId = this.recordId();
    if (recordId === null) {
      return;
    }
    await this.actionRunner.openFormDialog({
      model: ChatterPanel.activityModel,
      resId: null,
      title: this.transloco.translate('mail.scheduleActivity'),
      context: { default_res_model: this.model(), default_res_id: recordId },
      viewXmlId: ChatterPanel.activityForm,
    });
    await this.mailApi.refresh();
  }

  protected async editActivity(activityId: number): Promise<void> {
    await this.actionRunner.openFormDialog({
      model: ChatterPanel.activityModel,
      resId: activityId,
      title: this.transloco.translate('mail.scheduleActivity'),
      context: {},
      viewXmlId: ChatterPanel.activityForm,
    });
    await this.mailApi.refresh();
  }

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
