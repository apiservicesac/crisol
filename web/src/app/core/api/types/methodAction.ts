/**
 * What a model method may answer to tell the client what to do next, as Odoo's action dictionaries: open a window
 * action (in a dialog when `target` is `new`), close the dialog, or reload the page.
 */
export interface WindowActionResult {
  type: 'ir.actions.act_window';
  res_model: string;
  res_id?: number | false | null;
  name?: string;
  target?: string;
  context?: Record<string, unknown>;
  /** `[[view, type]]`: the view is the external identifier of a form view, or false for the primary one. */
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
