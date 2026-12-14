export interface Composition {
  model: string;
  recordId: number;
  subject: string;
  body: string;
  partnerIds: number[];
  attachmentIds: number[];
  templateId: number | null;
}

export interface RenderedComposition {
  subject: string;
  body: string;
  partners: [number, string][];
  attachments: ComposerAttachment[];
}

export interface ComposerAttachment {
  id: number;
  name: string;
  mimetype: string | false;
}

export interface CompositionTemplate {
  id: number;
  name: string;
}
