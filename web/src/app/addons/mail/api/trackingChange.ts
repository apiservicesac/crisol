export interface TrackingChange {
  id: number;
  field_label: string | false;
  field_type: string;
  old_value: string | number | boolean;
  new_value: string | number | boolean;
}
