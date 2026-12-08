/** A request the fake server received: its method, path under `/api/v1`, query, headers and JSON body. */
export interface ReceivedRequest {
  method: string;
  path: string;
  query: URLSearchParams;
  headers: Headers;
  body: unknown;
}

/** An answer with its own status or headers; any other value a route returns is a `200` JSON body. */
export class FakeAnswer {
  constructor(
    readonly status: number,
    readonly body: unknown = null,
    readonly headers: Record<string, string> = {},
  ) {}

  static error(status: number, code: string, message: string): FakeAnswer {
    return new FakeAnswer(status, { error: { code, message } });
  }
}

export type FakeRoute = (body: unknown, request: ReceivedRequest) => unknown;

/**
 * The server of the unit tests: `fetch` answered by routes keyed by path under `/api/v1` (`/models/res.partner/read`),
 * at once or when the promise a route returns resolves. A path without a route answers 404, and every request is
 * kept in `received`.
 */
export class FakeServer {
  readonly received: ReceivedRequest[] = [];

  constructor(private readonly routes: Record<string, FakeRoute>) {}

  /** Replaces `fetch` with this server until the test ends (`vi.unstubAllGlobals`). */
  install(): this {
    vi.stubGlobal('fetch', (input: RequestInfo | URL, init: RequestInit = {}) => this.answer(input, init));
    return this;
  }

  /** The bodies of the requests made to a path, in order. */
  bodies(path: string): unknown[] {
    return this.received.filter((request) => request.path === path).map((request) => request.body);
  }

  route(path: string, route: FakeRoute): void {
    this.routes[path] = route;
  }

  private async answer(input: RequestInfo | URL, init: RequestInit): Promise<Response> {
    const url = new URL(input instanceof Request ? input.url : String(input), 'http://localhost');
    const path = url.pathname.replace('/api/v1', '');
    const request: ReceivedRequest = {
      method: init.method ?? 'GET',
      path,
      query: url.searchParams,
      headers: new Headers(init.headers),
      body: typeof init.body === 'string' ? JSON.parse(init.body) : (init.body ?? null),
    };
    this.received.push(request);
    const route = this.routes[path];
    // A route may answer later, with a promise.
    const answer: unknown = await (route
      ? route(request.body, request)
      : FakeAnswer.error(404, 'not_found', 'not found'));
    const response =
      answer instanceof FakeAnswer
        ? new Response(answer.status === 204 ? null : JSON.stringify(answer.body), {
            status: answer.status,
            headers: answer.headers,
          })
        : new Response(JSON.stringify(answer), { status: 200 });
    return response;
  }
}
