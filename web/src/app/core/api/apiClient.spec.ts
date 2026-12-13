import { TestBed } from '@angular/core/testing';
import { Router } from '@angular/router';
import { ComponentTesting } from '../../../testing/componentTesting';
import { FakeAnswer, FakeServer } from '../../../testing/fakeServer';
import { DeveloperModeStore } from '../preferences/developerModeStore';
import { SimulationStore } from '../session/simulationStore';
import { ApiClient } from './apiClient';
import { ApiError } from './apiError';
import { PendingRequests } from './pendingRequests';

describe('ApiClient', () => {
  let server: FakeServer;

  beforeEach(() => {
    server = new FakeServer({
      '/models/res.partner/read': () => ({ records: [{ id: 5, name: 'Ana' }] }),
      '/session/logout': () => new FakeAnswer(204),
      '/models/res.partner/write': () => FakeAnswer.error(422, 'validation', 'The email is not valid.'),
      '/models/res.partner/unlink': () => new FakeAnswer(500, 'not json'),
      '/models/res.partner/search_read': () => FakeAnswer.error(401, 'not_authenticated', 'Log in.'),
      '/session': () => FakeAnswer.error(401, 'not_authenticated', 'Log in.'),
      '/reports/print': (body) =>
        JSON.stringify(body) === JSON.stringify({ report: 'base.report_partner', converter: 'pdf', ids: [1, 2] })
          ? new FakeAnswer(202, { job_id: 9 })
          : new FakeAnswer(200, 'pdf', { 'Content-Disposition': "attachment; filename*=UTF-8''Contacto%20Ana.pdf" }),
    }).install();
    ComponentTesting.configure();
  });

  afterEach(() => {
    vi.unstubAllGlobals();
    localStorage.clear();
    sessionStorage.clear();
  });

  it('posts JSON with the session cookie and reads the JSON answer', async () => {
    const answer = await TestBed.inject(ApiClient).post<{ records: unknown[] }>('/models/res.partner/read', {
      ids: [5],
      fields: ['name'],
    });
    expect(answer.records).toEqual([{ id: 5, name: 'Ana' }]);
    const [request] = server.received;
    expect(request?.method).toBe('POST');
    expect(request?.headers.get('Content-Type')).toBe('application/json');
    expect(request?.body).toEqual({ ids: [5], fields: ['name'] });
  });

  it('counts every request, JSON or file, until it is answered', async () => {
    const pending = TestBed.inject(PendingRequests);
    const client = TestBed.inject(ApiClient);
    const read = client.post('/models/res.partner/read', { ids: [5], fields: ['name'] });
    const failing = client.post('/models/res.partner/write', {}).catch(() => null);
    const file = client.postFile(
      '/reports/print',
      { report: 'base.report_partner', converter: 'pdf', ids: [1] },
      'report.pdf',
    );
    expect(pending.active()).toBe(true);
    await Promise.all([read, failing, file]);
    expect(pending.active()).toBe(false);
  });

  it('answers nothing for a 204', async () => {
    await expect(TestBed.inject(ApiClient).post('/session/logout', {})).resolves.toBeUndefined();
  });

  it('turns an error answer into an ApiError with its code and message', async () => {
    const failure = TestBed.inject(ApiClient).post('/models/res.partner/write', {});
    await expect(failure).rejects.toEqual(new ApiError(422, 'validation', 'The email is not valid.'));
    const unreadable = await TestBed.inject(ApiClient)
      .post('/models/res.partner/unlink', {})
      .catch((error: unknown) => error);
    expect(unreadable).toBeInstanceOf(ApiError);
    expect(unreadable).toMatchObject({ status: 500, code: 'internal' });
  });

  it('reports a network failure as such', async () => {
    vi.stubGlobal('fetch', () => Promise.reject(new TypeError('Failed to fetch')));
    const error = await TestBed.inject(ApiClient)
      .get('/navigation')
      .catch((failure: unknown) => failure);
    expect(error).toBeInstanceOf(ApiError);
    expect(error instanceof ApiError && error.isNetwork).toBe(true);
  });

  it('leads to the login on a 401, except for the session itself', async () => {
    const router = TestBed.inject(Router);
    const navigate = vi.spyOn(router, 'navigate').mockResolvedValue(true);
    const client = TestBed.inject(ApiClient);
    await client.get('/session').catch(() => undefined);
    expect(navigate).not.toHaveBeenCalled();
    await client.post('/models/res.partner/search_read', {}).catch(() => undefined);
    expect(navigate).toHaveBeenCalledWith(['/login'], { queryParams: { redirect: '/' } });
  });

  it('sends the simulated user and developer mode headers while they are on', async () => {
    TestBed.inject(SimulationStore).start({ id: 7, name: 'Demo' });
    TestBed.inject(DeveloperModeStore).set(true);
    await TestBed.inject(ApiClient).post('/models/res.partner/read', {});
    const [request] = server.received;
    expect(request?.headers.get(SimulationStore.header)).toBe('7');
    expect(request?.headers.get(DeveloperModeStore.header)).toBe('1');
  });

  it('reads a file with its name, or the print job a 202 names', async () => {
    const client = TestBed.inject(ApiClient);
    const file = await client.postFile(
      '/reports/print',
      { report: 'base.report_partner', converter: 'pdf', ids: [1] },
      'Contact',
    );
    expect(file).toMatchObject({ kind: 'file', filename: 'Contacto Ana.pdf' });
    const job = await client.postFile(
      '/reports/print',
      { report: 'base.report_partner', converter: 'pdf', ids: [1, 2] },
      'Contact',
    );
    expect(job).toEqual({ kind: 'accepted', jobId: 9 });
  });
});
