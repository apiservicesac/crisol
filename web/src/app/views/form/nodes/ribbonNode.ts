import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';
import type { ArchElement } from '../../../core/api/types/archElement';
import { Ribbon, type RibbonTone } from '../../../design/ribbon/ribbon';

@Component({
  selector: 'crisol-ribbon-node',
  imports: [Ribbon],
  template: `<crisol-ribbon [title]="node().attrs['title'] ?? node().attrs['text'] ?? ''" [tone]="tone()" />`,
  host: { class: 'contents' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class RibbonNode {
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
