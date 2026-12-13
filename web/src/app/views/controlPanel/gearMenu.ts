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
import { ServerActionChoices } from './serverActionChoices';

export interface GearAction {
  value: string;
  label: string;
  icon: IconName;
  disabled: boolean;
  hint?: string;
}

@Component({
  selector: 'crisol-gear-menu',
  imports: [Button, Icon, MenuItem, MenuPanel, MenuSeparator, MenuTrigger, TranslocoPipe],
  template: `
    @if (labeled()) {
      <button crisol-button type="button" variant="secondary" icon="gear" ngMenuTrigger [menu]="panel.menu">
        {{ 'controlPanel.actions' | transloco }}
      </button>
    } @else if (actions().length > 0 || reports.reports().length > 0 || serverActions.actions().length > 0) {
      <button
        type="button"
        ngMenuTrigger
        class="grid place-items-center rounded-md text-ink transition-colors duration-120 hover:bg-hover"
        [class]="boxed() ? 'size-control' : 'size-7'"
        [menu]="panel.menu"
        [attr.aria-label]="'controlPanel.actions' | transloco"
        [attr.title]="'controlPanel.actions' | transloco"
      >
        <crisol-icon name="moreVertical" />
      </button>
    }
    <crisol-menu-panel #panel width="min-w-56" [align]="boxed() ? 'end' : 'start'" (itemSelected)="choose($event)">
      @for (report of reports.reports(); track report.id) {
        <crisol-menu-item [value]="reportValue(report)"
          ><crisol-icon name="print" class="text-muted" />{{ report.name }}</crisol-menu-item
        >
      }
      @if (reports.reports().length > 0 && actions().length > 0) {
        <crisol-menu-separator />
      }
      @for (action of actions(); track action.value) {
        <crisol-menu-item [value]="action.value" [disabled]="action.disabled" [attr.title]="action.hint ?? null">
          <crisol-icon class="text-muted" [name]="action.icon" />{{ action.label }}
        </crisol-menu-item>
      }
      @if (serverActions.actions().length > 0 && (actions().length > 0 || reports.reports().length > 0)) {
        <crisol-menu-separator />
      }
      @for (action of serverActions.actions(); track action.id) {
        <crisol-menu-item [value]="serverActionValue(action)">{{ action.name }}</crisol-menu-item>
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
  readonly printModel = input('');
  readonly printIds = input<readonly number[]>([]);
  readonly actionModel = input('');
  readonly actionIds = input<readonly number[]>([]);
  readonly viewType = input<'list' | 'form'>('form');
  readonly selected = output<string>();

  protected readonly reports = new ReportChoices(this.printModel, this.printIds, () => true);
  protected readonly reportValue = ReportChoices.value;
  protected readonly serverActions = new ServerActionChoices(this.actionModel, this.actionIds, this.viewType);
  protected readonly serverActionValue = ServerActionChoices.value;

  protected choose(value: string | undefined): void {
    if (value && !this.reports.print(value) && !this.serverActions.run(value)) {
      this.selected.emit(value);
    }
  }
}
