import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { MenuTrigger } from '@angular/aria/menu';
import { TranslocoPipe } from '@jsverse/transloco';
import { Button } from '../../design/button/button';
import { Icon } from '../../design/icon/icon';
import type { IconName } from '../../design/icon/iconSet';
import { MenuItem } from '../../design/menu/menuItem';
import { MenuPanel } from '../../design/menu/menuPanel';
import { MenuSeparator } from '../../design/menu/menuSeparator';
import { ReportChoices } from './reportChoices';

export interface GearAction {
  value: string;
  label: string;
  icon: IconName;
  disabled: boolean;
  hint?: string;
}

/**
 * Odoo 20's actions menu (⋮) next to the title: the reports printing the current record (`printModel`, `printIds`)
 * first, then the actions on it. `boxed` draws the phone's button; `labeled` draws Odoo's Actions button of a
 * selection, with its gear and its name. Hidden when it has nothing to offer.
 */
@Component({
  selector: 'crisol-gear-menu',
  imports: [Button, Icon, MenuItem, MenuPanel, MenuSeparator, MenuTrigger, TranslocoPipe],
  template: `
    @if (labeled()) {
      <button crisol-button type="button" variant="secondary" icon="gear" ngMenuTrigger [menu]="panel.menu">
        {{ 'controlPanel.actions' | transloco }}
      </button>
    } @else if (actions().length > 0 || reports.reports().length > 0) {
      <button
        type="button"
        ngMenuTrigger
        [class]="
          boxed()
            ? 'grid size-control place-items-center rounded-md bg-sunken text-ink hover:bg-line'
            : 'grid size-7 place-items-center rounded-full text-ink hover:bg-sunken'
        "
        [menu]="panel.menu"
        [attr.aria-label]="'controlPanel.actions' | transloco"
        [attr.title]="'controlPanel.actions' | transloco"
      >
        <crisol-icon name="moreVertical" [size]="boxed() ? 18 : 16" />
      </button>
    }
    <crisol-menu-panel #panel width="w-56" [align]="boxed() ? 'end' : 'start'" (itemSelected)="choose($event)">
      @for (report of reports.reports(); track report.id) {
        <crisol-menu-item [value]="reportValue(report)"
          ><crisol-icon name="print" [size]="16" />{{ report.name }}</crisol-menu-item
        >
      }
      @if (reports.reports().length > 0 && actions().length > 0) {
        <crisol-menu-separator />
      }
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
  /** The model and the records the Print entries print; none without a model. */
  readonly printModel = input('');
  readonly printIds = input<readonly number[]>([]);
  readonly selected = output<string>();

  protected readonly reports = new ReportChoices(this.printModel, this.printIds, () => true);
  protected readonly reportValue = ReportChoices.value;

  protected choose(value: string | undefined): void {
    if (value && !this.reports.print(value)) {
      this.selected.emit(value);
    }
  }
}
