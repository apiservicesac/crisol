import type { IconName } from '../../design/icon/iconSet';

export interface FieldSearch {
  fieldName: string;
  label: string;
  text: string;
}

/** A chip of the search bar. `key` identifies what removing it clears. */
export interface SearchFacet {
  key: string;
  icon: IconName | null;
  label: string | null;
  values: string[];
}
