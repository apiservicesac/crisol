export interface WindowActionResult {
  type: 'ir.actions.act_window';
  res_model: string;
  res_id?: number | false | null;
  name?: string;
  target?: string;
  context?: Record<string, unknown>;
  views?: [string | number | false, string][];
}

export interface ClientActionResult {
  type: 'ir.actions.client';
  tag: string;
  params?: Record<string, unknown>;
}

export interface CloseActionResult {
  type: 'ir.actions.act_window_close';
}

export type MethodAction = WindowActionResult | ClientActionResult | CloseActionResult;
