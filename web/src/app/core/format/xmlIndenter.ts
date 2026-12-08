export class XmlIndenter {
  /**
   * Writes XML one element per line, indented by depth, as Odoo's code editor shows a view architecture. Texts stay on
   * the line of their element; XML that does not parse is returned as it is.
   */
  static indentXml(source: string, indent = '    '): string {
    const document = new DOMParser().parseFromString(source, 'application/xml');
    if (document.getElementsByTagName('parsererror').length > 0) {
      return source;
    }
    const serializer = new XMLSerializer();
    const lines: string[] = [];
    const write = (element: Element, depth: number): void => {
      const padding = indent.repeat(depth);
      const elementChildren = [...element.childNodes].filter((node) => node.nodeType === Node.ELEMENT_NODE);
      const text = [...element.childNodes]
        .filter((node) => node.nodeType === Node.TEXT_NODE)
        .map((node) => node.textContent?.trim() ?? '')
        .join(' ')
        .trim();
      if (elementChildren.length === 0 || text !== '') {
        lines.push(padding + serializer.serializeToString(element));
        return;
      }
      const opening = serializer.serializeToString(element.cloneNode(false));
      const tag = opening.replace(/\/>$/, '>');
      lines.push(padding + tag);
      for (const child of elementChildren) {
        if (child instanceof Element) {
          write(child, depth + 1);
        }
      }
      lines.push(`${padding}</${element.tagName}>`);
    };
    write(document.documentElement, 0);
    return lines.join('\n');
  }
}
