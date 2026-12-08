import { MessageBody } from './messageBody';

describe('composeMessageBody', () => {
  it('escapes the text and keeps paragraphs and line breaks', () => {
    expect(MessageBody.composeMessageBody('  Hi <b>Ana</b> & co\nsee you\n\nBye  ')).toBe(
      '<p>Hi &lt;b&gt;Ana&lt;/b&gt; &amp; co<br>see you</p><p>Bye</p>',
    );
    expect(MessageBody.composeMessageBody('   ')).toBe('');
  });
});

describe('mentionedPartners', () => {
  it('keeps the partners whose mention is still written', () => {
    const mentions = new Map([
      [7, 'Ana Torres'],
      [9, 'Luis'],
    ]);
    expect(MessageBody.mentionedPartners('Thanks @Ana Torres', mentions)).toEqual([7]);
  });
});
