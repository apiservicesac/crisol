import { Location } from '@angular/common';
import { ChangeDetectionStrategy, Component, afterNextRender, inject, input } from '@angular/core';
import { Router } from '@angular/router';
import type { ResolvedStackEntry } from '../../core/router/resolvedStackEntry';
import { ActionService } from '../../core/actions/actionService';

/**
 * The URL of an action that opens in a dialog (`target: new`, a wizard such as Explain Access): as Odoo, the dialog
 * opens over the screen the user came from, which the browser goes back to (the app home when the URL was opened
 * directly).
 */
@Component({
  selector: 'crisol-dialog-action-page',
  template: ``,
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class DialogActionPage {
  private readonly actionService = inject(ActionService);
  private readonly location = inject(Location);
  private readonly router = inject(Router);

  readonly trail = input.required<ResolvedStackEntry[]>();

  constructor() {
    afterNextRender(() => {
      const action = this.trail().at(-1)?.action;
      if (action) {
        void this.actionService.openAction(action);
      }
      if (DialogActionPage.cameFromAnotherScreen()) {
        this.location.back();
      } else {
        void this.router.navigateByUrl('/crisol', { replaceUrl: true });
      }
    });
  }

  /** Angular numbers its navigations in the history state; the first one is the page load. */
  private static cameFromAnotherScreen(): boolean {
    const state: unknown = window.history.state;
    const navigationId =
      typeof state === 'object' && state !== null && 'navigationId' in state ? state.navigationId : null;
    return typeof navigationId === 'number' && navigationId > 1;
  }
}
