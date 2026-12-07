/** A job printing many records: its state and whether its file is ready. */
export interface PrintJob {
  state: string;
  error: string | false;
  ready: boolean;
}
