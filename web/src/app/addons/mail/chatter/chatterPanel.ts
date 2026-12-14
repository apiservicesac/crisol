import { ChangeDetectionStrategy, Component, computed, effect, inject, input, signal } from '@angular/core';
import { DateTimeFormatter } from '../../../core/format/dateTimeFormatter';
import { ActionContext } from '../../../core/actions/actionContext';
import { TranslocoPipe, TranslocoService } from '@jsverse/transloco';
import { injectQuery } from '@tanstack/angular-query';
import { MailApi } from '../api/mailApi';
import { MailBusEvents } from '../api/mailBusEvents';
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
import { ScheduledMessageItem } from './scheduledMessageItem';
import { ThreadMessageItem } from './threadMessageItem';
import { ScreenLoads } from '../../../views/shared/screenLoads';

export type ComposerKind = 'message' | 'note';

@Component({
  selector: 'crisol-chatter-panel',
  imports: [
    AttachmentsButton,
    Button,
    ChatterComposer,
    FollowersMenu,
    Icon,
    ScheduledMessageItem,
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
  static readonly scheduleModel = 'mail.activity.schedule';
  static readonly scheduleForm = 'mail.mail_activity_schedule_view_form';

  private readonly mailApi = inject(MailApi);
  private readonly busEvents = inject(MailBusEvents);
  private readonly actionService = inject(ActionService);
  private readonly dates = inject(DateTimeFormatter);
  private readonly transloco = inject(TranslocoService);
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
    effect((onCleanup) => {
      const recordId = this.recordId();
      if (recordId !== null) {
        onCleanup(this.busEvents.watchRecord(this.model(), recordId));
      }
    });
  }
  protected readonly messageDays = computed(() =>
    ChatterDays.groupByDay(this.thread.data()?.messages ?? [], (date) => this.dates.relativeDay(date)),
  );

  protected toggleComposer(kind: ComposerKind): void {
    this.composer.set(this.composer() === kind ? null : kind);
  }

  protected async scheduleActivity(): Promise<void> {
    const recordId = this.recordId();
    if (recordId === null) {
      return;
    }
    await this.actionService.openFormDialog({
      model: ChatterPanel.scheduleModel,
      resId: null,
      title: this.transloco.translate('mail.scheduleActivity'),
      context: new ActionContext().withDefaults({ res_model: this.model(), res_ids: JSON.stringify([recordId]) })
        .values,
      viewXmlId: ChatterPanel.scheduleForm,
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
