import { ChangeDetectionStrategy, Component, computed, inject, input, signal } from '@angular/core';
import { ActionContext } from '../../core/actions/actionContext';
import { TranslocoPipe, TranslocoService } from '@jsverse/transloco';
import { injectQuery } from '@tanstack/angular-query';
import { MailApi } from '../../core/api/mailApi';
import { LocaleStore } from '../../core/i18n/localeStore';
import { Button } from '../../design/button/button';
import { Icon } from '../../design/icon/icon';
import { Skeleton } from '../../design/skeleton/skeleton';
import type { ResolvedStackEntry } from '../../core/router/resolvedStackEntry';
import { ActionRunner } from '../../core/actions/actionRunner';
import { AttachmentsButton } from './attachmentsButton';
import { ChatterComposer } from './chatterComposer';
import { groupByDay } from './chatterDay';
import { FollowersMenu } from './followersMenu';
import { ThreadActivityItem } from './threadActivityItem';
import { ThreadMessageItem } from './threadMessageItem';

export type ComposerKind = 'message' | 'note';

/**
 * Odoo 19's chatter. On a record of a model that inherits `mail.thread` (the `mail` module): Send message, Log note
 * and Activities, the attachments' paperclip, the followers and Follow, the planned activities and the messages with
 * their tracked changes, refreshed by polling (`MailApi`).
 */
@Component({
  selector: 'crisol-chatter-panel',
  imports: [
    AttachmentsButton,
    Button,
    ChatterComposer,
    FollowersMenu,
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
  protected readonly messageDays = computed(() =>
    groupByDay(this.thread.data()?.messages ?? [], (date) => this.dayLabel(date)),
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
      context: new ActionContext().withDefaults({ res_model: this.model(), res_id: recordId }).values,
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
