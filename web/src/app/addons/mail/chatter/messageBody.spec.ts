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

describe('editableText', () => {
  it('turns a template body into paragraphs and line breaks the editor can show', () => {
    expect(
      MessageBody.editableText('<div><p>Hola <b>María</b>,</p><p>Le enviamos<br>la propuesta.</p></div><p>Saludos</p>'),
    ).toBe('Hola María,\n\nLe enviamos\nla propuesta.\n\nSaludos');
    expect(MessageBody.composeMessageBody(MessageBody.editableText('<p>A</p><p>B<br>C</p>'))).toBe(
      '<p>A</p><p>B<br>C</p>',
    );
  });
});
