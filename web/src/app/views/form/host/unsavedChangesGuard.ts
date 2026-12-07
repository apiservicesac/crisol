import type { CanDeactivateFn } from '@angular/router';

export interface LeaveConfirmation {
  canLeave(): Promise<boolean>;
}

/** Asks before leaving a form with unsaved changes. */
export const unsavedChangesGuard: CanDeactivateFn<LeaveConfirmation> = (component) => component.canLeave();
