export interface ReportAction {
  id: number;
  xml_id: string | false;
  name: string;
  report_name: string;
  report_type: string;
  multi: boolean;
}
