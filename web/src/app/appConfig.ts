import { provideZonelessChangeDetection, type ApplicationConfig } from '@angular/core';
import { provideRouter, withComponentInputBinding, withRouterConfig } from '@angular/router';
import { QueryClient, provideTanStackQuery } from '@tanstack/angular-query';
import { ApiError } from './core/api/apiError';
import { provideI18n } from './core/i18n/provideI18n';
import { appRoutes } from './appRoutes';
import { provideViews } from './views/provideViews';

export const appConfig: ApplicationConfig = {
  providers: [
    provideZonelessChangeDetection(),
    provideRouter(appRoutes, withComponentInputBinding(), withRouterConfig({ paramsInheritanceStrategy: 'always' })),
    provideTanStackQuery(
      () =>
        new QueryClient({
          defaultOptions: {
            queries: {
              staleTime: 30_000,
              refetchOnWindowFocus: false,
              // Client errors (no access, not found, unauthenticated) will not change by retrying.
              retry: (failureCount, error) => !(error instanceof ApiError && error.status < 500) && failureCount < 2,
            },
          },
        }),
    ),
    provideI18n(),
    provideViews(),
  ],
};
