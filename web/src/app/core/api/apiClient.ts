import { Injectable, inject } from '@angular/core';
import { Router } from '@angular/router';
import { DeveloperModeStore } from '../preferences/developerModeStore';
import { ActiveCompaniesStore } from '../session/activeCompaniesStore';
import { SimulationStore } from '../session/simulationStore';
import { ApiError } from './apiError';
import { ContentDisposition } from './contentDisposition';
import { PendingRequests } from './pendingRequests';
import { ServerJson } from './serverJson';
import type { FileResponse } from './types/fileResponse';

@Injectable({ providedIn: 'root' })
export class ApiClient {
  private readonly router = inject(Router);
  private readonly simulation = inject(SimulationStore);
  private readonly developerMode = inject(DeveloperModeStore);
  private readonly activeCompanies = inject(ActiveCompaniesStore);
  private readonly pendingRequests = inject(PendingRequests);

  get<Result>(path: string): Promise<Result> {
    return this.request<Result>('GET', path);
  }

  post<Result>(path: string, body: unknown): Promise<Result> {
    return this.request<Result>('POST', path, body);
  }

  postForm<Result>(path: string, form: FormData): Promise<Result> {
    return this.send<Result>('POST', path, {}, form);
  }

  getFile(path: string, fallbackName: string): Promise<FileResponse> {
    return this.readFile(fallbackName, () => this.perform('GET', path, {}));
  }

  postFile(path: string, body: unknown, fallbackName: string): Promise<FileResponse> {
    return this.readFile(fallbackName, () =>
      this.perform('POST', path, { 'Content-Type': 'application/json' }, JSON.stringify(body)),
    );
  }

  private readFile(fallbackName: string, send: () => Promise<Response>): Promise<FileResponse> {
    return this.pendingRequests.track(async () => {
      const response = await send();
      if (response.status === 202) {
        const body: unknown = await response.json();
        const jobId = ServerJson.isRecordObject(body) ? body['job_id'] : null;
        return { kind: 'accepted', jobId: typeof jobId === 'number' ? jobId : null };
      }
      return {
        kind: 'file',
        blob: await response.blob(),
        filename: ContentDisposition.contentDispositionName(response.headers.get('Content-Disposition'), fallbackName),
      };
    });
  }

  private request<Result>(method: string, path: string, body?: unknown): Promise<Result> {
    return body === undefined
      ? this.send<Result>(method, path, {})
      : this.send<Result>(method, path, { 'Content-Type': 'application/json' }, JSON.stringify(body));
  }

  private send<Result>(
    method: string,
    path: string,
    headers: Record<string, string>,
    body?: BodyInit,
  ): Promise<Result> {
    return this.pendingRequests.track(async () => {
      const response = await this.perform(method, path, headers, body);
      return ServerJson.trustServerJson<Result>(response.status === 204 ? undefined : await response.json());
    });
  }

  private async perform(
    method: string,
    path: string,
    headers: Record<string, string>,
    body?: BodyInit,
  ): Promise<Response> {
    let response: Response;
    const simulated = this.simulation.user();
    if (simulated) {
      headers[SimulationStore.header] = String(simulated.id);
    }
    const companies = this.activeCompanies.headerValue();
    if (companies !== null) {
      headers[ActiveCompaniesStore.header] = companies;
    }
    if (this.developerMode.enabled()) {
      headers[DeveloperModeStore.header] = DeveloperModeStore.headerValue;
    }
    try {
      response = await fetch(`/api/v1${path}`, {
        method,
        credentials: 'same-origin',
        headers,
        ...(body === undefined ? {} : { body }),
      });
    } catch {
      throw new ApiError(0, 'network', 'network');
    }
    if (response.ok) {
      return response;
    }
    const error = await this.readError(response);
    if (error.isUnauthorized && !path.startsWith('/session')) {
      void this.router.navigate(['/login'], { queryParams: { redirect: this.router.url } });
    }
    throw error;
  }

  private async readError(response: Response): Promise<ApiError> {
    const json: unknown = await response.json().catch(() => null);
    const error = ServerJson.isRecordObject(json) && ServerJson.isRecordObject(json['error']) ? json['error'] : {};
    const code = typeof error['code'] === 'string' ? error['code'] : 'internal';
    const message = typeof error['message'] === 'string' ? error['message'] : response.statusText;
    return new ApiError(response.status, code, message);
  }
}
