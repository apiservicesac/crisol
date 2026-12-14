use crisol_macros::model;

#[model(name = "bus.bus", description = "Communication Bus", order = "id")]
pub struct Bus {
    pub id: i64,
    #[field(string = "Channel", required, index)]
    pub channel: String,
    #[field(
        string = "Message",
        help = "JSON of the notification: its type and payload",
        text,
        required
    )]
    pub message: String,
}
