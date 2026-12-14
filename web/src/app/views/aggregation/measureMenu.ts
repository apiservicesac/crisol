import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { MenuTrigger } from '@angular/aria/menu';
import { TranslocoPipe } from '@jsverse/transloco';
import { Button } from '../../design/button/button';
import { Icon } from '../../design/icon/icon';
import { MenuItem } from '../../design/menu/menuItem';
import { MenuPanel } from '../../design/menu/menuPanel';
import { MenuSeparator } from '../../design/menu/menuSeparator';
import { Measures, type MeasureChoice } from './measures';

@Component({
  selector: 'crisol-measure-menu',
  imports: [Button, Icon, MenuItem, MenuPanel, MenuSeparator, MenuTrigger, TranslocoPipe],
  template: `
    <button crisol-button type="button" variant="primary" size="sm" ngMenuTrigger [menu]="panel.menu">
      {{ 'aggregation.measures' | transloco }}
      <crisol-icon name="chevronDown" [size]="14" />
    </button>
    <crisol-menu-panel #panel width="min-w-56" (itemSelected)="choose($event)">
      @for (choice of summed(); track choice.name) {
        <crisol-menu-item [value]="choice.name">
          <span [class.text-accent]="selected().includes(choice.name)">{{ choice.label }}</span>
          @if (selected().includes(choice.name)) {
            <crisol-icon name="check" [size]="14" class="ml-auto text-accent" />
          }
        </crisol-menu-item>
      }
      @if (summed().length > 0) {
        <crisol-menu-separator />
      }
      @if (count(); as count) {
        <crisol-menu-item [value]="count.name">
          <span [class.text-accent]="selected().includes(count.name)">{{ count.label }}</span>
          @if (selected().includes(count.name)) {
            <crisol-icon name="check" [size]="14" class="ml-auto text-accent" />
          }
        </crisol-menu-item>
      }
    </crisol-menu-panel>
  `,
  host: { class: 'relative' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class MeasureMenu {
  readonly choices = input.required<MeasureChoice[]>();
  readonly selected = input.required<readonly string[]>();
  readonly chosen = output<string>();

  protected readonly summed = computed(() => this.choices().filter((choice) => choice.name !== Measures.count));
  protected readonly count = computed(() => this.choices().find((choice) => choice.name === Measures.count) ?? null);

  protected choose(value: string | undefined): void {
    if (value) {
      this.chosen.emit(value);
    }
  }
}
