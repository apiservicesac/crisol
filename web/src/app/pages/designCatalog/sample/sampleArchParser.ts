import type { ArchElement, ArchNode } from '../../../core/api/types/viewArch';

/** Reads the XML of a sample view into the arch the server sends (`ViewDescription.arch`). */
export class SampleArchParser {
  static parse(xml: string): ArchElement {
    const document = new DOMParser().parseFromString(xml, 'application/xml');
    return SampleArchParser.element(document.documentElement);
  }

  private static element(element: Element): ArchElement {
    const attrs: Record<string, string> = {};
    for (const attribute of [...element.attributes]) {
      attrs[attribute.name] = attribute.value;
    }
    const children: ArchNode[] = [];
    for (const child of [...element.childNodes]) {
      if (child instanceof Element) {
        children.push(SampleArchParser.element(child));
      } else if (child.nodeType === Node.TEXT_NODE && (child.textContent ?? '').trim() !== '') {
        children.push({ text: child.textContent ?? '' });
      }
    }
    return { tag: element.tagName, attrs, children };
  }
}
