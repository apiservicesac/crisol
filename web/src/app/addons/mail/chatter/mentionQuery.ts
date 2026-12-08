/** A mention being typed: where its `@` is and what follows it. */
export interface MentionQuery {
  start: number;
  query: string;
}

/** The text after the caret's `@`, when the `@` starts a word and no line break or second space follows it. */
export function findMentionQuery(text: string, caret: number): MentionQuery | null {
  const before = text.slice(0, caret);
  const start = before.lastIndexOf('@');
  if (start < 0) {
    return null;
  }
  const precedingCharacter = start > 0 ? before.charAt(start - 1) : ' ';
  const query = before.slice(start + 1);
  if (!/\s/.test(precedingCharacter) || query.includes('\n') || /\s\S*\s/.test(query) || query.length > 40) {
    return null;
  }
  return { start, query };
}

/** The text with the mention typed at `mention` replaced by `@Name `, and the caret after it. */
export function insertMention(text: string, mention: MentionQuery, name: string): { text: string; caret: number } {
  const inserted = `@${name} `;
  const end = mention.start + 1 + mention.query.length;
  return {
    text: text.slice(0, mention.start) + inserted + text.slice(end),
    caret: mention.start + inserted.length,
  };
}
