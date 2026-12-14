import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { injectQuery } from '@tanstack/angular-query';
import { RecordApi } from '../../../../core/api/recordApi';
import { ServerJson } from '../../../../core/api/serverJson';
import { Input } from '../../../../design/input/input';
import { FieldWidget } from '../fieldWidget';

@Component({
  selector: 'crisol-change-password-users-widget',
  imports: [Input, TranslocoPipe],
  template: `
    <table class="w-full border-collapse text-sm">
      <thead>
        <tr class="border-b border-line text-left text-muted">
          <th class="py-2 pr-3 font-medium">{{ 'users.user' | transloco }}</th>
          <th class="py-2 pr-3 font-medium">{{ 'users.login' | transloco }}</th>
          <th class="py-2 font-medium">{{ 'users.newPassword' | transloco }}</th>
        </tr>
      </thead>
      <tbody>
        @for (user of users(); track user.id) {
          <tr class="border-b border-line">
            <td class="py-2 pr-3 text-ink">{{ user.name }}</td>
            <td class="py-2 pr-3 text-muted">{{ user.login }}</td>
            <td class="py-1.5">
              <input
                #password
                crisolInput
                type="password"
                autocomplete="new-password"
                [attr.aria-label]="'users.newPasswordOf' | transloco: { name: user.name }"
                [placeholder]="'users.newPassword' | transloco"
                [value]="passwords()[user.id] ?? ''"
                [disabled]="readonly()"
                (input)="type(user.id, password.value)"
              />
            </td>
          </tr>
        }
      </tbody>
    </table>
  `,
  host: { class: 'block w-full' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ChangePasswordUsersWidget extends FieldWidget {
  static readonly userModel = 'res.users';
  static readonly usersField = 'user_ids';

  private readonly recordApi = inject(RecordApi);
  private readonly userIds = computed(() =>
    ServerJson.relationIds(this.form.state.values()[ChangePasswordUsersWidget.usersField]),
  );
  private readonly query = injectQuery(() => ({
    ...this.recordApi.readQuery(ChangePasswordUsersWidget.userModel, this.userIds(), ['name', 'login']),
    enabled: this.userIds().length > 0,
  }));

  protected readonly users = computed(() =>
    (this.query.data() ?? []).map((user) => ({
      id: user.id,
      name: typeof user['name'] === 'string' ? user['name'] : '',
      login: typeof user['login'] === 'string' ? user['login'] : '',
    })),
  );
  protected readonly passwords = computed<Record<number, string>>(() => {
    const value = this.value();
    if (typeof value !== 'string' || value === '') {
      return {};
    }
    const parsed: unknown = JSON.parse(value);
    return ServerJson.isRecordObject(parsed)
      ? Object.fromEntries(
          Object.entries(parsed).flatMap(([id, password]) =>
            typeof password === 'string' ? [[Number(id), password]] : [],
          ),
        )
      : {};
  });

  protected type(userId: number, password: string): void {
    this.setValue(JSON.stringify({ ...this.passwords(), [userId]: password }));
  }
}
