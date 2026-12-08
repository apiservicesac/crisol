import { Injectable, inject, type WritableSignal } from '@angular/core';
import { TranslocoService } from '@jsverse/transloco';
import { ApiError } from '../api/apiError';
import { ToastStore } from './toastStore';

/**
 * The one way errors reach the user. Server messages arrive translated; only transport and unexpected failures need
 * our own text. A 401 already led to the login, so it shows nothing.
 */
@Injectable({ providedIn: 'root' })
export class ErrorReporter {
  private readonly transloco = inject(TranslocoService);
  private readonly toastStore = inject(ToastStore);

  describe(error: unknown): string {
    if (error instanceof ApiError) {
      if (error.isNetwork) {
        return this.transloco.translate('errors.network');
      }
      if (error.code === 'payload_too_large') {
        return this.transloco.translate('errors.tooLarge');
      }
      if (error.status >= 500) {
        return this.transloco.translate('errors.server');
      }
      return error.message || this.transloco.translate('errors.unknown');
    }
    return this.transloco.translate('errors.unknown');
  }

  /** Shows the error as a toast; a validation error (422, 400) goes to `onValidation` instead when given. */
  report(error: unknown, onValidation: ((message: string) => void) | null = null): void {
    if (error instanceof ApiError && error.isUnauthorized) {
      return;
    }
    if (onValidation && error instanceof ApiError && error.isValidation) {
      onValidation(this.describe(error));
    } else {
      this.toastStore.show('danger', this.describe(error));
    }
  }

  /** Runs an operation, `busy` while it runs, and reports its failure; resolves to whether it succeeded. */
  async attempt(operation: () => Promise<unknown>, busy: WritableSignal<boolean> | null = null): Promise<boolean> {
    busy?.set(true);
    try {
      await operation();
      return true;
    } catch (error) {
      this.report(error);
      return false;
    } finally {
      busy?.set(false);
    }
  }
}
