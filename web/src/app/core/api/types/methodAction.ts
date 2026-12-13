import type { MethodActionType } from './methodActionType';

export interface WindowActionResult {
  type: typeof MethodActionType.window;
  res_model: string;
  res_id?: number | false | null;
  name?: string;
  target?: string;
  context?: Record<string, unknown>;
  views?: [string | number | false, string][];
}

export interface ClientActionResult {
  type: typeof MethodActionType.client;
  tag: string;
  params?: Record<string, unknown>;
}

export interface CloseActionResult {
  type: typeof MethodActionType.close;
}

export type MethodAction = WindowActionResult | ClientActionResult | CloseActionResult;
