import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { MenuTrigger } from '@angular/aria/menu';
import { TranslocoPipe } from '@jsverse/transloco';
import { Button } from '../../design/button/button';
import { Icon } from '../../design/icon/icon';
import type { IconName } from '../../design/icon/iconSet';
import { MenuItem } from '../../design/menu/menuItem';
import { MenuPanel } from '../../design/menu/menuPanel';

export interface GearAction {
  value: string;
  label: string;
  icon: IconName;
  disabled: boolean;
  hint?: string;
}

/**
 * The gear next to the title: actions on the current record or selection. `labeled` draws it as Odoo's Actions button
 * of a selection, with its name beside the gear.
 */
@Component({
  selector: 'crisol-gear-menu',
  imports: [Button, Icon, MenuItem, MenuPanel, MenuTrigger, TranslocoPipe],
  template: `
    @if (labeled()) {
      <button crisol-button type="button" variant="soft" icon="gear" ngMenuTrigger [menu]="panel.menu">
        {{ 'controlPanel.actions' | transloco }}
      </button>
    } @else {
      <button
        type="button"
        ngMenuTrigger
        [class]="
          boxed()
            ? 'grid size-control place-items-center rounded-sm bg-sunken text-ink hover:bg-line'
            : 'grid size-7 place-items-center rounded-sm text-muted hover:bg-sunken hover:text-ink'
        "
        [menu]="panel.menu"
        [attr.aria-label]="'controlPanel.actions' | transloco"
        [attr.title]="'controlPanel.actions' | transloco"
      >
        <crisol-icon name="gear" [size]="boxed() ? 18 : 15" />
      </button>
    }
    <crisol-menu-panel #panel width="w-56" [align]="boxed() ? 'end' : 'start'" (itemSelected)="choose($event)">
      @for (action of actions(); track action.value) {
        <crisol-menu-item [value]="action.value" [disabled]="action.disabled" [attr.title]="action.hint ?? null">
          <crisol-icon [name]="action.icon" [size]="16" />{{ action.label }}
        </crisol-menu-item>
      }
    </crisol-menu-panel>
  `,
  host: { class: 'relative' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class GearMenu {
  readonly actions = input.required<GearAction[]>();
  readonly boxed = input(false);
  readonly labeled = input(false);
  readonly selected = output<string>();

  protected choose(value: string | undefined): void {
    if (value) {
      this.selected.emit(value);
    }
  }
}
