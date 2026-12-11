export interface ArchElement {
  tag: string;
  attrs: Record<string, string | undefined>;
  children: ArchNode[];
}

export interface ArchText {
  text: string;
}

export type ArchNode = ArchElement | ArchText;

export type ViewType = string;

export interface ViewDescription {
  xml_id: string | null;
  arch: ArchElement;
}
