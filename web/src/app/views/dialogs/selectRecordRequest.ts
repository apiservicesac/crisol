/**
 * What Search more… looks among: the related model, the field's name, what was typed, whether several records are
 * picked (a many2many) and the records already linked, left out.
 */
export interface SelectRecordRequest {
  model: string;
  title: string;
  query: string;
  multiple?: boolean;
  excludedIds?: readonly number[];
}
