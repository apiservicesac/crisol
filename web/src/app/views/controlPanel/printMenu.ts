import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { MenuTrigger } from '@angular/aria/menu';
import { TranslocoPipe } from '@jsverse/transloco';
import { injectQuery } from '@tanstack/angular-query';
import { ReportApi } from '../../core/api/reportApi';
import { Icon } from '../../design/icon/icon';
import { MenuItem } from '../../design/menu/menuItem';
import { MenuPanel } from '../../design/menu/menuPanel';
import { ReportPrinter } from './reportPrinter';

/** Odoo's Print menu: the reports of the model, for the current record or the selected ones. Hidden without reports. */
@Component({
  selector: 'crisol-print-menu',
  imports: [Icon, MenuItem, MenuPanel, MenuTrigger, TranslocoPipe],
  template: `
    @if (reports().length > 0) {
      <button
        type="button"
        ngMenuTrigger
        [class]="
          boxed()
            ? 'grid size-control place-items-center rounded-sm bg-sunken text-ink hover:bg-line'
            : 'grid size-7 place-items-center rounded-sm text-muted hover:bg-sunken hover:text-ink'
        "
        [menu]="panel.menu"
        [attr.aria-label]="'print.menu' | transloco"
        [attr.title]="'print.menu' | transloco"
      >
        <crisol-icon name="print" [size]="boxed() ? 18 : 15" />
      </button>
      <crisol-menu-panel #panel width="w-60" [align]="boxed() ? 'end' : 'start'" (itemSelected)="choose($event)">
        @for (report of reports(); track report.id) {
          <crisol-menu-item [value]="report.id.toString()">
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
  private readonly reportApi = inject(ReportApi);
  private readonly printer = inject(ReportPrinter);

  readonly model = input.required<string>();
  readonly ids = input.required<readonly number[]>();
  readonly boxed = input(false);
  /** In a form: reports for several records only (`multi`) are left out, as Odoo does. */
  readonly singleRecord = input(false);

  private readonly query = injectQuery(() => ({
    ...this.reportApi.reportsQuery(this.model(), this.ids()),
    enabled: this.model() !== '' && this.ids().length > 0,
  }));

  protected readonly reports = computed(() =>
    (this.query.data() ?? []).filter((report) => !(this.singleRecord() && report.multi)),
  );

  protected choose(value: string | undefined): void {
    const report = this.reports().find((candidate) => candidate.id.toString() === value);
    if (report) {
      void this.printer.print(report, this.ids());
    }
  }
}
