import { Injectable, inject } from '@angular/core';
import { QueryKeys } from './queryKeys';
import { queryOptions } from '@tanstack/angular-query';
import { ApiClient } from './apiClient';
import type { FileResponse } from './types/fileResponse';
import type { PrintJob } from './types/printJob';
import type { ReportAction } from './types/reportAction';

/** The Print menu's reports and their files (docs/13-reports.md). */
@Injectable({ providedIn: 'root' })
export class ReportApi {
  private readonly client = inject(ApiClient);

  /** The reports of a model the user may print, for these records (a report's domain may leave some out). */
  reportsQuery(model: string, ids: readonly number[]) {
    return queryOptions({
      queryKey: QueryKeys.reports(model, ids),
      queryFn: () =>
        this.client.get<ReportAction[]>(`/reports?model=${encodeURIComponent(model)}&ids=${ids.join(',')}`),
      staleTime: 60_000,
    });
  }

  /** Prints records as `pdf` or `html`; many records answer a job instead of the file. */
  print(report: ReportAction, converter: string, ids: readonly number[]): Promise<FileResponse> {
    const reference = encodeURIComponent(report.xml_id || report.report_name);
    return this.client.getFile(`/report/${converter}/${reference}?ids=${ids.join(',')}`, report.name);
  }

  job(jobId: number): Promise<PrintJob> {
    return this.client.get<PrintJob>(`/report/jobs/${jobId}`);
  }

  jobFile(jobId: number, fallbackName: string): Promise<FileResponse> {
    return this.client.getFile(`/report/jobs/${jobId}/content`, fallbackName);
  }
}
