export interface SessionUser {
  id: number;
  name: string;
  login: string;
  lang: string;
}

export interface SessionCompany {
  id: number;
  name: string;
}

export interface LanguageParameters {
  date_format: string;
  time_format: string;
}

export interface SessionInfo {
  user: SessionUser;
  company: SessionCompany;
  companies: SessionCompany[];
  groups: string[];
  lang_parameters: LanguageParameters;
  modules: string[];
}
