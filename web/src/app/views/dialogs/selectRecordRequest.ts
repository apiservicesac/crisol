export interface SelectRecordRequest {
  model: string;
  title: string;
  query: string;
  multiple?: boolean;
  excludedIds?: readonly number[];
}
