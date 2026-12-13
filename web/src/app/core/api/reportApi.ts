import { Injectable, inject } from '@angular/core';
import { QueryKeys } from './queryKeys';
import { queryOptions } from '@tanstack/angular-query';
import { ApiClient } from './apiClient';
import type { FileResponse } from './types/fileResponse';
import type { PrintJob } from './types/printJob';
import type { ReportAction } from './types/reportAction';

@Injectable({ providedIn: 'root' })
export class ReportApi {
  private readonly client = inject(ApiClient);

  reportsQuery(model: string, ids: readonly number[]) {
    return queryOptions({
      queryKey: QueryKeys.reports(model, ids),
      queryFn: () =>
        this.client.get<ReportAction[]>(`/reports?model=${encodeURIComponent(model)}&ids=${ids.join(',')}`),
      staleTime: 60_000,
    });
  }

  print(report: ReportAction, converter: string, ids: readonly number[]): Promise<FileResponse> {
    return this.client.postFile(
      '/reports/print',
      { report: report.xml_id || report.report_name, converter, ids },
      report.name,
    );
  }

  job(jobId: number): Promise<PrintJob> {
    return this.client.get<PrintJob>(`/reports/jobs/${jobId}`);
  }

  jobFile(jobId: number, fallbackName: string): Promise<FileResponse> {
    return this.client.getFile(`/reports/jobs/${jobId}/content`, fallbackName);
  }
}
