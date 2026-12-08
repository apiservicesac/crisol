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
  template: `
    @if (groups.isSuccess()) {
      <div class="relative">
        <button
          type="button"
          class="relative grid size-8 place-items-center rounded-md hover:bg-sunken hover:text-ink"
          [attr.aria-label]="'mail.activities' | transloco"
          [attr.title]="'mail.activities' | transloco"
          [attr.aria-expanded]="open()"
          (click)="open.set(!open())"
        >
          <crisol-icon name="activity" [size]="18" />
          @if (pending() > 0) {
            <span
              class="absolute -top-0.5 -right-0.5 grid h-4 min-w-4 place-items-center rounded-full bg-badge px-1 text-2xs font-semibold text-on-accent"
              >{{ pending() }}</span
            >
          }
        </button>
        @if (open()) {
          <div class="fixed inset-0 z-20" aria-hidden="true" (click)="open.set(false)"></div>
          <div
            class="absolute top-full right-0 z-30 mt-1 w-80 rounded-xl border border-line bg-surface p-2 text-ink shadow-overlay"
            role="dialog"
            [attr.aria-label]="'mail.activities' | transloco"
          >
            @for (group of groups.data() ?? []; track group.model) {
              <a
                class="flex items-center gap-2 rounded-sm px-2.5 py-2 hover:bg-sunken"
                routerLink="/crisol/my-activities"
                [queryParams]="{ model: group.model }"
                (click)="open.set(false)"
              >
                <span class="min-w-0 flex-1 truncate font-medium">{{ group.name }}</span>
                @if (group.overdue > 0) {
                  <span class="rounded-sm bg-danger-soft px-1.5 text-xs text-danger">{{
                    'mail.overdueCount' | transloco: { count: group.overdue }
                  }}</span>
                }
                @if (group.today > 0) {
                  <span class="rounded-sm bg-warning-soft px-1.5 text-xs text-warning">{{
                    'mail.todayCount' | transloco: { count: group.today }
                  }}</span>
                }
                @if (group.planned > 0) {
                  <span class="rounded-sm bg-success-soft px-1.5 text-xs text-success">{{
                    'mail.plannedCount' | transloco: { count: group.planned }
                  }}</span>
                }
              </a>
            } @empty {
              <p class="px-2.5 py-3 text-center text-muted">{{ 'mail.noActivities' | transloco }}</p>
            }
            <div class="my-1 h-px bg-line"></div>
            <a
              class="block rounded-sm px-2.5 py-1.75 text-accent hover:bg-sunken"
              routerLink="/crisol/my-activities"
              (click)="open.set(false)"
              >{{ 'mail.viewAllActivities' | transloco }}</a
            >
          </div>
        }
      </div>
    }
  `,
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
