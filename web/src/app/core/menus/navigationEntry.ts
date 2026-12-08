export interface NavigationLink {
  label: string;
  url: string;
}

export interface NavigationSection {
  heading: string | null;
  links: NavigationLink[];
}

export type NavigationEntry =
  { kind: 'link'; label: string; url: string } | { kind: 'dropdown'; label: string; sections: NavigationSection[] };

/** A menu leaf reachable from search: the home launcher and the command palette. */
export interface MenuDestination {
  label: string;
  path: string;
  url: string;
  icon: string | null;
  color: string | null;
}
