import { Injectable, inject } from '@angular/core';
import { Router } from '@angular/router';
import { ActionService } from '../core/actions/actionService';
import { RecordApi } from '../core/api/recordApi';
import { ErrorReporter } from '../core/feedback/errorReporter';
import { SessionStore } from '../core/session/sessionStore';

/** What the user menu and the command palette do for the user: My Preferences and signing out. */
@Injectable({ providedIn: 'root' })
export class UserActions {
  private readonly sessionStore = inject(SessionStore);
  private readonly router = inject(Router);
  private readonly recordApi = inject(RecordApi);
  private readonly actionService = inject(ActionService);
  private readonly errorReporter = inject(ErrorReporter);

  /** My Preferences: the dialog of the user's own preferences (Odoo's `res.users.action_get`). */
  async openPreferences(): Promise<void> {
    await this.errorReporter.attempt(async () => {
      await this.actionService.run(await this.recordApi.call('res.users', 'action_get', []));
    });
  }

  async logout(): Promise<void> {
    await this.sessionStore.logout();
    await this.router.navigateByUrl('/login');
  }
}
