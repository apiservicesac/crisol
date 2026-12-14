import {
  ErrorHandler,
  provideBrowserGlobalErrorListeners,
  provideZonelessChangeDetection,
  type ApplicationConfig,
} from '@angular/core';
import {
  TitleStrategy,
  provideRouter,
  withComponentInputBinding,
  withPreloading,
  withRouterConfig,
} from '@angular/router';
import { FlaggedRoutePreloading } from './core/router/flaggedRoutePreloading';
import { provideTanStackQuery } from '@tanstack/angular-query';
import { QueryClientFactory } from './core/api/queryClientFactory';
import { TranslatedTitleStrategy } from './core/router/translatedTitleStrategy';
import { ReportingErrorHandler } from './core/feedback/reportingErrorHandler';
import { provideI18n } from './core/i18n/provideI18n';
import { provideBase } from './addons/base/provideBase';
import { provideAnalytic } from './addons/analytic/provideAnalytic';
import { provideBaseImport } from './addons/baseImport/provideBaseImport';
import { provideMail } from './addons/mail/provideMail';
import { providePortal } from './addons/portal/providePortal';
import { appRoutes } from './appRoutes';
import { provideViews } from './views/provideViews';

export const appConfig: ApplicationConfig = {
  providers: [
    provideZonelessChangeDetection(),
    provideBrowserGlobalErrorListeners(),
    { provide: ErrorHandler, useClass: ReportingErrorHandler },
    provideBase(),
    provideMail(),
    provideBaseImport(),
    provideAnalytic(),
    providePortal(),
    provideRouter(
      appRoutes,
      withComponentInputBinding(),
      withRouterConfig({ paramsInheritanceStrategy: 'always' }),
      withPreloading(FlaggedRoutePreloading),
    ),
    { provide: TitleStrategy, useClass: TranslatedTitleStrategy },
    provideTanStackQuery(() => QueryClientFactory.create()),
    provideI18n(),
    provideViews(),
  ],
};
