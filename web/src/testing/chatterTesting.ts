import { TestBed, type ComponentFixture } from '@angular/core/testing';
import { provideRouter } from '@angular/router';
import { TranslocoTestingModule } from '@jsverse/transloco';
import { QueryClient, provideTanStackQuery } from '@tanstack/angular-query';
import type { ThreadData } from '../app/core/api/types/threadData';

/** A request the fake server received: its path under `/api/v1` and its JSON body. */
export interface ReceivedRequest {
  path: string;
  body: unknown;
}

/** Answers of the fake server by path under `/api/v1`; a missing path answers 404. */
export type FakeRoutes = Record<string, (body: unknown) => unknown>;

/** The thread data of a contact with one tracked change, one note and one planned activity. */
export function sampleThread(): ThreadData {
  return {
    can_write: true,
    is_follower: true,
    partner_id: 3,
    followers: [{ id: 1, partner_id: 3, name: 'Ana Torres', email: 'ana@example.com', is_active: true }],
    activities: [
      {
        id: 4,
        activity_type: [2, 'Call'],
        activity_category: 'phonecall',
        icon: 'fa-phone',
        summary: 'Confirm the order',
        note: false,
        date_deadline: new Date().toISOString().slice(0, 10),
        state: 'today',
        user: [2, 'Ana Torres'],
        create_user: [2, 'Ana Torres'],
        create_date: '2026-12-06T10:00:00Z',
      },
    ],
    messages: [
      {
        id: 11,
        date: '2026-12-06T15:00:00Z',
        body: false,
        subject: false,
        message_type: 'notification',
        subtype: { id: 2, name: 'Note', internal: true },
        is_note: true,
        author: [3, 'Ana Torres'],
        email_from: false,
        activity_type: false,
        attachments: [],
        tracking: [{ id: 1, field_label: 'Phone', field_type: 'char', old_value: false, new_value: '+51 1 555' }],
      },
      {
        id: 10,
        date: '2026-12-06T14:00:00Z',
        body: '<p>Call them back</p>',
        subject: false,
        message_type: 'comment',
        subtype: { id: 2, name: 'Note', internal: true },
        is_note: true,
        author: [3, 'Ana Torres'],
        email_from: false,
        activity_type: false,
        attachments: [{ id: 5, name: 'offer.pdf', mimetype: 'application/pdf', file_size: 10, checksum: 'a' }],
        tracking: [],
      },
    ],
  };
}

/** Configures the test bed with a fake server answering `routes`; answers the requests it gets. */
export function configureChatter(routes: FakeRoutes): ReceivedRequest[] {
  const received: ReceivedRequest[] = [];
  globalThis.fetch = (input: RequestInfo | URL, init: RequestInit = {}) => {
    const url = input instanceof Request ? input.url : String(input);
    const path = url.replace('/api/v1', '').split('?')[0] ?? '';
    const body: unknown = typeof init.body === 'string' ? JSON.parse(init.body) : null;
    received.push({ path, body });
    const answer = routes[path];
    return Promise.resolve(
      answer
        ? new Response(JSON.stringify(answer(body)), { status: 200 })
        : new Response(JSON.stringify({ error: { code: 'not_found', message: 'not found' } }), { status: 404 }),
    );
  };
  TestBed.configureTestingModule({
    imports: [TranslocoTestingModule.forRoot({ langs: { es: {} }, translocoConfig: { defaultLang: 'es' } })],
    providers: [provideRouter([]), provideTanStackQuery(() => new QueryClient())],
  });
  return received;
}

/** Waits for the fake server's answers and the renders they cause. */
export async function settle(fixture: ComponentFixture<unknown>): Promise<void> {
  for (let round = 0; round < 5; round++) {
    await fixture.whenStable();
    await new Promise((resolve) => setTimeout(resolve));
  }
  await fixture.whenStable();
}

export function text(fixture: ComponentFixture<unknown>): string {
  const element: unknown = fixture.nativeElement;
  return element instanceof HTMLElement ? element.textContent.replace(/\s+/g, ' ') : '';
}
