export class MessageBody {
  private static readonly blockTags: readonly string[] = [
    'P',
    'DIV',
    'LI',
    'H1',
    'H2',
    'H3',
    'H4',
    'TABLE',
    'TR',
    'BLOCKQUOTE',
  ];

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

  static editableText(html: string): string {
    const body = new DOMParser().parseFromString(html, 'text/html').body;
    const blocks: string[] = [];
    let inline = '';
    const visit = (node: Node): void => {
      if (node.nodeType === Node.TEXT_NODE) {
        inline += (node.textContent ?? '').replace(/\s+/g, ' ');
        return;
      }
      if (!(node instanceof HTMLElement)) {
        return;
      }
      if (node.tagName === 'BR') {
        inline += '\n';
        return;
      }
      const block = MessageBody.blockTags.includes(node.tagName);
      if (block && inline.trim() !== '') {
        blocks.push(inline.trim());
        inline = '';
      }
      node.childNodes.forEach(visit);
      if (block && inline.trim() !== '') {
        blocks.push(inline.trim());
        inline = '';
      }
    };
    body.childNodes.forEach(visit);
    if (inline.trim() !== '') {
      blocks.push(inline.trim());
    }
    return blocks.map((block) => block.replace(/ *\n */g, '\n')).join('\n\n');
  }

  static mentionedPartners(text: string, mentions: ReadonlyMap<number, string>): number[] {
    return [...mentions].filter(([, name]) => text.includes(`@${name}`)).map(([partnerId]) => partnerId);
  }
}
