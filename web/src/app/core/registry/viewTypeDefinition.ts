import type { AddonDefinition } from './addonDefinition';

/**
 * A way to show the records of a window action (`list`, `kanban`; tomorrow `calendar`, `pivot`): the view mode it
 * draws, its switcher icon and label, and its component, which reads the action's `CollectionController`.
 */
export interface ViewTypeDefinition extends AddonDefinition {
  viewType: string;
  /** A Lucide icon name of the client's icon set. */
  icon: string;
  /** Translation key of its name in the view switcher. */
  label: string;
}
