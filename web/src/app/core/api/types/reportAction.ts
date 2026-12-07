/** A report of the Print menu (`ir.actions.report` bound to the model). */
export interface ReportAction {
  id: number;
  /** External identifier (`base.report_partner`), false for reports created through the API. */
  xml_id: string | false;
  name: string;
  report_name: string;
  /** `qweb-html`, `qweb-pdf` or `qweb-pdf-<engine>`. */
  report_type: string;
  multi: boolean;
}
