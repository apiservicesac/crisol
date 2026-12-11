import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { RouterLink } from '@angular/router';
import { TranslocoPipe } from '@jsverse/transloco';
import { injectQuery } from '@tanstack/angular-query';
import { MailApi } from '../api/mailApi';
import { MenuStore } from '../../../core/menus/menuStore';
import { AppTile } from '../../../design/appTile/appTile';
import { NavEntry } from '../../../design/navEntry/navEntry';
import { Popover } from '../../../design/popover/popover';

@Component({
  selector: 'crisol-activity-menu',
  imports: [AppTile, NavEntry, Popover, RouterLink, TranslocoPipe],
  templateUrl: './activityMenu.html',
  host: { class: 'contents' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ActivityMenu {
  private readonly mailApi = inject(MailApi);
  protected readonly menuStore = inject(MenuStore);
  protected readonly open = signal(false);
  protected readonly groups = injectQuery(() => this.mailApi.activityGroupsQuery());
  protected readonly pending = computed(() =>
    (this.groups.data() ?? []).reduce((total, group) => total + group.overdue + group.today, 0),
  );
}
