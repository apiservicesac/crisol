use super::{ImapSession, ImapSettings};
use crate::DeliveryFailure;

pub struct ImapInbox;

impl ImapInbox {
    const SELECT_INBOX: &'static str = "SELECT INBOX";
    const SEARCH_UNSEEN: &'static str = "UID SEARCH UNSEEN";

    pub async fn test_connection(settings: &ImapSettings) -> Result<(), DeliveryFailure> {
        let mut session = ImapSession::open(settings).await?;
        session.command(Self::SELECT_INBOX).await?;
        session.logout().await
    }

    pub async fn unseen(
        settings: &ImapSettings,
        limit: usize,
    ) -> Result<Vec<Vec<u8>>, DeliveryFailure> {
        let mut session = ImapSession::open(settings).await?;
        session.command(Self::SELECT_INBOX).await?;
        let mut uids = session.command(Self::SEARCH_UNSEEN).await?.search_ids();
        uids.sort_unstable();
        uids.truncate(limit);
        let mut messages = Vec::with_capacity(uids.len());
        for uid in uids {
            let fetched = session
                .command(&format!("UID FETCH {uid} (BODY.PEEK[])"))
                .await?;
            messages.extend(fetched.literals);
            session
                .command(&format!("UID STORE {uid} +FLAGS.SILENT (\\Seen)"))
                .await?;
        }
        session.logout().await?;
        Ok(messages)
    }
}
