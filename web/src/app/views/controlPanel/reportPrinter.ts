import { Injectable, inject } from '@angular/core';
import { TranslocoService } from '@jsverse/transloco';
import { ErrorDescriber } from '../../core/api/errorDescriber';
import { isRecordObject } from '../../core/api/narrow';
import { ReportApi } from '../../core/api/reportApi';
import type { FileResponse } from '../../core/api/types/fileResponse';
import type { ReportAction } from '../../core/api/types/reportAction';
import { ToastStore } from '../../design/toast/toastStore';

/**
 * Prints records with a report: a PDF downloads, an HTML report opens in a new tab. Many records print in a job on
 * the server; the client tells the user, asks until the file is ready and downloads it then.
 */
@Injectable({ providedIn: 'root' })
export class ReportPrinter {
  static readonly pdfTypePrefix = 'qweb-pdf';
  static readonly pollMilliseconds = 2000;
  static readonly maxPolls = 900;

  private readonly reportApi = inject(ReportApi);
  private readonly toastStore = inject(ToastStore);
  private readonly transloco = inject(TranslocoService);
  private readonly errorDescriber = inject(ErrorDescriber);

  async print(report: ReportAction, ids: readonly number[]): Promise<void> {
    const converter = report.report_type.startsWith(ReportPrinter.pdfTypePrefix) ? 'pdf' : 'html';
    try {
      const response = await this.reportApi.print(report, converter, ids);
      if (response.kind === 'accepted') {
        const jobId = isRecordObject(response.body) ? response.body['job_id'] : null;
        if (typeof jobId === 'number') {
          this.toastStore.show('neutral', this.transloco.translate('print.queued', { count: ids.length }));
          await this.await(jobId, report.name, converter);
        }
        return;
      }
      this.deliver(response, converter);
    } catch (error) {
      this.toastStore.show('danger', this.errorDescriber.describe(error));
    }
  }

  /** Asks for the job until its file is ready (then downloads it) or it failed. */
  private async await(jobId: number, name: string, converter: string): Promise<void> {
    for (let poll = 0; poll < ReportPrinter.maxPolls; poll++) {
      await new Promise((resolve) => setTimeout(resolve, ReportPrinter.pollMilliseconds));
      const job = await this.reportApi.job(jobId);
      if (job.ready) {
        this.deliver(await this.reportApi.jobFile(jobId, name), converter);
        this.toastStore.show('success', this.transloco.translate('print.ready'));
        return;
      }
      if (job.state === 'failed' || job.state === 'cancelled') {
        this.toastStore.show('danger', this.transloco.translate('print.failed', { error: job.error || '' }));
        return;
      }
    }
  }

  private deliver(response: FileResponse, converter: string): void {
    if (response.kind !== 'file') {
      return;
    }
    const url = URL.createObjectURL(response.blob);
    if (converter === 'html') {
      window.open(url, '_blank', 'noopener');
    } else {
      const link = document.createElement('a');
      link.href = url;
      link.download = response.filename;
      link.click();
    }
    setTimeout(() => {
      URL.revokeObjectURL(url);
    }, 60_000);
  }
}
