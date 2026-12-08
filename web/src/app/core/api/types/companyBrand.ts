/** The main company's name and logo (a data URI, null without one) for the sign-in pages: `GET /web/company_brand`. */
export interface CompanyBrand {
  name: string;
  logo: string | null;
}
