//! Calls from the network that run on the caller's thread: routine
//! webhooks and providers' calls to channel accounts.

use super::Workers;

impl Workers {
    /// A call to a routine's webhook (`CommandHandler::receive_webhook`):
    /// fires the routine on this thread when it is taken.
    pub fn receive_webhook(
        &self,
        hook: superfik_core::routine::WebhookId,
        token: Option<&str>,
        body: &[u8],
        now_ms: u64,
    ) -> Result<(), crate::routines::Refusal> {
        self.handler.receive_webhook(hook, token, body, now_ms)
    }

    /// A provider's call to a channel account's webhook, on this thread.
    pub fn receive_channel_hook(
        &self,
        connection: superfik_core::ConnectionId,
        request: &superfik_channels::HookRequest,
    ) -> superfik_channels::HookAnswer {
        self.handler.receive_channel_hook(connection, request)
    }
}
