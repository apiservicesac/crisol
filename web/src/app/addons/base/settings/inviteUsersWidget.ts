import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { Skeleton } from '../../../design/skeleton/skeleton';
import { TranslocoPipe, TranslocoService } from '@jsverse/transloco';
import { injectQuery } from '@tanstack/angular-query';
import { ErrorReporter } from '../../../core/feedback/errorReporter';
import { RecordApi } from '../../../core/api/recordApi';
import { Button } from '../../../design/button/button';
import { Input } from '../../../design/input/input';
import { ToastStore } from '../../../core/feedback/toastStore';
import { ScreenLoads } from '../../../views/shared/screenLoads';

/**
 * Odoo's `res_config_invite_users` of General Settings: email addresses to invite (`web_create_users`, which with
 * `auth_signup` emails each one their invitation) and the users who never logged in yet.
 */
@Component({
  selector: 'crisol-invite-users-widget',
  imports: [Button, Input, Skeleton, TranslocoPipe],
  template: `
    <div class="md:col-span-2">
      <p class="mb-1.5 font-medium text-ink">{{ 'settings.inviteUsers' | transloco }}</p>
      <div class="flex items-center gap-2">
        <input
          #emails
          crisolInput
          appearance="inline"
          class="flex-1 border-line-strong"
          type="text"
          [placeholder]="'settings.inviteEmails' | transloco"
          [attr.aria-label]="'settings.inviteEmails' | transloco"
          [value]="text()"
          (input)="text.set(emails.value)"
          (keydown.enter)="$event.preventDefault(); invite()"
        />
        <button
          crisol-button
          type="button"
          variant="primary"
          [disabled]="addresses().length === 0 || busy()"
          (click)="invite()"
        >
          {{ 'settings.invite' | transloco }}
        </button>
      </div>
      @if (pending.isPending()) {
        <crisol-skeleton class="mt-3 h-4 w-1/3" />
      } @else if (pending.data()?.records; as users) {
        @if (users.length > 0) {
          <p class="mt-3 mb-1 text-sm font-medium text-muted">{{ 'settings.pendingInvitations' | transloco }}</p>
          <ul class="flex flex-wrap gap-1.5">
            @for (user of users; track user.id) {
              <li class="rounded-sm bg-sunken px-2 py-0.5 text-sm text-ink">{{ user['login'] }}</li>
            }
          </ul>
        }
      }
    </div>
  `,
  host: { class: 'contents' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class InviteUsersWidget {
  static readonly userModel = 'res.users';
  private readonly recordApi = inject(RecordApi);
  private readonly transloco = inject(TranslocoService);
  private readonly toastStore = inject(ToastStore);
  private readonly errorReporter = inject(ErrorReporter);

  protected readonly text = signal('');
  protected readonly busy = signal(false);
  protected readonly addresses = computed(() =>
    this.text()
      .split(/[\s,;]+/)
      .map((address) => address.trim())
      .filter((address) => address.includes('@')),
  );
  /** Users who never logged in, as Odoo's pending invitations. */
  protected readonly pending = injectQuery(() =>
    this.recordApi.searchReadQuery(InviteUsersWidget.userModel, {
      domain: [['login_date', '=', false]],
      fields: ['login'],
      order: 'id desc',
      limit: 10,
      offset: 0,
    }),
  );

  constructor() {
    ScreenLoads.holdWhile(computed(() => this.pending.isLoading()));
  }

  protected async invite(): Promise<void> {
    const emails = this.addresses();
    if (emails.length === 0) {
      return;
    }
    await this.errorReporter.attempt(async () => {
      await this.recordApi.call(InviteUsersWidget.userModel, 'web_create_users', [], { emails });
      this.text.set('');
      this.toastStore.show('success', this.transloco.translate('settings.invited', { count: emails.length }));
      await this.pending.refetch();
    }, this.busy);
  }
}
