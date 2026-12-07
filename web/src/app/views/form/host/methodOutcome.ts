/** A method run from a form button: the record it ran on and what it answered. */
export interface MethodOutcome {
  recordId: number;
  result: unknown;
}
