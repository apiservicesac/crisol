import { findMentionQuery, insertMention } from './mentionQuery';

describe('findMentionQuery', () => {
  it('finds the name typed after an @ that starts a word', () => {
    expect(findMentionQuery('Hello @an', 9)).toEqual({ start: 6, query: 'an' });
    expect(findMentionQuery('@', 1)).toEqual({ start: 0, query: '' });
    expect(findMentionQuery('@Ana Ma', 7)).toEqual({ start: 0, query: 'Ana Ma' });
  });

  it('ignores emails, finished mentions and line breaks', () => {
    expect(findMentionQuery('ana@example', 11)).toBeNull();
    expect(findMentionQuery('@Ana Maria Lopez', 16)).toBeNull();
    expect(findMentionQuery('@ana\nhello', 10)).toBeNull();
    expect(findMentionQuery('no mention', 10)).toBeNull();
  });
});

describe('insertMention', () => {
  it('replaces the typed query with the name and moves the caret after it', () => {
    const mention = { start: 6, query: 'an' };
    expect(insertMention('Hello @an and more', mention, 'Ana Torres')).toEqual({
      text: 'Hello @Ana Torres  and more',
      caret: 18,
    });
  });
});
