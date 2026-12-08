import { ChangeDetectionStrategy, Component, input } from '@angular/core';
import { MenuTrigger } from '@angular/aria/menu';
import { TranslocoPipe } from '@jsverse/transloco';
import { Icon } from '../../design/icon/icon';
import { MenuItem } from '../../design/menu/menuItem';
import { MenuPanel } from '../../design/menu/menuPanel';
import { ReportChoices } from './reportChoices';

/** Odoo's Print menu of a selection: the reports of the model for the selected records. Hidden without reports. */
@Component({
  selector: 'crisol-print-menu',
  imports: [Icon, MenuItem, MenuPanel, MenuTrigger, TranslocoPipe],
  template: `
    @if (choices.reports().length > 0) {
      <button
        type="button"
        ngMenuTrigger
        class="grid size-control place-items-center rounded-md bg-sunken text-ink hover:bg-line"
        [menu]="panel.menu"
        [attr.aria-label]="'print.menu' | transloco"
        [attr.title]="'print.menu' | transloco"
      >
        <crisol-icon name="print" />
      </button>
      <crisol-menu-panel #panel width="w-60" align="end" (itemSelected)="choose($event)">
        @for (report of choices.reports(); track report.id) {
          <crisol-menu-item [value]="value(report)">
            <crisol-icon name="print" [size]="16" />{{ report.name }}
          </crisol-menu-item>
        }
      </crisol-menu-panel>
    }
  `,
  host: { class: 'relative' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class PrintMenu {
  readonly model = input.required<string>();
  readonly ids = input.required<readonly number[]>();

  protected readonly choices = new ReportChoices(this.model, this.ids, () => false);
  protected readonly value = ReportChoices.value;

  protected choose(value: string | undefined): void {
    if (value) {
      this.choices.print(value);
    }
  }
}
