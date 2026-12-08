/** Chatter entries of one local day, under its separator. */
export interface ChatterDay<Entry> {
  key: string;
  label: string;
  entries: Entry[];
}
