export interface ArchElement {
  tag: string;
  attrs: Record<string, string | undefined>;
  children: ArchNode[];
}

export interface ArchText {
  text: string;
}

export type ArchNode = ArchElement | ArchText;

/** A view type of the arch endpoint: `list`, `form`, `kanban`, `search`, or one an addon brings. */
export type ViewType = string;

export interface ViewDescription {
  xml_id: string | null;
  arch: ArchElement;
}
