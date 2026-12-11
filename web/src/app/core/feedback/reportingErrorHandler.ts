import { ErrorHandler, Injectable, Injector, inject } from '@angular/core';
import { ErrorReporter } from './errorReporter';
import { StaleBuildRecovery } from './staleBuildRecovery';

/**
 * Angular's handler of every uncaught error (with `provideBrowserGlobalErrorListeners`, also rejected promises nobody
 * awaited): logged for developers and reported to the user, so nothing fails silently. A failed code import after
 * a new build reloads the page instead.
 */
@Injectable()
export class ReportingErrorHandler implements ErrorHandler {
  private readonly injector = inject(Injector);

  handleError(error: unknown): void {
    if (this.injector.get(StaleBuildRecovery).recover(error)) {
      return;
    }
    console.error(error);
    this.injector.get(ErrorReporter).report(error);
  }
}
