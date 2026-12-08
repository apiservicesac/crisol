/** What Search More... looks among: the related model, the field's name and what was typed. */
export interface SelectRecordRequest {
  model: string;
  title: string;
  query: string;
}
