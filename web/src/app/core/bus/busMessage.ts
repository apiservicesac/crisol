export interface BusMessage {
  id?: number;
  channel?: string;
  type: string;
  payload?: unknown;
}
