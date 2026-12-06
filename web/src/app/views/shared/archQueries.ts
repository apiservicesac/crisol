import type { ArchElement, ArchNode } from '../../core/api/types/viewArch';

export function isArchElement(node: ArchNode): node is ArchElement {
  return 'tag' in node;
}

export function childElements(element: ArchElement): ArchElement[] {
  return element.children.filter(isArchElement);
}

export function textContent(element: ArchElement): string {
  return element.children
    .map((child) => (isArchElement(child) ? textContent(child) : child.text))
    .join('')
    .trim();
}

/** Every `<field>` of a view, depth first, except those inside nested one2many sub-views. */
export function fieldElements(element: ArchElement): ArchElement[] {
  return childElements(element).flatMap((child) => (child.tag === 'field' ? [child] : fieldElements(child)));
}

/** Whether a boolean arch attribute turns something off (`create="0"`, `"false"`, `"False"`). */
export function archDisables(value: string | undefined): boolean {
  return value === '0' || value === 'false' || value === 'False';
}

/**
 * One entry of an arch's `options="{'key': 'value'}"` (a Python dict as Odoo writes it): its text, quotes removed, or
 * `undefined` when absent.
 */
export function archOption(element: ArchElement, key: string): string | undefined {
  const options = element.attrs['options'] ?? '';
  const pattern = new RegExp(`['"]${key}['"]\\s*:\\s*(?:'([^']*)'|"([^"]*)"|([\\w.+-]+))`);
  const match = pattern.exec(options);
  return match ? (match[1] ?? match[2] ?? match[3]) : undefined;
}

/** The decimals of Odoo's `digits="[12, 6]"` on a numeric field (6), null without it. */
export function archDigits(element: ArchElement): number | null {
  const match = /^\s*\[\s*\d+\s*,\s*(\d+)\s*\]\s*$/.exec(element.attrs['digits'] ?? '');
  return match ? Number(match[1]) : null;
}
