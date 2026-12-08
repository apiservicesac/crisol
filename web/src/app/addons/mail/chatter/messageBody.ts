export class MessageBody {
  /** The HTML of a message typed as plain text: escaped, one paragraph per blank line, line breaks kept. */
  static composeMessageBody(text: string): string {
    const escaped = text
      .trim()
      .replaceAll('&', '&amp;')
      .replaceAll('<', '&lt;')
      .replaceAll('>', '&gt;')
      .replaceAll('"', '&quot;');
    if (escaped === '') {
      return '';
    }
    return escaped
      .split(/\n\s*\n/)
      .map((paragraph) => `<p>${paragraph.replaceAll('\n', '<br>')}</p>`)
      .join('');
  }

  /** The partners whose `@Name` is still in the text: a mention erased after it was chosen notifies nobody. */
  static mentionedPartners(text: string, mentions: ReadonlyMap<number, string>): number[] {
    return [...mentions].filter(([, name]) => text.includes(`@${name}`)).map(([partnerId]) => partnerId);
  }
}
