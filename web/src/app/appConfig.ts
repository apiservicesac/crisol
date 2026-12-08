import {
  ErrorHandler,
  provideBrowserGlobalErrorListeners,
  provideZonelessChangeDetection,
  type ApplicationConfig,
} from '@angular/core';
import { provideRouter, withComponentInputBinding, withRouterConfig } from '@angular/router';
import { provideTanStackQuery } from '@tanstack/angular-query';
import { QueryClientFactory } from './core/api/queryClientFactory';
import { ReportingErrorHandler } from './core/feedback/reportingErrorHandler';
import { provideI18n } from './core/i18n/provideI18n';
import { provideBase } from './addons/base/provideBase';
import { provideMail } from './addons/mail/provideMail';
import { appRoutes } from './appRoutes';
import { provideViews } from './views/provideViews';

export const appConfig: ApplicationConfig = {
  providers: [
    provideZonelessChangeDetection(),
    provideBrowserGlobalErrorListeners(),
    { provide: ErrorHandler, useClass: ReportingErrorHandler },
    // Addons first: their routes come before the action stack's.
    provideBase(),
    provideMail(),
    provideRouter(appRoutes, withComponentInputBinding(), withRouterConfig({ paramsInheritanceStrategy: 'always' })),
    provideTanStackQuery(() => QueryClientFactory.create()),
    provideI18n(),
    provideViews(),
  ],
};
