export interface SessionUser {
  id: number;
  name: string;
  login: string;
  lang: string;
}

export interface SessionCompany {
  id: number;
  name: string;
  parent_id: number | null;
}

export interface LanguageParameters {
  date_format: string;
  time_format: string;
}

export interface SessionInfo {
  user: SessionUser;
  company: SessionCompany;
  companies: SessionCompany[];
  active_company_ids: number[];
  groups: string[];
  lang_parameters: LanguageParameters;
  modules: string[];
  /** Changes whenever the fields, views, menus or favorites the user sees change. */
  metadata_version?: string;
}
