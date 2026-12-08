import { Injectable, inject } from '@angular/core';
import { ApiClient } from '../../../core/api/apiClient';
import { ServerJson } from '../../../core/api/serverJson';
import type { FileResponse } from '../../../core/api/types/fileResponse';
import { SampleBackend } from './sampleBackend';
import { SampleTranslator } from './sampleTranslator';

/** The API client of the design catalog's screens: every request is answered by the sample backend, in memory. */
@Injectable()
export class SampleApiClient extends ApiClient {
  private readonly backend = inject(SampleBackend);
  private readonly translator = inject(SampleTranslator);

  override get<Result>(path: string): Promise<Result> {
    return this.respond<Result>('GET', path, null);
  }

  override post<Result>(path: string, body: unknown): Promise<Result> {
    return this.respond<Result>('POST', path, body);
  }

  override postForm<Result>(path: string): Promise<Result> {
    return this.respond<Result>('POST', path, null);
  }

  override getFile(): Promise<FileResponse> {
    return Promise.resolve({ kind: 'accepted', jobId: null });
  }

  private respond<Result>(method: string, path: string, body: unknown): Promise<Result> {
    const answer = this.translator.translate(this.backend.answer(method, path, body));
    return Promise.resolve(ServerJson.trustServerJson<Result>(structuredClone(answer)));
  }
}
