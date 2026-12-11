import type { IconName } from '../../design/icon/iconSet';

export interface FieldSearch {
  fieldName: string;
  label: string;
  text: string;
}

export interface SearchFacet {
  key: string;
  icon: IconName | null;
  label: string | null;
  values: string[];
}
