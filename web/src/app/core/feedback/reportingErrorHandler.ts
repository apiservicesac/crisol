import { ErrorHandler, Injectable, Injector, inject } from '@angular/core';
import { ErrorReporter } from './errorReporter';

/**
 * Angular's handler of every uncaught error (with `provideBrowserGlobalErrorListeners`, also rejected promises nobody
 * awaited): logged for developers and reported to the user, so nothing fails silently.
 */
@Injectable()
export class ReportingErrorHandler implements ErrorHandler {
  private readonly injector = inject(Injector);

  handleError(error: unknown): void {
    console.error(error);
    this.injector.get(ErrorReporter).report(error);
  }
}
