import { ErrorHandler, Injectable, Injector, inject } from '@angular/core';
import { ErrorReporter } from './errorReporter';
import { StaleBuildRecovery } from './staleBuildRecovery';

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
