import { Injectable, signal } from '@angular/core';
import { ServerJson } from '../api/serverJson';
import type { BusMessage } from './busMessage';

type BusListener = (message: BusMessage) => void;

@Injectable({ providedIn: 'root' })
export class BusService {
  static readonly path = '/api/v1/websocket';
  private static readonly firstRetryMilliseconds = 1000;
  private static readonly lastRetryMilliseconds = 30_000;

  private readonly channels = new Map<string, number>();
  private readonly listeners = new Map<string, Set<BusListener>>();
  private socket: WebSocket | null = null;
  private retryMilliseconds = BusService.firstRetryMilliseconds;
  private retryTimer: ReturnType<typeof setTimeout> | null = null;
  private lastId = 0;
  private running = false;

  readonly connected = signal(false);

  start(): void {
    if (this.running || typeof WebSocket === 'undefined') {
      return;
    }
    this.running = true;
    this.connect();
  }

  stop(): void {
    this.running = false;
    if (this.retryTimer !== null) {
      clearTimeout(this.retryTimer);
      this.retryTimer = null;
    }
    this.socket?.close();
    this.socket = null;
    this.connected.set(false);
  }

  subscribe(channel: string): () => void {
    this.channels.set(channel, (this.channels.get(channel) ?? 0) + 1);
    this.start();
    this.sendSubscriptions();
    return () => {
      const count = (this.channels.get(channel) ?? 1) - 1;
      if (count > 0) {
        this.channels.set(channel, count);
      } else {
        this.channels.delete(channel);
      }
      this.sendSubscriptions();
    };
  }

  on(type: string, listener: BusListener): () => void {
    const listeners = this.listeners.get(type) ?? new Set<BusListener>();
    listeners.add(listener);
    this.listeners.set(type, listeners);
    this.start();
    return () => listeners.delete(listener);
  }

  private connect(): void {
    const scheme = location.protocol === 'https:' ? 'wss' : 'ws';
    const socket = new WebSocket(`${scheme}://${location.host}${BusService.path}`);
    this.socket = socket;
    socket.addEventListener('open', () => {
      this.connected.set(true);
      this.retryMilliseconds = BusService.firstRetryMilliseconds;
      this.sendSubscriptions();
    });
    socket.addEventListener('message', (event: MessageEvent<unknown>) => {
      this.receive(event.data);
    });
    socket.addEventListener('close', () => {
      this.connected.set(false);
      if (this.socket === socket) {
        this.socket = null;
        this.retry();
      }
    });
  }

  private retry(): void {
    if (!this.running) {
      return;
    }
    this.retryTimer = setTimeout(() => {
      this.retryTimer = null;
      if (this.running) {
        this.connect();
      }
    }, this.retryMilliseconds);
    this.retryMilliseconds = Math.min(this.retryMilliseconds * 2, BusService.lastRetryMilliseconds);
  }

  private sendSubscriptions(): void {
    if (this.socket?.readyState !== WebSocket.OPEN) {
      return;
    }
    this.socket.send(JSON.stringify({ event: 'subscribe', channels: [...this.channels.keys()], last: this.lastId }));
  }

  private receive(data: unknown): void {
    if (typeof data !== 'string') {
      return;
    }
    const parsed: unknown = JSON.parse(data);
    if (!ServerJson.isRecordObject(parsed) || typeof parsed['type'] !== 'string') {
      return;
    }
    const message = ServerJson.trustServerJson<BusMessage>(parsed);
    if (typeof message.id === 'number') {
      this.lastId = Math.max(this.lastId, message.id);
    }
    for (const listener of this.listeners.get(message.type) ?? []) {
      listener(message);
    }
  }
}
