use poise::{BoxFuture, Framework, FrameworkOptions};
use serenity::all::{ActivityData, GatewayIntents, GuildId, OnlineStatus, Ready};

#[bitflags2::flags(u16)]
pub enum CommonCommands {
    Ping,
    Info,
    Greet,
}

#[derive(Debug, Clone)]
pub struct PresenceOptions {
    pub activity: Option<ActivityData>,
    pub status: OnlineStatus,
}

#[derive(Debug, Clone, Copy)]
pub enum CommandRegistration {
    Global,
    Guild(GuildId),
    None,
}

pub type SetupFn = Box<
    dyn for<'a> FnOnce(
            &'a serenity::all::Context,
            &'a Ready,
            &'a Framework<crate::Data, anyhow::Error>,
        ) -> BoxFuture<'a, anyhow::Result<()>>
        + Send
        + Sync,
>;

pub struct SetupOptions {
    pub presence: Option<PresenceOptions>,
    pub registration: CommandRegistration,
    pub log_ready: bool,
    /// コマンド登録後に実行される
    pub custom: Option<SetupFn>,
}

impl SetupOptions {
    pub fn setup<F>(mut self, f: F) -> Self
    where
        F: for<'a> FnOnce(
                &'a serenity::all::Context,
                &'a Ready,
                &'a Framework<crate::Data, anyhow::Error>,
            ) -> BoxFuture<'a, anyhow::Result<()>>
            + Send
            + Sync
            + 'static,
    {
        self.custom = Some(Box::new(f));
        self
    }
}

impl std::fmt::Debug for SetupOptions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SetupOptions")
            .field("presence", &self.presence)
            .field("registration", &self.registration)
            .field("log_ready", &self.log_ready)
            .field("custom", &self.custom.as_ref().map(|_| ".."))
            .finish()
    }
}

pub struct FrameworkConfig {
    pub options: FrameworkOptions<crate::Data, anyhow::Error>,
    pub setup: SetupOptions,
    pub common_commands: Option<CommonCommands>,
}

pub struct StartOptions<'a> {
    pub token_key: Option<&'a str>,
    pub intents: GatewayIntents,
    pub framework: FrameworkConfig,
}
