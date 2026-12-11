export interface PrivilegeGroup {
  id: number;
  name: string;
  comment: string | false;
  share: boolean;
  implied_ids: number[];
}

export interface Privilege {
  id: number;
  name: string;
  description: string | false;
  placeholder: string | false;
  groups: PrivilegeGroup[];
}

export interface PrivilegeCategory {
  id: number;
  name: string;
  privileges: Privilege[];
}

export interface PrivilegeCatalog {
  categories: PrivilegeCategory[];
  other_groups: PrivilegeGroup[];
}
