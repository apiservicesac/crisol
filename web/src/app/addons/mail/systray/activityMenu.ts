import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { RouterLink } from '@angular/router';
import { TranslocoPipe } from '@jsverse/transloco';
import { injectQuery } from '@tanstack/angular-query';
import { MailApi } from '../api/mailApi';
import { Icon } from '../../../design/icon/icon';

/**
 * The systray's activity menu, as Odoo's: the user's open activities by model with how many are overdue, due today
 * and planned, the overdue and today ones counted on the icon. A model opens My Activities on it. Hidden without
 * `mail`.
 */
@Component({
  selector: 'crisol-activity-menu',
  imports: [Icon, RouterLink, TranslocoPipe],
  templateUrl: './activityMenu.html',
  host: { class: 'contents' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ActivityMenu {
  private readonly mailApi = inject(MailApi);
  protected readonly open = signal(false);
  protected readonly groups = injectQuery(() => this.mailApi.activityGroupsQuery());
  /** Odoo's counter: the activities overdue or due today. */
  protected readonly pending = computed(() =>
    (this.groups.data() ?? []).reduce((total, group) => total + group.overdue + group.today, 0),
  );
}
