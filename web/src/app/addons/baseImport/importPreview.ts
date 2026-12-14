export interface ImportPreview {
  headers: string[];
  matches: (string | null)[];
  preview: string[][];
  row_count: number;
  fields: string[];
}

export interface ImportMessage {
  row: number;
  field: string | null;
  message: string;
}

export interface ImportResult {
  ids: number[];
  messages: ImportMessage[];
}
