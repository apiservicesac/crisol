import { computed, inject } from '@angular/core';
import { injectQuery } from '@tanstack/angular-query';
import { ReportApi } from '../../core/api/reportApi';
import type { ReportAction } from '../../core/api/types/reportAction';
import { ReportPrinter } from './reportPrinter';

export class ReportChoices {
  private static readonly valuePrefix = 'report:';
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

  print(value: string): boolean {
    const report = this.reports().find((candidate) => ReportChoices.value(candidate) === value);
    if (report) {
      void this.printer.print(report, this.ids());
    }
    return report !== undefined;
  }
}
