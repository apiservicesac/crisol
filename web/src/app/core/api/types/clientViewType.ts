/** View types the web client draws itself instead of from an arch (`docs/08-permissions.md`). */
export type ClientViewType = 'field_matrix' | 'access_explain';

export const clientViewTypes: readonly ClientViewType[] = ['field_matrix', 'access_explain'];

export function isClientViewType(mode: string): mode is ClientViewType {
  return clientViewTypes.some((viewType) => viewType === mode);
}
