import { TestBed } from '@angular/core/testing';
import { BusService } from './busService';

class FakeSocket {
  static readonly OPEN = 1;
  static last: FakeSocket | null = null;
  readyState = 0;
  readonly sent: string[] = [];
  private readonly handlers = new Map<string, ((event: { data?: unknown }) => void)[]>();

  constructor(readonly url: string) {
    FakeSocket.last = this;
  }

  addEventListener(type: string, handler: (event: { data?: unknown }) => void): void {
    this.handlers.set(type, [...(this.handlers.get(type) ?? []), handler]);
  }

  send(data: string): void {
    this.sent.push(data);
  }

  close(): void {
    this.readyState = 3;
  }

  open(): void {
    this.readyState = FakeSocket.OPEN;
    this.emit('open', {});
  }

  emit(type: string, event: { data?: unknown }): void {
    for (const handler of this.handlers.get(type) ?? []) {
      handler(event);
    }
  }
}

describe('BusService', () => {
  beforeEach(() => {
    vi.stubGlobal('WebSocket', FakeSocket);
  });

  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it('subscribes its channels on open and hands each event to the listeners of its type', () => {
    const bus = TestBed.inject(BusService);
    const received: unknown[] = [];
    bus.on('mail.thread/updated', (message) => received.push(message.payload));
    const unsubscribe = bus.subscribe('record:res.partner:7');
    const socket = FakeSocket.last;
    expect(socket?.url).toContain('/api/v1/websocket');
    socket?.open();
    expect(JSON.parse(socket?.sent.at(-1) ?? '{}')).toEqual({
      event: 'subscribe',
      channels: ['record:res.partner:7'],
      last: 0,
    });
    socket?.emit('message', {
      data: JSON.stringify({
        id: 12,
        channel: 'record:res.partner:7',
        type: 'mail.thread/updated',
        payload: { part: 'messages' },
      }),
    });
    expect(received).toEqual([{ part: 'messages' }]);
    unsubscribe();
    expect(JSON.parse(socket?.sent.at(-1) ?? '{}')).toEqual({ event: 'subscribe', channels: [], last: 12 });
    bus.stop();
  });
});
