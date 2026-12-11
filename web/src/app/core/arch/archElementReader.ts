import { ServerJson } from '../api/serverJson';
import type { ArchElement, ArchNode } from '../api/types/viewArch';
import { PythonLiteralParser } from './pythonLiteralParser';

export class ArchElementReader {
  private static readonly trueValues = new Set(['1', 'True', 'true']);
  private static readonly falseValues = new Set(['0', 'False', 'false']);
  private static readonly highlightClasses = ['oe_highlight', 'btn-primary'];

  constructor(readonly element: ArchElement) {}

  static isElement(node: ArchNode): node is ArchElement {
    return 'tag' in node;
  }

  static children(element: ArchElement): ArchElement[] {
    return element.children.filter((child) => ArchElementReader.isElement(child));
  }

  static fields(element: ArchElement): ArchElement[] {
    return ArchElementReader.children(element).flatMap((child) =>
      child.tag === 'field' ? [child] : ArchElementReader.fields(child),
    );
  }

  static text(element: ArchElement): string {
    return element.children
      .map((child) => (ArchElementReader.isElement(child) ? ArchElementReader.text(child) : child.text))
      .join('')
      .trim();
  }

  attribute(name: string): string | undefined {
    return this.element.attrs[name];
  }

  isTrue(name: string): boolean {
    return ArchElementReader.trueValues.has(this.attribute(name) ?? '');
  }

  isFalse(name: string): boolean {
    return ArchElementReader.falseValues.has(this.attribute(name) ?? '');
  }

  classes(): string[] {
    return (this.attribute('class') ?? '').split(/\s+/).filter(Boolean);
  }

  hasClass(name: string): boolean {
    return this.classes().includes(name);
  }

  isHighlighted(): boolean {
    return ArchElementReader.highlightClasses.some((name) => this.hasClass(name));
  }

  options(): Record<string, unknown> {
    const parsed = new PythonLiteralParser(this.attribute('options') ?? '{}').parse();
    return ServerJson.isRecordObject(parsed) ? parsed : {};
  }

  optionText(key: string): string | null {
    const value = this.options()[key];
    return typeof value === 'string' ? value : null;
  }

  optionFlag(key: string): boolean {
    return this.options()[key] === true;
  }

  digits(): number | null {
    const parsed = new PythonLiteralParser(this.attribute('digits') ?? '').parse();
    const decimals: unknown = Array.isArray(parsed) ? parsed[1] : undefined;
    return typeof decimals === 'number' ? decimals : null;
  }

  widget(): string | null {
    return this.attribute('widget') ?? null;
  }
}
