import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { MenuTrigger } from '@angular/aria/menu';
import { TranslocoPipe } from '@jsverse/transloco';
import { Button } from '../../design/button/button';
import { Icon } from '../../design/icon/icon';
import { MenuItem } from '../../design/menu/menuItem';
import { MenuPanel } from '../../design/menu/menuPanel';
import type { MeasureChoice } from './measures';

@Component({
  selector: 'crisol-measure-menu',
  imports: [Button, Icon, MenuItem, MenuPanel, MenuTrigger, TranslocoPipe],
  template: `
    <button crisol-button type="button" variant="primary" ngMenuTrigger [menu]="panel.menu">
      {{ 'aggregation.measures' | transloco }}
      <crisol-icon name="chevronDown" [size]="14" />
    </button>
    <crisol-menu-panel #panel width="min-w-56" (itemSelected)="choose($event)">
      @for (choice of choices(); track choice.name) {
        <crisol-menu-item [value]="choice.name">
          <crisol-icon
            name="check"
            [size]="14"
            [class]="selected().includes(choice.name) ? 'text-accent' : 'invisible'"
          />{{ choice.label }}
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

  protected choose(value: string | undefined): void {
    if (value) {
      this.chosen.emit(value);
    }
  }
}
