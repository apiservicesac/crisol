/** A mention being typed: where its `@` is and what follows it. */
export interface MentionQuery {
  start: number;
  query: string;
}
