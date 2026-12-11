export class MessageBody {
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

  static mentionedPartners(text: string, mentions: ReadonlyMap<number, string>): number[] {
    return [...mentions].filter(([, name]) => text.includes(`@${name}`)).map(([partnerId]) => partnerId);
  }
}
