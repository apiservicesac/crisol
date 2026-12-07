import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { RouterLink } from '@angular/router';
import { TranslocoPipe } from '@jsverse/transloco';
import { injectQuery } from '@tanstack/angular-query';
import { ErrorDescriber } from '../../core/api/errorDescriber';
import { MailApi } from '../../core/api/mailApi';
import type { ActivityState } from '../../core/api/types/threadData';
import { Button } from '../../design/button/button';
import { EmptyState } from '../../design/emptyState/emptyState';
import { Icon } from '../../design/icon/icon';
import type { IconName } from '../../design/icon/iconSet';
import { Skeleton } from '../../design/skeleton/skeleton';
import { ToastStore } from '../../design/toast/toastStore';
import { AppShell } from '../../shell/appShell';
import { RecordLinks } from '../../shell/router/recordLinks';
import { daysUntil, deadlineLabel } from '../../views/chatter/activityDeadline';
import { activityIcon } from '../../views/chatter/activityIcon';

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
  private readonly toastStore = inject(ToastStore);
  private readonly errorDescriber = inject(ErrorDescriber);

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
    return activityIcon(fontAwesome);
  }

  protected deadline(date: string): { key: string; count: number } {
    return deadlineLabel(daysUntil(date, new Date()));
  }

  protected recordUrl(model: string, recordId: number): string | null {
    return this.recordLinks.url(model, recordId);
  }

  protected async markDone(activityId: number): Promise<void> {
    try {
      await this.mailApi.markActivityDone(activityId, '');
    } catch (error) {
      this.toastStore.show('danger', this.errorDescriber.describe(error));
    }
  }
}
