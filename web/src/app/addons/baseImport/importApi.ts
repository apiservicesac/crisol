import { Injectable, inject } from '@angular/core';
import { ContentApi } from '../../core/api/contentApi';
import { RecordApi } from '../../core/api/recordApi';
import { ServerJson } from '../../core/api/serverJson';
import type { ImportPreview, ImportResult } from './importPreview';

export interface ImportOptions {
  separator: string;
  has_headers: boolean;
}

@Injectable({ providedIn: 'root' })
export class ImportApi {
  static readonly wizardModel = 'base_import.import';

  private readonly contentApi = inject(ContentApi);
  private readonly recordApi = inject(RecordApi);

  async upload(file: File): Promise<number> {
    const [attachment] = await this.contentApi.uploadAttachments([file], null);
    return attachment?.id ?? 0;
  }

  async preview(model: string, attachmentId: number, options: ImportOptions): Promise<ImportPreview> {
    return ServerJson.trustServerJson<ImportPreview>(
      await this.recordApi.call(ImportApi.wizardModel, 'parse_preview', [], {
        res_model: model,
        attachment_id: attachmentId,
        options,
      }),
    );
  }

  async run(
    model: string,
    attachmentId: number,
    options: ImportOptions,
    fields: (string | null)[],
    dryrun: boolean,
  ): Promise<ImportResult> {
    return ServerJson.trustServerJson<ImportResult>(
      await this.recordApi.call(ImportApi.wizardModel, 'execute_import', [], {
        res_model: model,
        attachment_id: attachmentId,
        options,
        fields,
        dryrun,
      }),
    );
  }
}
