import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { RouterLink } from '@angular/router';
import { TranslocoPipe } from '@jsverse/transloco';
import { injectQuery } from '@tanstack/angular-query';
import { ErrorReporter } from '../../../core/feedback/errorReporter';
import { MailApi } from '../api/mailApi';
import type { ActivityState } from '../api/threadData';
import { Button } from '../../../design/button/button';
import { EmptyState } from '../../../design/emptyState/emptyState';
import { Icon } from '../../../design/icon/icon';
import type { IconName } from '../../../design/icon/iconSet';
import { Skeleton } from '../../../design/skeleton/skeleton';
import { AppShell } from '../../../shell/appShell';
import { RecordLinks } from '../../../core/router/recordLinks';
import { ActivityDeadline } from '../chatter/activityDeadline';
import { ActivityIcon } from '../chatter/activityIcon';

/**
 * My Activities (`/crisol/my-activities[?model=res.partner]`): the user's open activities by model, as the systray's
 * activity menu opens them, each linked to its record with Mark Done.
 */
@Component({
  selector: 'crisol-my-activities-page',
  imports: [AppShell, Button, EmptyState, Icon, RouterLink, Skeleton, TranslocoPipe],
  templateUrl: './myActivitiesPage.html',
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class MyActivitiesPage {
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
  private readonly recordLinks = inject(RecordLinks);
  private readonly errorReporter = inject(ErrorReporter);

  /** The `model` query parameter: only that model's activities. */
  readonly model = input<string>();

  protected readonly groups = injectQuery(() => this.mailApi.activityGroupsQuery());
  protected readonly shownGroups = computed(() => {
    const model = this.model();
    return (this.groups.data() ?? []).filter((group) => !model || group.model === model);
  });

  protected tone(state: ActivityState): string {
    return MyActivitiesPage.tones[state];
  }

  protected dueText(state: ActivityState): string {
    return MyActivitiesPage.dueTexts[state];
  }

  protected icon(fontAwesome: string | false): IconName {
    return ActivityIcon.activityIcon(fontAwesome);
  }

  protected deadline(date: string): { key: string; count: number } {
    return ActivityDeadline.deadlineLabel(ActivityDeadline.daysUntil(date, new Date()));
  }

  protected recordUrl(model: string, recordId: number): string | null {
    return this.recordLinks.url(model, recordId);
  }

  protected async markDone(activityId: number): Promise<void> {
    await this.errorReporter.attempt(() => this.mailApi.markActivityDone(activityId, ''));
  }
}
