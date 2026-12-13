import type { ArchNode } from './archNode';

export interface ArchElement {
  tag: string;
  attrs: Record<string, string | undefined>;
  children: ArchNode[];
}
