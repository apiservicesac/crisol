use crisol_hooks::BusChannel;

pub struct BusChannels;

impl BusChannels {
    pub const PARTNER_MODEL: &'static str = "res.partner";
    pub const USER_MODEL: &'static str = "res.users";

    pub fn partner(partner_id: i64) -> BusChannel {
        BusChannel::personal(Self::PARTNER_MODEL, partner_id)
    }

    pub fn user(user_id: i64) -> BusChannel {
        BusChannel::personal(Self::USER_MODEL, user_id)
    }
}
