import { ChangeDetectionStrategy, Component, computed, inject, input, output, signal } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { ErrorDescriber } from '../../core/api/errorDescriber';
import { MailApi } from '../../core/api/mailApi';
import type { ActivityState, ThreadActivity } from '../../core/api/types/threadData';
import { Button } from '../../design/button/button';
import { Icon } from '../../design/icon/icon';
import type { IconName } from '../../design/icon/iconSet';
import { Input } from '../../design/input/input';
import { ToastStore } from '../../core/feedback/toastStore';
import { daysUntil, deadlineLabel } from './activityDeadline';
import { activityIcon } from './activityIcon';

/**
 * A planned activity of the chatter, as Odoo's: its deadline (Today, 3 days overdue, Due in 2 days) in the color of
 * its state, type, summary, assignee and note, with Mark Done (and its feedback), Edit and Cancel.
 */
@Component({
  selector: 'crisol-thread-activity-item',
  imports: [Button, Icon, Input, TranslocoPipe],
  templateUrl: './threadActivityItem.html',
  host: { class: 'grid grid-cols-[32px_minmax(0,1fr)] gap-2.5 py-2' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ThreadActivityItem {
  private static readonly tones: Record<ActivityState, string> = {
    overdue: 'bg-danger-soft text-danger',
    today: 'bg-warning-soft text-warning',
    planned: 'bg-success-soft text-success',
    done: 'bg-sunken text-muted',
  };
  private static readonly dueTexts: Record<ActivityState, string> = {
    overdue: 'text-danger',
    today: 'text-warning',
    planned: 'text-success',
    done: 'text-muted',
  };

  private readonly mailApi = inject(MailApi);
  private readonly toastStore = inject(ToastStore);
  private readonly errorDescriber = inject(ErrorDescriber);

  readonly activity = input.required<ThreadActivity>();
  readonly canWrite = input(false);
  /** Edit: the parent opens the activity's form in a dialog. */
  readonly edit = output<number>();

  protected readonly feedbackOpen = signal(false);
  protected readonly busy = signal(false);
  protected readonly icon = computed<IconName>(() => activityIcon(this.activity().icon));
  protected readonly toneClasses = computed(() => ThreadActivityItem.tones[this.activity().state]);
  protected readonly dueTextClass = computed(() => ThreadActivityItem.dueTexts[this.activity().state]);
  protected readonly deadline = computed(() => deadlineLabel(daysUntil(this.activity().date_deadline, new Date())));

  protected async markDone(feedback: string): Promise<void> {
    this.busy.set(true);
    try {
      await this.mailApi.markActivityDone(this.activity().id, feedback);
      this.feedbackOpen.set(false);
    } catch (error) {
      this.toastStore.show('danger', this.errorDescriber.describe(error));
    } finally {
      this.busy.set(false);
    }
  }

  protected async cancel(): Promise<void> {
    try {
      await this.mailApi.cancelActivity(this.activity().id);
    } catch (error) {
      this.toastStore.show('danger', this.errorDescriber.describe(error));
    }
  }
}
