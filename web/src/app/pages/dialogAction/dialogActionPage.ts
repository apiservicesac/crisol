import { Location } from '@angular/common';
import { ChangeDetectionStrategy, Component, afterNextRender, inject, input } from '@angular/core';
import { Router } from '@angular/router';
import type { ResolvedStackEntry } from '../../core/router/resolvedStackEntry';
import { ActionService } from '../../core/actions/actionService';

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

  private static cameFromAnotherScreen(): boolean {
    const state: unknown = window.history.state;
    const navigationId =
      typeof state === 'object' && state !== null && 'navigationId' in state ? state.navigationId : null;
    return typeof navigationId === 'number' && navigationId > 1;
  }
}
