import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';
import type { ArchElement } from '../../../core/api/types/viewArch';
import { Ribbon, type RibbonTone } from '../../../design/ribbon/ribbon';

/** `<widget name="web_ribbon" title="..." bg_color="text-bg-danger"/>` of a form: the ribbon in its color. */
@Component({
  selector: 'crisol-ribbon-node',
  imports: [Ribbon],
  template: `<crisol-ribbon [title]="node().attrs['title'] ?? node().attrs['text'] ?? ''" [tone]="tone()" />`,
  host: { class: 'contents' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class RibbonNode {
  /** Bootstrap's background classes of Odoo's archs (`text-bg-danger`, `bg-success`) and the ribbon's tone. */
  private static readonly tones: Readonly<Record<string, RibbonTone>> = {
    success: 'success',
    danger: 'danger',
    warning: 'warning',
    info: 'info',
    primary: 'accent',
  };

  readonly node = input.required<ArchElement>();
  protected readonly tone = computed<RibbonTone>(() => {
    const color = (this.node().attrs['bg_color'] ?? '').replace(/^(text-)?bg-/, '');
    return RibbonNode.tones[color] ?? 'success';
  });
}
