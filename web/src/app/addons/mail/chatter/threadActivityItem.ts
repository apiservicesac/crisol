import { ChangeDetectionStrategy, Component, computed, inject, input, output, signal } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { ErrorReporter } from '../../../core/feedback/errorReporter';
import { MailApi } from '../api/mailApi';
import type { ActivityState, ThreadActivity } from '../api/threadData';
import { Button } from '../../../design/button/button';
import { Icon } from '../../../design/icon/icon';
import type { IconName } from '../../../design/icon/iconSet';
import { Input } from '../../../design/input/input';
import { ActivityDeadline } from './activityDeadline';
import { ActivityIcon } from './activityIcon';

/**
 * A planned activity of the chatter, as Odoo's: its deadline (Today, 3 days overdue, Due in 2 days) in the color of
 * its state, type, summary, assignee and note, with Mark Done (and its feedback), Edit and Cancel.
 */
@Component({
  selector: 'crisol-thread-activity-item',
  imports: [Button, Icon, Input, TranslocoPipe],
  templateUrl: './threadActivityItem.html',
  host: { class: 'grid grid-cols-[32px_minmax(0,1fr)] gap-x-2.5 px-1.5 py-2' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ThreadActivityItem {
  private static readonly tones: Record<ActivityState, string> = {
    overdue: 'bg-danger-soft text-danger',
    today: 'bg-warning-soft text-warning',
    planned: 'bg-warning-soft text-warning',
    done: 'bg-sunken text-muted',
  };
  private static readonly dueTexts: Record<ActivityState, string> = {
    overdue: 'text-danger',
    today: 'text-warning',
    planned: 'text-ink',
    done: 'text-muted',
  };

  private readonly mailApi = inject(MailApi);
  private readonly errorReporter = inject(ErrorReporter);

  readonly activity = input.required<ThreadActivity>();
  readonly canWrite = input(false);
  /** Edit: the parent opens the activity's form in a dialog. */
  readonly edit = output<number>();

  protected readonly feedbackOpen = signal(false);
  /** The summary, left out when it only repeats the activity's type ("Call" for a Call). */
  protected readonly shownSummary = computed(() => {
    const summary = this.activity().summary;
    const activityType = this.activity().activity_type;
    return summary && (!activityType || summary.trim() !== activityType[1].trim()) ? summary : null;
  });
  protected readonly busy = signal(false);
  protected readonly icon = computed<IconName>(() => ActivityIcon.activityIcon(this.activity().icon));
  protected readonly toneClasses = computed(() => ThreadActivityItem.tones[this.activity().state]);
  protected readonly dueTextClass = computed(() => ThreadActivityItem.dueTexts[this.activity().state]);
  protected readonly deadline = computed(() =>
    ActivityDeadline.deadlineLabel(ActivityDeadline.daysUntil(this.activity().date_deadline, new Date())),
  );

  protected async markDone(feedback: string): Promise<void> {
    if (
      await this.errorReporter.attempt(() => this.mailApi.markActivityDone(this.activity().id, feedback), this.busy)
    ) {
      this.feedbackOpen.set(false);
    }
  }

  protected async cancel(): Promise<void> {
    await this.errorReporter.attempt(() => this.mailApi.cancelActivity(this.activity().id));
  }
}
