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

/** The strftime formats of the user's language (`res.lang`). */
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
  /** The modules installed on the server, in load order: the client turns on their addons. */
  modules: string[];
}
