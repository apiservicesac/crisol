export interface ThreadFollower {
  id: number;
  partner_id: number;
  name: string | false;
  email: string | false;
  is_active: boolean;
}
