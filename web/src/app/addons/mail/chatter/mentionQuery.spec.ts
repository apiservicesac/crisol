import { MentionFinder } from './mentionFinder';

describe('findMentionQuery', () => {
  it('finds the name typed after an @ that starts a word', () => {
    expect(MentionFinder.findMentionQuery('Hello @an', 9)).toEqual({ start: 6, query: 'an' });
    expect(MentionFinder.findMentionQuery('@', 1)).toEqual({ start: 0, query: '' });
    expect(MentionFinder.findMentionQuery('@Ana Ma', 7)).toEqual({ start: 0, query: 'Ana Ma' });
  });

  it('ignores emails, finished mentions and line breaks', () => {
    expect(MentionFinder.findMentionQuery('ana@example', 11)).toBeNull();
    expect(MentionFinder.findMentionQuery('@Ana Maria Lopez', 16)).toBeNull();
    expect(MentionFinder.findMentionQuery('@ana\nhello', 10)).toBeNull();
    expect(MentionFinder.findMentionQuery('no mention', 10)).toBeNull();
  });
});

describe('insertMention', () => {
  it('replaces the typed query with the name and moves the caret after it', () => {
    const mention = { start: 6, query: 'an' };
    expect(MentionFinder.insertMention('Hello @an and more', mention, 'Ana Torres')).toEqual({
      text: 'Hello @Ana Torres  and more',
      caret: 18,
    });
  });
});
