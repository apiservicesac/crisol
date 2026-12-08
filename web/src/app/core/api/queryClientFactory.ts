import { inject } from '@angular/core';
import { QueryCache, QueryClient } from '@tanstack/angular-query';
import { ErrorReporter } from '../feedback/errorReporter';
import { ApiError } from './apiError';
import './queryErrorDisplay';

/** The query client of the application: its defaults, and failed queries reported unless they show it themselves. */
export class QueryClientFactory {
  static readonly staleMilliseconds = 30_000;

  /** Runs in an injection context (`provideTanStackQuery`). */
  static create(): QueryClient {
    const errorReporter = inject(ErrorReporter);
    return new QueryClient({
      queryCache: new QueryCache({
        onError: (error, query) => {
          if ((query.meta?.errorDisplay ?? 'toast') === 'toast') {
            errorReporter.report(error);
          }
        },
      }),
      defaultOptions: {
        queries: {
          staleTime: QueryClientFactory.staleMilliseconds,
          refetchOnWindowFocus: false,
          // Client errors (no access, not found, unauthenticated) will not change by retrying.
          retry: (failureCount, error) => !(error instanceof ApiError && error.status < 500) && failureCount < 2,
        },
      },
    });
  }
}
