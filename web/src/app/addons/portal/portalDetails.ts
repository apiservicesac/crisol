export interface PortalDetails {
  name: string;
  email: string;
  phone: string;
  street: string;
  city: string;
  zip: string;
  vat: string;
  country_id: number | false;
}

export interface PortalAccountData {
  details: PortalDetails;
  countries: [number, string][];
}
