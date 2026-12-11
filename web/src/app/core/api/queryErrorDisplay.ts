export type QueryErrorDisplay = 'toast' | 'inline' | 'silent';

declare module '@tanstack/angular-query' {
  interface Register {
    queryMeta: { errorDisplay?: QueryErrorDisplay };
  }
}
