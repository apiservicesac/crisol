import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';
import { IconGlyph } from './iconGlyph';
import { uiIcons, type IconName } from './iconSet';

@Component({
  selector: 'crisol-icon',
  imports: [IconGlyph],
  template: `<svg crisol-icon-glyph [data]="icon()" [size]="size()" [strokeWidth]="strokeWidth()"></svg>`,
  host: { class: 'inline-flex shrink-0' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Icon {
  readonly name = input.required<IconName>();
  readonly size = input(16);
  readonly strokeWidth = input(1.6);
  protected readonly icon = computed(() => uiIcons[this.name()]);
}
