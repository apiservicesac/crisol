import { computed, inject } from '@angular/core';
import { injectQuery } from '@tanstack/angular-query';
import { ReportApi } from '../../core/api/reportApi';
import type { ReportAction } from '../../core/api/types/reportAction';
import { ReportPrinter } from './reportPrinter';

/**
 * The reports a menu offers to print the current record or the selected ones. Built in a component's injection
 * context, from signals of the model, the record ids and whether only one record is printed (a form leaves out the
 * reports for several records only, `multi`, as Odoo does).
 */
export class ReportChoices {
  private static readonly valuePrefix = 'report:';
  /** The menu value of a report. */
  static readonly value = (report: ReportAction): string => `${ReportChoices.valuePrefix}${report.id}`;
  private readonly reportApi = inject(ReportApi);
  private readonly printer = inject(ReportPrinter);
  private readonly query;

  readonly reports;

  constructor(
    private readonly model: () => string,
    private readonly ids: () => readonly number[],
    singleRecord: () => boolean,
  ) {
    this.query = injectQuery(() => ({
      ...this.reportApi.reportsQuery(this.model(), this.ids()),
      enabled: this.model() !== '' && this.ids().length > 0,
    }));
    this.reports = computed<ReportAction[]>(() =>
      (this.query.data() ?? []).filter((report) => !(singleRecord() && report.multi)),
    );
  }

  /** Prints the records with the report of this menu value (`ReportChoices.value`); false for another value. */
  print(value: string): boolean {
    const report = this.reports().find((candidate) => ReportChoices.value(candidate) === value);
    if (report) {
      void this.printer.print(report, this.ids());
    }
    return report !== undefined;
  }
}
