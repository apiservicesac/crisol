/**
 * How a failed query reaches the user: a toast by default (`ErrorReporter`); `inline` when its screen shows the error
 * itself, `silent` when failing is expected (no session yet, a poll that tries again).
 */
export type QueryErrorDisplay = 'toast' | 'inline' | 'silent';

declare module '@tanstack/angular-query' {
  interface Register {
    queryMeta: { errorDisplay?: QueryErrorDisplay };
  }
}
