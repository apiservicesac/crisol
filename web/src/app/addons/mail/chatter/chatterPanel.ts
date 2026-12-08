import { ChangeDetectionStrategy, Component, computed, inject, input, signal } from '@angular/core';
import { DateTimeFormatter } from '../../../core/format/dateTimeFormatter';
import { ActionContext } from '../../../core/actions/actionContext';
import { TranslocoPipe, TranslocoService } from '@jsverse/transloco';
import { injectQuery } from '@tanstack/angular-query';
import { MailApi } from '../api/mailApi';
import { Button } from '../../../design/button/button';
import { Icon } from '../../../design/icon/icon';
import { Skeleton } from '../../../design/skeleton/skeleton';
import type { ResolvedStackEntry } from '../../../core/router/resolvedStackEntry';
import { ActionService } from '../../../core/actions/actionService';
import { AttachmentsButton } from './attachmentsButton';
import { ChatterComposer } from './chatterComposer';
import { ChatterDays } from './chatterDays';
import { FollowersMenu } from './followersMenu';
import { ThreadActivityItem } from './threadActivityItem';
import { ThreadMessageItem } from './threadMessageItem';
import { ScreenLoads } from '../../../views/shared/screenLoads';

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
  private readonly actionService = inject(ActionService);
  private readonly dates = inject(DateTimeFormatter);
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

  constructor() {
    ScreenLoads.holdWhile(computed(() => this.thread.isLoading()));
  }
  protected readonly messageDays = computed(() =>
    ChatterDays.groupByDay(this.thread.data()?.messages ?? [], (date) => this.dates.relativeDay(date)),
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
    await this.actionService.openFormDialog({
      model: ChatterPanel.activityModel,
      resId: null,
      title: this.transloco.translate('mail.scheduleActivity'),
      context: new ActionContext().withDefaults({ res_model: this.model(), res_id: recordId }).values,
      viewXmlId: ChatterPanel.activityForm,
    });
    await this.mailApi.refresh();
  }

  protected async editActivity(activityId: number): Promise<void> {
    await this.actionService.openFormDialog({
      model: ChatterPanel.activityModel,
      resId: activityId,
      title: this.transloco.translate('mail.scheduleActivity'),
      context: {},
      viewXmlId: ChatterPanel.activityForm,
    });
    await this.mailApi.refresh();
  }
}
