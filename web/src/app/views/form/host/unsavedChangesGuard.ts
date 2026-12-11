import type { CanDeactivateFn } from '@angular/router';

export interface LeaveConfirmation {
  canLeave(): Promise<boolean>;
}

export const unsavedChangesGuard: CanDeactivateFn<LeaveConfirmation> = (component) => component.canLeave();
